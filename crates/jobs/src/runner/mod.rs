//! [`Jobs`]: starts jobs, one at a time per target, runs each in its own task, and keeps their
//! history in the store. The jobs on nodes are in [`nodes`], those of the site's configuration
//! and its line in [`site`], and what only reads in [`reads`].

mod nodes;
mod reads;
mod site;

use std::{
    collections::{BTreeMap, BTreeSet},
    path::PathBuf,
    sync::{Arc, Mutex, MutexGuard, PoisonError},
};

use tokio::{
    sync::{Semaphore, broadcast},
    task::AbortHandle,
};
use tracing::{Instrument as _, info, info_span, warn};
use uniwrt_core::{Clock, JobId, NodeId};
use uniwrt_model::{
    facts::NodeFacts,
    job::{Job, JobError, JobErrorCode, JobResume, NewJob},
    node::{Node, NodeMode},
};
use uniwrt_node::{ControllerKey, HostKey, pkg::via::Via};
use uniwrt_store::{JobRepo as _, NodeRepo as _, Store, Vault};

use crate::{
    BoxFuture, Dial, Error, Result, apply, discovery::Discovery, manage, progress::Progress,
    reboot, upgrade,
};

/// How many job updates a slow subscriber may fall behind before it lags.
const UPDATES: usize = 64;
/// Adoptions running at once; more wait for a slot. Each holds a login and its backup (up to
/// 32 MiB) in memory.
const ADOPTIONS: usize = 4;

/// Starts watching nodes as they are adopted: the engine, as the server composes it.
pub trait Watch: Send + Sync + 'static {
    /// Watches a node just adopted, which shows `facts` until fresh ones arrive.
    fn watch(&self, node: Node, host_key: HostKey, facts: NodeFacts) -> BoxFuture<'_, ()>;

    /// Watches a node at its new address (`node.host`), which an apply moved it to.
    fn moved(&self, node: Node, host_key: HostKey) -> BoxFuture<'_, ()>;

    /// Stops watching a node that leaves the site (D-131), before its footprint goes; done once
    /// its link is closed.
    fn unwatch(&self, node: NodeId) -> BoxFuture<'_, ()>;
}

/// What [`Jobs::start`] needs.
pub struct JobsConfig {
    pub store: Store,
    pub vault: Vault,
    pub clock: Arc<dyn Clock>,
    /// The key that adopted nodes trust.
    pub key: ControllerKey,
    /// How to reach nodes; `None` where nothing can be adopted (some tests).
    pub dial: Option<Arc<dyn Dial>>,
    pub watch: Arc<dyn Watch>,
    /// How nodes fetch packages through the controller's feed mirror (D-147); the default never
    /// does.
    pub via: Via,
    /// The controller's own files that a firmware upgrade of the router it runs on must keep (its
    /// database, master key file and binary; D-166), when it runs from the OpenWrt package;
    /// empty otherwise, which refuses that upgrade.
    pub own_files: Vec<PathBuf>,
}

/// The job runner. Clones share it.
#[derive(Clone)]
pub struct Jobs {
    pub(crate) shared: Arc<Shared>,
}

pub(crate) struct Shared {
    pub(crate) store: Store,
    pub(crate) vault: Vault,
    pub(crate) clock: Arc<dyn Clock>,
    pub(crate) key: ControllerKey,
    pub(crate) dial: Option<Arc<dyn Dial>>,
    pub(crate) watch: Arc<dyn Watch>,
    pub(crate) via: Via,
    pub(crate) own_files: Vec<PathBuf>,
    pub(crate) adoptions: Semaphore,
    pub(crate) timing: apply::ApplyTiming,
    discovery: Discovery,
    updates: broadcast::Sender<Arc<Job>>,
    running: Mutex<Running>,
}

/// The jobs running now and the targets they hold.
#[derive(Default)]
struct Running {
    /// Each job's targets, and its task unless it runs in another job's (a child, [`Shared::claim`]).
    tasks: BTreeMap<JobId, (Vec<String>, Option<AbortHandle>)>,
    targets: BTreeSet<String>,
}

