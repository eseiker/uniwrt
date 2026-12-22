//! The jobs of the site's configuration (applies, and the draft of an import) and of the gateway's
//! line (WAN and speed tests).

use std::net::IpAddr;

use uniwrt_core::{RevisionId, UserId};
use uniwrt_model::{
    apply::ApplyPlan,
    job::Job,
    node::{Node, NodeMode, NodeRole},
    site::revision::Revision,
};
use uniwrt_store::{NodeRepo as _, RevisionRepo as _};

use super::{Jobs, managed};
use crate::{
    Error, ImportDraft, ImportScope, Result, SpeedTestRequest, WanTest, apply, import, manage,
    speed_test, wan_test,
};

impl Jobs {
    async fn head(&self) -> Result<Revision> {
        self.shared
            .store
            .head_revision()
            .await?
            .ok_or(Error::NoRevision)
    }

    async fn gateway(&self) -> Result<Node> {
        let nodes = self.shared.store.nodes().await?;
        nodes
            .into_iter()
            .find(|node| node.role == NodeRole::Gateway)
            .ok_or(Error::NoGateway)
    }

    /// The plan of applying the site's latest revision now: what each node would get, read
    /// fresh from the nodes. Nothing changes on them.
    pub async fn plan(&self) -> Result<ApplyPlan> {
        self.plan_for(None).await
    }

    /// [`Self::plan`] for an admin whose browser is at `browser`: on the gateway this
    /// controller runs on, an address that may prove its LAN after a change (D-166).
    pub async fn plan_for(&self, browser: Option<IpAddr>) -> Result<ApplyPlan> {
        self.reaches_nodes()?;
        let revision = self.head().await?;
        let nodes = self.shared.store.nodes().await?;
        apply::plan(&self.shared, &revision, nodes, browser)
            .await
            .map_err(|err| Error::Failed(err.message))
    }

    /// The draft of importing what every adopted node holds into the site's latest revision
    /// (brownfield import, D-072): read fresh from the nodes, its secrets sealed, for the
    /// caller to show and commit. Nothing changes on the nodes; not while an apply runs. With a
    /// `scope`, only that drift is imported ([`ImportScope`]).
    pub async fn import(&self, scope: Option<&ImportScope>) -> Result<ImportDraft> {
        self.reaches_nodes()?;
        if self.shared.running().targets.contains(apply::TARGET) {
            return Err(Error::Busy {
                target: "the configuration".to_owned(),
            });
        }
        let head = self.head().await?;
        let nodes = self.shared.store.nodes().await?;
        import::draft(&self.shared, &head, nodes, scope).await
    }

    /// Starts applying the site's latest revision, which must be `revision` (the one the user
    /// reviewed), to every managed node, and returns the job as it starts. One apply at a
    /// time, and none while another job runs on a managed node.
    pub async fn apply(&self, revision: RevisionId, by: Option<UserId>) -> Result<Job> {
        self.apply_for(revision, by, None).await
    }

    /// [`Self::apply`] for an admin whose browser is at `browser`, which may prove the LAN of
    /// the gateway this controller runs on after the change (D-166).
    pub async fn apply_for(
        &self,
        revision: RevisionId,
        by: Option<UserId>,
        browser: Option<IpAddr>,
    ) -> Result<Job> {
        self.reaches_nodes()?;
        let head = self.head().await?;
        if head.meta.id != revision {
            return Err(Error::Stale {
                revision,
                head: head.meta.id,
            });
        }
        let nodes = self.shared.store.nodes().await?;
        let job = apply::job(&head, &nodes, by);
        let keys = std::iter::once(apply::TARGET.to_owned())
            .chain(
                nodes
                    .iter()
                    .filter(|node| node.mode == NodeMode::Managed)
                    .map(|node| manage::target(node.id)),
            )
            .collect();
        self.spawn(keys, job, move |shared, progress| {
            apply::run(shared, head, nodes, browser, progress)
        })
        .await
    }

    /// Starts trying `test`'s WAN on the gateway, which must be managed, and returns the job as
    /// it starts (D-075). It holds the configuration, as an apply does: one at a time, never
    /// while one runs.
    pub async fn test_wan(&self, test: WanTest, by: Option<UserId>) -> Result<Job> {
        self.reaches_nodes()?;
        let head = self.head().await?;
        let gateway = managed(self.gateway().await?)?;
        let job = wan_test::job(&gateway, &test, by);
        let keys = vec![apply::TARGET.to_owned(), manage::target(gateway.id)];
        self.spawn(keys, job, move |shared, progress| {
            wan_test::run(shared, head, gateway, test, progress)
        })
        .await
    }

    /// Starts a speed test from the gateway (D-076) and returns the job as it starts. Observe
    /// mode is fine, but stopping SQM (`bypass_sqm`) needs a managed gateway. None runs while
    /// an apply or a WAN test does.
    pub async fn speed_test(&self, request: SpeedTestRequest, by: Option<UserId>) -> Result<Job> {
        self.reaches_nodes()?;
        let gateway = self.gateway().await?;
        if request.bypass_sqm && gateway.mode != NodeMode::Managed {
            return Err(Error::Observed(gateway.id));
        }
        let job = speed_test::job(&gateway, by);
        let keys = vec![
            speed_test::TARGET.to_owned(),
            apply::TARGET.to_owned(),
            manage::target(gateway.id),
        ];
        self.spawn(keys, job, move |shared, progress| {
            speed_test::run(shared, gateway, request, progress)
        })
        .await
    }
}
