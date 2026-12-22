//! The jobs on nodes: adoption, management, backups, wpad, restarts, firmware and packages. Each
//! starts one, holding its nodes, and returns it as it starts.

use std::net::IpAddr;

use uniwrt_core::{BackupId, NodeId, UserId};
use uniwrt_model::{
    inventory::BackupReason,
    job::{Job, JobKind, NewJob},
    node::{NodeMode, NodeRole},
    packages::{PackageChanges, valid_name},
};
use uniwrt_node::{HostKey, Target};
use uniwrt_store::{BackupRepo as _, FactsRepo as _, NodeRepo as _};
use zeroize::Zeroizing;

use super::{Jobs, managed};
use crate::{
    AdoptRequest, Error, Result, UpgradeRequest,
    adopt::{self, STEPS, local::LocalHost},
    backup, manage, packages, reboot, restart, rollout, upgrade, wpad,
};

impl Jobs {
    /// Reads a node's host key for the user to confirm (trust on first use).
    pub async fn probe(&self, target: &Target) -> Result<HostKey> {
        let dial = self.shared.dial.as_ref().ok_or(Error::Unavailable)?;
        Ok(dial.probe(target).await?)
    }

    /// Starts adopting a node, and returns the job as it starts; [`subscribe`](Self::subscribe)
    /// or [`job`](Self::job) follow it. One job at a time per target.
    pub async fn adopt(&self, request: AdoptRequest, by: Option<UserId>) -> Result<Job> {
        self.reaches_nodes()?;
        let target = request.target.to_string();
        let mut keys = vec![target.to_lowercase()];
        let steps = match &request.port {
            // The lend changes the gateway's network: no other job there meanwhile.
            Some(path) => {
                keys.push(manage::target(path.gateway));
                adopt::PORT_STEPS.to_vec()
            }
            None => STEPS.to_vec(),
        };
        let job = NewJob {
            kind: JobKind::Adopt,
            target,
            node: None,
            revision: None,
            created_by: by,
            steps,
            nodes: Vec::new(),
        };
        self.spawn(keys, job, |shared, progress| {
            adopt::run(shared, request, progress)
        })
        .await
    }

    /// Adopts the router this controller runs on as the gateway, over loopback (D-166): its key
    /// installed in the router's files unless root has no password (the job then logs in
    /// without one, installs it and sets a random password), and the host key loopback
    /// presents trusted.
    pub async fn adopt_local(
        &self,
        host: &LocalHost,
        allow_unsupported_release: bool,
        by: Option<UserId>,
    ) -> Result<Job> {
        let dial = self.shared.dial.as_ref().ok_or(Error::Unavailable)?;
        let found = host.read().await.ok_or_else(|| {
            Error::Refused("This controller doesn't run on an OpenWrt router".to_owned())
        })?;
        if let Some(why) = found.unreachable {
            return Err(Error::Refused(why));
        }
        let host_key = dial.probe(&found.target).await?;
        let password = if found.blank {
            Some(Zeroizing::new(String::new()))
        } else {
            let line = self.shared.key.authorized_key().map_err(|err| {
                Error::Failed(format!("cannot encode the controller's key: {err}"))
            })?;
            host.install_key(&line).await.map_err(|err| {
                Error::Failed(format!(
                    "cannot add the controller's key to /etc/dropbear/authorized_keys: {err}"
                ))
            })?;
            None
        };
        let request = AdoptRequest {
            target: found.target,
            host_key,
            password,
            remember_password: false,
            allow_unsupported_release,
            name: None,
            role: Some(NodeRole::Gateway),
            ztp: None,
            port: None,
            replace: None,
        };
        self.adopt(request, by).await
    }

    /// Starts enabling management on a node (`enable`), or turning it off, and returns the job
    /// as it starts. One job at a time per node.
    pub async fn manage(&self, node: NodeId, enable: bool, by: Option<UserId>) -> Result<Job> {
        self.reaches_nodes()?;
        let node = self.node(node).await?;
        let job = manage::job(&node, enable, by);
        self.spawn(
            vec![manage::target(node.id)],
            job,
            move |shared, progress| manage::run(shared, node, enable, progress),
        )
        .await
    }

    /// Starts backing up `nodes` (observe mode too: nothing changes on them) for `reason`
    /// (D-126) and returns the job as it starts. It holds each node like any job on it.
    pub async fn back_up(
        &self,
        nodes: &[NodeId],
        reason: BackupReason,
        by: Option<UserId>,
    ) -> Result<Job> {
        self.reaches_nodes()?;
        if nodes.is_empty() {
            return Err(Error::Failed("no node to back up".to_owned()));
        }
        let mut found = Vec::with_capacity(nodes.len());
        for &id in nodes {
            found.push(self.node(id).await?);
        }
        let job = backup::job(&found, by);
        let keys = found.iter().map(|node| manage::target(node.id)).collect();
        self.spawn(keys, job, move |shared, progress| {
            backup::run(shared, found, reason, progress)
        })
        .await
    }