impl Shared {
    /// Announces a job's new state; nobody listening is fine.
    pub(crate) fn announce(&self, job: &Job) {
        let _ = self.updates.send(Arc::new(job.clone()));
    }

    /// Releases a finished job's target.
    pub(crate) fn finished(&self, id: JobId) {
        let mut running = self.running();
        if let Some((keys, _)) = running.tasks.remove(&id) {
            for key in keys {
                running.targets.remove(&key);
            }
        }
    }

    fn running(&self) -> MutexGuard<'_, Running> {
        self.running.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Records a job that runs inside the calling job's task (an apply an adoption starts,
    /// D-107), holding `keys` meanwhile; they are released when it finishes or the guard drops.
    pub(crate) async fn claim(
        self: &Arc<Self>,
        keys: Vec<String>,
        new: NewJob,
    ) -> Result<(Progress, Release)> {
        let job = self.create(&keys, new).await?;
        self.running().tasks.insert(job.id, (keys, None));
        let release = Release(Arc::clone(self), job.id);
        Ok((Progress::new(job, Arc::clone(self)), release))
    }

    /// Holds `keys` and records the job, or fails busy when another job holds one.
    async fn create(&self, keys: &[String], new: NewJob) -> Result<Job> {
        {
            let mut running = self.running();
            if keys.iter().any(|key| running.targets.contains(key)) {
                return Err(Error::Busy { target: new.target });
            }
            running.targets.extend(keys.iter().cloned());
        }
        let job = match self.store.create_job(new).await {
            Ok(job) => job,
            Err(err) => {
                let mut running = self.running();
                for key in keys {
                    running.targets.remove(key);
                }
                return Err(err.into());
            }
        };
        info!(job_id = %job.id, kind = ?job.kind, target = %job.target, "starting a job");
        self.announce(&job);
        Ok(job)
    }

    /// Whether a job holds `target`.
    pub(crate) fn busy(&self, target: &str) -> bool {
        self.running().targets.contains(target)
    }
}

impl Jobs {
    /// Fails the jobs that a stop interrupted, then accepts new ones.
    pub async fn start(config: JobsConfig) -> Result<Self> {
        Self::start_with(config, apply::ApplyTiming::default()).await
    }

    /// [`start`](Self::start) with the apply's `timing`, for tests that can't wait
    /// production's timers.
    pub async fn start_with(config: JobsConfig, timing: apply::ApplyTiming) -> Result<Self> {
        let resumable = config.store.resumable_jobs().await?;
        let interrupted = config.store.interrupt_jobs(interrupted()).await?;
        if interrupted > 0 {
            warn!(interrupted, "jobs were interrupted by the last stop");
        }
        let jobs = Self {
            shared: Arc::new(Shared {
                store: config.store,
                vault: config.vault,
                discovery: Discovery::new(config.dial.clone(), Arc::clone(&config.clock)),
                clock: config.clock,
                key: config.key,
                dial: config.dial,
                watch: config.watch,
                via: config.via,
                own_files: config.own_files,
                adoptions: Semaphore::new(ADOPTIONS),
                timing,
                updates: broadcast::channel(UPDATES).0,
                running: Mutex::default(),
            }),
        };
        for (job, resume) in resumable {
            jobs.resume(&job, resume);
        }
        Ok(jobs)
    }

    /// Goes on with a job the last stop left running with a resume record (D-166).
    fn resume(&self, job: &Job, resume: JobResume) {
        info!(job_id = %job.id, kind = ?job.kind, "resuming a job after the controller's restart");
        match resume {
            JobResume::Reboot { node, boot_id } => {
                let keys = job.nodes.iter().map(|n| manage::target(n.node)).collect();
                let names = job.nodes.len();
                self.run_job(keys, job, move |shared, progress| {
                    reboot::resume(shared, node, boot_id, names, progress)
                });
            }
            JobResume::Upgrade {
                node,
                boot_id,
                after,
            } => {
                let keys = vec![manage::target(node)];
                self.run_job(keys, job, move |shared, progress| {
                    upgrade::local::resume(shared, node, boot_id, after, progress)
                });
            }
        }
    }

