//! What only reads: discovery, a node's packages and catalog, the gateway to set up and the router
//! this controller runs on. No job: the caller waits.

use std::{
    collections::{BTreeMap, BTreeSet},
    net::Ipv4Addr,
    sync::Arc,
    time::Duration,
};

use tracing::warn;
use uniwrt_core::NodeId;
use uniwrt_model::{
    discovery::DiscoveryReport,
    facts::{NodeFacts, PackageManager},
    inventory::Inventory,
    node::Node,
    packages::{InstalledPackage, NodePackages, PackageCatalog, with_firmware},
};
use uniwrt_store::{
    FactsRepo as _, InventoryRepo as _, NodeRepo as _, RevisionRepo as _, ZtpRepo as _,
};

use super::{Jobs, managed};
use crate::{
    Error, Result,
    adopt::local::{LocalGateway, LocalHost},
    bootstrap, firmware, manage, packages,
};

impl Jobs {
    /// The OpenWrt devices that the `adopted` nodes (each with its latest facts) see and that
    /// are not adopted, after waiting up to `wait` for the probes of new ones.
    pub async fn discover(
        &self,
        adopted: &[(Node, Option<Arc<NodeFacts>>)],
        wait: Duration,
    ) -> DiscoveryReport {
        // A node reset to its defaults is offline, and its device is to be found again.
        let awaiting = self
            .shared
            .store
            .awaiting_nodes()
            .await
            .unwrap_or_else(|err| {
                warn!(%err, "cannot read the nodes awaiting their devices");
                Vec::new()
            });
        if awaiting.is_empty() {
            return self.shared.discovery.scan(adopted, wait).await;
        }
        let watching: Vec<_> = adopted
            .iter()
            .filter(|(node, _)| !awaiting.contains(&node.id))
            .cloned()
            .collect();
        self.shared.discovery.scan(&watching, wait).await
    }

    /// Reads `node`'s packages again from its package manager's database and keeps them as
    /// its inventory (D-121): nothing changes on the node, so observe mode allows it.
    pub async fn read_packages(&self, node: NodeId, manager: PackageManager) -> Result<Inventory> {
        self.reaches_nodes()?;
        let node = self.node(node).await?;
        firmware::packages(&self.shared, &node, manager)
            .await
            .map_err(|err| Error::Failed(err.message))
    }

    /// A node's installed packages as last read, each with its lock (D-139): what the latest
    /// revision requires on it, as render writes it from the stored facts, and what is
    /// essential to it. Nothing is read from the node.
    pub async fn installed_packages(&self, node: NodeId) -> Result<NodePackages> {
        let store = &self.shared.store;
        let node = self.node(node).await?;
        let inventory = store.inventory(node.id).await?;
        let facts = store.latest_facts(node.id).await?;
        let site = store.head_revision().await?.map(|revision| revision.config);
        let required = match &facts {
            Some(facts) => {
                let current = BTreeMap::new();
                packages::locks::required(&self.shared, &node, site.as_ref(), facts, &current).await
            }
            None => {
                Err("Its facts aren't read yet, so which packages it needs is unknown".to_owned())
            }
        };
        let facts = facts.unwrap_or_default();
        let needs = packages::locks::needs(&node, &facts, site.as_ref());
        let (required, unknown) = match required {
            Ok(required) => (required, None),
            Err(why) => (BTreeSet::new(), Some(why)),
        };
        let packages = inventory
            .as_ref()
            .map_or(&[][..], |inventory| inventory.packages.as_slice())
            .iter()
            .map(|package| InstalledPackage {
                lock: packages::locks::lock(&package.name, needs, &required),
                with_firmware: with_firmware(&package.name),
                name: package.name.clone(),
                version: package.version.clone(),
                explicit: package.explicit,
            })
            .collect();
        Ok(NodePackages {
            taken_at: inventory.map(|inventory| inventory.taken_at),
            packages,
            required_unknown: unknown,
        })
    }

    /// What a managed node's feeds offer (D-139): its index refreshed, then the packages and
    /// the upgrades of those installed. Only the index changes on the node.
    pub async fn package_catalog(&self, node: NodeId) -> Result<PackageCatalog> {
        self.reaches_nodes()?;
        let store = &self.shared.store;
        let node = self.node(node).await?;
        let node = managed(node)?;
        let manager = store
            .latest_facts(node.id)
            .await?
            .and_then(|facts| facts.capabilities.package_manager)
            .ok_or_else(|| {
                Error::Refused(
                    "The device has neither apk nor opkg to install packages with".to_owned(),
                )
            })?;
        let installed = store
            .inventory(node.id)
            .await?
            .map_or_else(Vec::new, |inventory| inventory.packages);
        let remote = manage::login(&self.shared, &node)
            .await
            .map_err(|err| Error::Failed(err.message))?;
        let read = packages::catalog(
            remote.as_ref(),
            &self.shared.via,
            manager,
            &installed,
            self.shared.clock.now(),
        )
        .await;
        remote.close().await;
        read.map_err(|err| Error::Failed(err.message))
    }

    /// The routers at `hosts` ([`bootstrap::candidates`]) that
    /// could be the gateway to set up: dropbear answers, with whether root has no password and,
    /// if so, the model and release. Nothing changes on them.
    pub async fn find_gateways(&self, hosts: &[Ipv4Addr]) -> Result<Vec<bootstrap::FoundGateway>> {
        self.reaches_nodes()?;
        Ok(bootstrap::find(&self.shared, hosts).await)
    }

    /// The router this controller runs on (D-166), when it runs on OpenWrt, and the node
    /// adopted over loopback, if one is.
    pub async fn local_gateway(
        &self,
        host: &LocalHost,
    ) -> Result<Option<(LocalGateway, Option<NodeId>)>> {
        let Some(found) = host.read().await else {
            return Ok(None);
        };
        let adopted = self.shared.store.nodes().await?;
        let adopted = adopted
            .iter()
            .find(|node| node.is_local())
            .map(|node| node.id);
        Ok(Some((found, adopted)))
    }
}