    /// Starts restoring `backup`'s configuration onto its managed node as a transaction
    /// (D-126) and returns the job as it starts. On the gateway this controller runs on, the
    /// admin's `browser` may prove its LAN (D-166).
    pub async fn restore(
        &self,
        node: NodeId,
        backup: BackupId,
        browser: Option<IpAddr>,
        by: Option<UserId>,
    ) -> Result<Job> {
        self.reaches_nodes()?;
        let found = self.node(node).await?;
        let kept = self
            .shared
            .store
            .backups(node)
            .await?
            .into_iter()
            .find(|kept| kept.id == backup)
            .ok_or(Error::NoBackup(node, backup))?;
        let found = managed(found)?;
        let job = backup::restore::job(&found, &kept, by);
        self.spawn(
            vec![manage::target(found.id)],
            job,
            move |shared, progress| backup::restore::run(shared, found, backup, browser, progress),
        )
        .await
    }

    /// Starts swapping a managed node's basic wpad for the full one (D-089) and returns the job
    /// as it starts. One job at a time per node.
    pub async fn wpad(&self, node: NodeId, by: Option<UserId>) -> Result<Job> {
        self.reaches_nodes()?;
        let node = managed(self.node(node).await?)?;
        let job = wpad::job(&node, by);
        self.spawn(
            vec![manage::target(node.id)],
            job,
            move |shared, progress| wpad::run(shared, node, progress),
        )
        .await
    }

    /// Starts restarting the radios still catching up after a channel switch on `nodes`, one
    /// node at a time (D-116; the nightly window's), and returns the job as it starts. Every
    /// node must be managed; it holds each of them like any job on it.
    pub async fn restart_radios(&self, nodes: &[NodeId]) -> Result<Job> {
        self.reaches_nodes()?;
        if nodes.is_empty() {
            return Err(Error::Failed("no node to restart radios on".to_owned()));
        }
        let mut found = Vec::with_capacity(nodes.len());
        for &id in nodes {
            found.push(managed(self.node(id).await?)?);
        }
        let job = restart::job(&found);
        let keys = found.iter().map(|node| manage::target(node.id)).collect();
        self.spawn(keys, job, move |shared, progress| {
            restart::run(shared, found, progress)
        })
        .await
    }

    /// Starts restarting `nodes`, one at a time as an apply orders them (farthest from the
    /// gateway first, the gateway last; D-137), and returns the job as it starts. Every node
    /// must be managed; it holds each of them like any job on it.
    pub async fn reboot(&self, nodes: &[NodeId], by: Option<UserId>) -> Result<Job> {
        self.reaches_nodes()?;
        if nodes.is_empty() {
            return Err(Error::Failed("no node to restart".to_owned()));
        }
        let mut adopted = Vec::new();
        for node in self.shared.store.nodes().await? {
            let facts = self.shared.store.latest_facts(node.id).await?;
            adopted.push((node, facts));
        }
        let mut chosen = Vec::with_capacity(nodes.len());
        for &id in nodes {
            let (node, _) = adopted
                .iter()
                .find(|(node, _)| node.id == id)
                .ok_or(Error::NoNode(id))?;
            if node.mode != NodeMode::Managed {
                return Err(Error::Observed(id));
            }
            if !chosen.contains(&id) {
                chosen.push(id);
            }
        }
        let mut order = rollout::order::sort(&adopted, &chosen, None).map_err(Error::Refused)?;
        // The router this controller runs on goes last: the controller stops with it, and
        // resumes the job once it is back (D-166).
        order.sort_by_key(|id| {
            adopted
                .iter()
                .any(|(node, _)| node.id == *id && node.is_local())
        });
        let found: Vec<_> = order
            .iter()
            .filter_map(|id| adopted.iter().find(|(node, _)| node.id == *id))
            .map(|(node, _)| node.clone())
            .collect();
        let job = reboot::job(&found, by);
        let keys = found.iter().map(|node| manage::target(node.id)).collect();
        self.spawn(keys, job, move |shared, progress| {
            reboot::run(shared, found, progress)
        })
        .await
    }

    /// Starts upgrading a managed node's firmware with `request`'s image (D-124) and returns
    /// the job as it starts. One job at a time per node.
    pub async fn upgrade(&self, request: UpgradeRequest, by: Option<UserId>) -> Result<Job> {
        self.reaches_nodes()?;
        let node = managed(self.node(request.node).await?)?;
        upgrade::local::packaged(&self.shared, &node)?;
        if request.images.is_empty() {
            return Err(Error::Failed("the upgrade has no image".to_owned()));
        }
        let job = upgrade::job(&node, &request, by);
        self.spawn(
            vec![manage::target(node.id)],
            job,
            move |shared, progress| upgrade::run(shared, node, request, progress),
        )
        .await
    }

    /// Starts changing a managed node's packages (D-139): `changes`' installs, removals and
    /// upgrades, checked by a dry run first; returns the job as it starts. One job at a time
    /// per node.
    pub async fn packages(
        &self,
        node: NodeId,
        changes: PackageChanges,
        by: Option<UserId>,
    ) -> Result<Job> {
        self.reaches_nodes()?;
        if changes.is_empty() {
            return Err(Error::Refused("Name the packages to change".to_owned()));
        }
        if let Some(name) = changes.names().find(|name| !valid_name(name)) {
            return Err(Error::Refused(format!("{name:?} isn't a package name")));
        }
        let node = managed(self.node(node).await?)?;
        let job = packages::job(&node, by);
        self.spawn(
            vec![manage::target(node.id)],
            job,
            move |shared, progress| packages::run(shared, node, changes, progress),
        )
        .await
    }
}