    /// Whether a job holds `node` now (one job at a time per node).
    pub fn holds(&self, node: NodeId) -> bool {
        self.shared.busy(&manage::target(node))
    }

    /// Whether nodes can be adopted here: not without a dial.
    pub fn can_adopt(&self) -> bool {
        self.shared.dial.is_some()
    }

    /// Fails where nodes can't be reached: there is no dial (some tests).
    fn reaches_nodes(&self) -> Result<()> {
        self.shared
            .dial
            .is_some()
            .then_some(())
            .ok_or(Error::Unavailable)
    }

    async fn node(&self, id: NodeId) -> Result<Node> {
        self.shared.store.node(id).await?.ok_or(Error::NoNode(id))
    }

    /// Records a new job and runs it in its own task, holding `keys` (its targets) meanwhile.
    pub(crate) async fn spawn<F, Fut>(&self, keys: Vec<String>, new: NewJob, run: F) -> Result<Job>
    where
        F: FnOnce(Arc<Shared>, Progress) -> Fut,
        Fut: Future<Output = ()> + Send + 'static,
    {
        let job = self.shared.create(&keys, new).await?;
        self.run_job(keys, &job, run);
        Ok(job)
    }

    /// Runs the recorded `job` in its own task, holding `keys` (its targets) meanwhile.
    fn run_job<F, Fut>(&self, keys: Vec<String>, job: &Job, run: F)
    where
        F: FnOnce(Arc<Shared>, Progress) -> Fut,
        Fut: Future<Output = ()> + Send + 'static,
    {
        self.shared.running().targets.extend(keys.iter().cloned());
        let progress = Progress::new(job.clone(), Arc::clone(&self.shared));
        let work = run(Arc::clone(&self.shared), progress);
        let span = info_span!("job", job_id = %job.id);
        // Locked while spawning, so that the task finds itself registered when it finishes.
        let release = Release(Arc::clone(&self.shared), job.id);
        let mut running = self.shared.running();
        let task = tokio::spawn(
            async move {
                let _release = release;
                work.await;
            }
            .instrument(span),
        );
        running
            .tasks
            .insert(job.id, (keys, Some(task.abort_handle())));
    }

    pub async fn job(&self, id: JobId) -> Result<Option<Job>> {
        Ok(self.shared.store.job(id).await?)
    }

    /// The latest `limit` jobs, newest first.
    pub async fn jobs(&self, limit: usize) -> Result<Vec<Job>> {
        Ok(self.shared.store.jobs(limit).await?)
    }

    /// Every change to a job from now on, saved before it is announced.
    pub fn subscribe(&self) -> broadcast::Receiver<Arc<Job>> {
        self.shared.updates.subscribe()
    }

    /// Stops the running jobs and records them as interrupted.
    pub async fn shutdown(&self) {
        let tasks = std::mem::take(&mut self.shared.running().tasks);
        for task in tasks.values().filter_map(|(_, task)| task.as_ref()) {
            task.abort();
        }
        if !tasks.is_empty()
            && let Err(err) = self.shared.store.interrupt_jobs(interrupted()).await
        {
            warn!(%err, "cannot record the interrupted jobs");
        }
    }
}

/// Releases a job's target when its task ends, even by a panic.
pub(crate) struct Release(Arc<Shared>, JobId);

impl Drop for Release {
    fn drop(&mut self) {
        self.0.finished(self.1);
    }
}

fn interrupted() -> JobError {
    JobError {
        code: JobErrorCode::Interrupted,
        message: "The controller stopped while the job ran".to_owned(),
    }
}

/// `node`, if management is on there.
fn managed(node: Node) -> Result<Node> {
    if node.mode == NodeMode::Managed {
        Ok(node)
    } else {
        Err(Error::Observed(node.id))
    }
}

/// Refuses what `node` can't take while this controller runs on it (D-166), saying `why`.
pub(crate) fn not_local(node: &Node, why: &str) -> Result<()> {
    if node.is_local() {
        return Err(Error::Refused(format!(
            "{} runs this controller: {why}",
            node.name
        )));
    }
    Ok(())
}
