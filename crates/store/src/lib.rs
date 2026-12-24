//! SQLite persistence: one database in WAL mode, a batching writer thread, a read pool and repositories.
//!
//! - **API:** [`Store::open`] creates or migrates the database and returns a cloneable handle;
//!   [`Store::close`] commits what is queued and checkpoints. Repositories are traits that `Store`
//!   implements: [`NodeRepo`] (the node inventory), [`FactsRepo`] (the latest facts snapshot of
//!   each node), [`HostKeyRepo`] (the SSH host key pinned for each node), [`UserRepo`] (users and
//!   their password hashes), [`SessionRepo`] (login sessions by token hash) and [`AuditRepo`]
//!   (the audit log), [`JobRepo`] (jobs as history), [`RolloutRepo`] (rolling upgrades, D-125), [`InventoryRepo`] (packages and backups
//!   of adopted nodes) and [`TopologyRepo`] (the topology's history as opaque [`TopologyFrame`]s,
//!   and the topology view's [`Pin`]s), [`ClientRepo`] (clients' records, aliases and
//!   sessions), [`MetricsRepo`] (metric series: raw windows, rollups, retention), [`LogRepo`] (log
//!   entries with an FTS5 index, retention by age and size, saved searches), [`EventRepo`] (the
//!   event timeline: folded repeats, the conditions still raised, retention by age and count),
//!   [`AlertRepo`] (alert rules, alerts and maintenance windows), [`NotifierRepo`] (notifiers
//!   without their secrets, and how their deliveries went), [`RfRepo`] (radios' neighbor scans,
//!   with what they heard as JSON), [`RevisionRepo`] (the site's revisions: one linear history,
//!   each committed with its diff and the configuration secrets it introduces) and
//!   [`SettingsRepo`] (settings by key, as JSON), [`DnsQueryRepo`] (the gateway's DNS queries
//!   of 24 h and each client's hourly counts of 30 days, D-133), [`SpeedTestRepo`] (the gateway's speed
//!   tests, the newest 500), [`BackhaulRepo`] (cables that failed the wired backhaul's probe), [`ZtpRepo`]
//!   (zero-touch provisioning's pending inbox and pre-approvals by MAC, D-102),
//!   [`DriftRepo`] (the managed packages as applies
//!   confirmed them, which [`ApplyRepo::record_applied`] writes; drifts and muted packages);
//!   [`NodeRepo::adopt_node`] records an [`Adoption`] in one transaction.
//!   [`VaultRepo`] (secrets by name) is implemented by [`Vault`], which [`Vault::open`] makes
//!   from the store and the [`MasterKey`]; it also seals configuration backups
//!   ([`Vault::seal_backup`], [`SealedBackup`], which [`BackupRepo::keep_backup`] keeps: the
//!   newest 10 per node and the adoption's, one of the same files only marked seen, D-126) and
//!   opens them, and seals configuration secrets
//!   under new names ([`Vault::seal_config_secret`], [`SealedSecret`]). Errors are [`Error`].
//! - **Vault:** each secret is sealed with XChaCha20-Poly1305 under an HKDF-SHA256 subkey of the
//!   master key, with a random 192-bit nonce and the secret's name as associated data. Opening
//!   fails if any sealed row does not open with the key, and seals the rows the M1.2 stub stored
//!   unencrypted (`alg = 'plain'`). Backups are sealed the same way, named by their SHA-256. The
//!   master key lives outside the database; keeping it is the caller's job.
//! - **Controller backups** ([`controller_backup`], D-129): [`ControllerBackups`](controller_backup::ControllerBackups)
//!   takes a backup of the database (`VACUUM INTO` on the read pool) and the master key as an
//!   [`age`] file of a tarball, keeps the newest 7 per directory, and
//!   [`Staging`](controller_backup::Staging) unpacks and checks one for a restore the next start
//!   applies; [`Vault::rekey`] reseals the vault under another key.
//! - **Writes** go to one thread that owns the only write connection. It takes every queued
//!   operation (up to 256) into one transaction and runs each in its own savepoint, so an operation
//!   that fails or panics rolls back alone. Callers hear back once the batch has committed; under
//!   load, many writes share one commit. A full queue (1,024) makes callers wait.
//! - **Reads** run on tokio's blocking pool over up to 4 read-only connections, opened on demand;
//!   WAL lets them run while the writer commits.
//! - **Schema:** forward-only migrations embedded from `migrations/NNNN_name.sql` and tracked in
//!   `PRAGMA user_version`; a database from a newer uniwrt is refused ([`Error::TooNew`]). Never
//!   edit a released migration: add a new one.
//! - **Invariants:** SQL stays inside this crate. The database file is created with mode 0600
//!   (SQLite gives the WAL the same mode). Foreign keys are enforced. `synchronous=NORMAL`: a
//!   power loss may lose the last commits but never corrupts the database.
//! - **Dependencies:** `uniwrt-core`, `uniwrt-model`, rusqlite with bundled SQLite (FTS5 included),
//!   tokio (sync and the blocking pool), `serde_json` for JSON columns, `zeroize` for secrets,
//!   `chacha20poly1305` and ring (HKDF, randomness) for the vault.
//! - **Tests:** each test opens a fresh database in a temporary directory
//!   (`cargo nextest run -p uniwrt-store`).

pub mod age;
mod codec;
#[cfg(test)]
mod compat;
mod connection;
pub mod controller_backup;
mod error;
mod migrate;
mod readers;
mod replicate;
mod repo;
mod store;
#[cfg(test)]
mod testing;
mod vault;
mod writer;

pub use error::{Error, Result};
pub use replicate::Replicate;
pub use repo::{
    Adoption, AlertRepo, ApplyRepo, AuditRepo, BackhaulRepo, BackupRepo, ClientRepo, DnsClient,
    DnsPrune, DnsQueryFilter, DnsQueryRepo, DnsTotals, DriftRepo, EventRepo, EventsPrune,
    FactsRepo, FloorRepo, HostKeyRepo, InventoryRepo, JobRepo, Kept, LogRepo, LogsPrune,
    MetricsPrune, MetricsRepo, NewFloorImage, NewSession, NodeRepo, NotifierRepo, Pin,
    RevisionRepo, RfRepo, RolloutRepo, Secret, SessionRepo, SettingsRepo, SpeedTestRepo,
    TopologyFrame, TopologyRepo, UserActivity, UserChange, UserRepo, VaultRepo, ZtpRepo,
};
pub use store::Store;
pub use vault::{MasterKey, RoamingKey, SealedBackup, SealedSecret, Vault};
