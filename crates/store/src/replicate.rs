//! Replication of what a user would lose with the controller: each write batch's row changes go
//! to a [`Replicate`] before the batch commits. Telemetry stays on the node that collected it.
//!
//! Prototype. Still missing: a [`Replicate`] over a real consensus log (with the index a node
//! has applied, a snapshot for new nodes, and mixed schema versions during upgrades), and a
//! controller that manages the nodes only while it leads. The tests replicate every store test's
//! writes to a second database and compare the two after each batch.

use rusqlite::{Connection, session::Session};

/// Where a batch's changes must be accepted (by a quorum, say) before it commits here.
pub trait Replicate: Send + Sync {
    /// `changes` is a SQLite changeset. An error rolls the batch back.
    fn commit(&self, changes: &[u8]) -> Result<(), String>;

    #[cfg(test)]
    fn check(&self, _writer: &Connection) {}
}

/// Tables that age out anyway and are written all the time.
const LOCAL: [&str; 14] = [
    "logs",
    "log_sources",
    "metric_series",
    "metric_rollups",
    "metrics_raw",
    "metrics_1m",
    "metrics_1h",
    "events",
    "dns_hours",
    "dns_queries",
    "topology_history",
    "rf_scans",
    "client_sessions",
    "node_facts",
];

pub(crate) fn replicated(table: &str) -> bool {
    !LOCAL.contains(&table) && !table.starts_with("logs_fts")
}

/// Records the replicated tables' changes from here on.
pub(crate) fn record(conn: &Connection) -> rusqlite::Result<Session<'_>> {
    let mut session = Session::new(conn)?;
    session.table_filter(Some(replicated));
    session.attach(None::<&str>)?;
    Ok(session)
}

#[cfg(test)]
pub(crate) mod follower {
    use std::{path::Path, sync::Mutex};

    use rusqlite::{
        Connection,
        session::{ConflictAction, ConflictType},
        types::Value,
    };

    use super::{Replicate, replicated};

    /// A second database that gets nothing but the changes.
    pub(crate) struct Follower {
        conn: Mutex<Connection>,
        _dir: tempfile::TempDir,
    }

    impl Follower {
        pub(crate) fn of(writer: &Connection) -> Self {
            let dir = tempfile::tempdir().unwrap();
            let path = dir.path().join("follower.db");
            copy(writer, &path);
            let conn = Connection::open(path).unwrap();
            // The leader's cascades arrive as changes of their own.
            conn.pragma_update(None, "foreign_keys", false).unwrap();
            Self {
                conn: Mutex::new(conn),
                _dir: dir,
            }
        }
    }

    fn copy(from: &Connection, to: &Path) {
        from.execute("VACUUM INTO ?1", [to.to_str().unwrap()])
            .unwrap();
    }

    impl Replicate for Follower {
        fn commit(&self, changes: &[u8]) -> Result<(), String> {
            let conn = self
                .conn
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            conn.apply_strm(
                &mut &changes[..],
                None::<fn(&str) -> bool>,
                |kind: ConflictType, _| {
                    eprintln!("follower conflict: {kind:?}");
                    ConflictAction::SQLITE_CHANGESET_ABORT
                },
            )
            .map_err(|err| err.to_string())
        }

        fn check(&self, writer: &Connection) {
            let conn = self
                .conn
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            let mut statement = writer
                .prepare("SELECT name FROM sqlite_schema WHERE type = 'table' AND name NOT LIKE 'sqlite_%'")
                .unwrap();
            let names: Vec<String> = statement
                .query_map([], |r| r.get(0))
                .unwrap()
                .map(Result::unwrap)
                .collect();
            for table in names.iter().filter(|name| replicated(name)) {
                assert!(
                    rows(writer, table) == rows(&conn, table),
                    "{table} differs on the follower"
                );
            }
        }
    }

    fn rows(conn: &Connection, table: &str) -> Vec<Vec<Value>> {
        let mut statement = conn
            .prepare(&format!("SELECT * FROM {table} ORDER BY 1, 2"))
            .unwrap();
        let columns = statement.column_count();
        statement
            .query_map([], |row| (0..columns).map(|i| row.get(i)).collect())
            .unwrap()
            .map(Result::unwrap)
            .collect()
    }

    /// Accepts nothing, like a node that lost its quorum.
    pub(crate) struct NoQuorum;

    impl Replicate for NoQuorum {
        fn commit(&self, _: &[u8]) -> Result<(), String> {
            Err("no quorum".to_owned())
        }
    }
}
