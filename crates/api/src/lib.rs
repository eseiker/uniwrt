//! uniwrt's HTTP API (ARCHITECTURE.md, API): the `/api` routes, RFC 9457 problem+json errors,
//! the security headers, authentication with sessions, the nodes, and the WS hub.
//!
//! - **API:** [`Api::new`] from an [`ApiConfig`] (the store, the engine as an
//!   `Arc<dyn Fleet>`, the alert engine's handle, the notifications' handle with the vault, RF
//!   insight's handle, drift detection's handle, the vault for the site's secrets, the clock, the build identity, the HTTPS [`Certificate`], the password
//!   cost and the setup window); [`router`] for the server to nest under `/api`;
//!   [`Api::close_sockets`] when the server stops; [`security::headers`] for every response, UI
//!   included; [`problem`] for errors, [`no_route`] for unknown API paths. The listener sets
//!   each request's [`Client`].
//! - **Routes:** public: `GET v1/health`, `GET v1/tls`, `GET v1/tls/ca.crt`, `GET v1/auth`
//!   (setup state and the session's user), `POST v1/auth/setup`, `POST v1/auth/login`, `POST
//!   v1/ztp/hello` (a ZTP device's call home, rate-limited; see `ztp`); with a
//!   session: `POST v1/auth/logout`, `GET v1/auth/me`, `GET v1/nodes` ([`NodeSummary`]s),
//!   `GET v1/nodes/{id}` ([`NodeDetail`]), `PUT v1/nodes/{id}/management` (admins: management
//!   on or off, a job), `POST v1/nodes/{id}/decommission` and `DELETE v1/nodes/{id}` (admins:
//!   the node leaves the site, a job; see `decommission`, D-131), `POST v1/nodes/{id}/replace`
//!   , `…/reset` and `…/host-key` (admins: a new device into the node's record, `firstboot`
//!   with the record awaiting the device, or a changed host key trusted, D-154; jobs, see
//!   `replace`), `PUT v1/nodes/{id}/role` (admins: the node's role, D-100), `POST v1/nodes/{id}/wpad` (admins: the full wpad on a managed node, a
//!   job, D-089), node backups (`GET v1/nodes/{id}/backups`, admins: `POST` it (a job), `GET
//!   …/backups/{backup}/archive`, `POST …/backups/{backup}/restore` (a job); see `backups`, D-126), the apply (admins: `GET v1/apply/plan` ([`ApplyPlan`](uniwrt_model::apply::ApplyPlan)), `POST v1/apply`
//!   ([`ApplyBody`], a job), `GET v1/apply/applied`; see `apply`), the import (admins: `POST
//!   v1/import/preview` ([`ImportPreview`](uniwrt_model::import::ImportPreview)), `POST
//!   v1/import/accept` ([`ImportAccept`]); see `import`), drift (`GET v1/drift`
//!   ([`DriftState`](uniwrt_model::drift::DriftState)), admins: `POST
//!   v1/nodes/{id}/drift/{package}/acknowledge`, `PUT v1/nodes/{id}/drift/{package}/mute`
//!   ([`DriftMuteBody`]), and a drift's import (`{"drift": …}`, [`ImportRequest`]); see
//!   `drift`), the address plan's suggestions (`GET v1/ipam/network`, `GET
//!   v1/ipam/reservation` ([`ReservationSuggestion`]); see `ipam`), DNS filtering's lists (`GET
//!   v1/services/blocklists` ([`BlocklistsView`]), admins: `POST …/refresh`; see `blocklists`),
//!   the package feed mirror (`GET v1/feeds` ([`FeedsView`]), admins: `PUT v1/feeds/settings`
//!   and `POST v1/feeds/refresh`; D-147), and [`feed_files`], the public `GET /feeds/{*path}`
//!   the server serves at the root of its HTTPS listener,
//!   DNS query statistics (`GET v1/services/dns/stats` ([`DnsStats`]), `GET
//!   v1/services/dns/queries` ([`DnsQueryPage`]); see `dns_stats`),
//!   the WAN quality monitor (`GET v1/wan/monitor` ([`WanMonitorView`]), admins: `PUT`; D-144),
//!   the support bundle (admins: `GET v1/support/bundle`, a `.tar.gz`; [`LogTail`] keeps the
//!   controller's own log lines for it; D-144),
//!   the WAN wizard (`GET v1/isp/presets`, admins: `POST v1/wan/test`
//!   ([`WanTestBody`], a job); see `wan`), speed tests (`GET v1/wan/speed-tests`, admins:
//!   `POST v1/wan/speed-test` ([`SpeedTestBody`], a job); see `speed`), `POST v1/adopt/probe`, `POST v1/adopt`,
//!   `POST v1/adopt/batch` (one password for several nodes), `GET` and `POST v1/adopt/local`
//!   (admins: the router the controller runs on, adopted over loopback, [`LocalGatewayView`];
//!   D-166), `GET v1/bootstrap/gateway` (admins:
//!   the factory-default router to set up at first run, [`FoundGateways`]), `POST
//!   v1/nodes/{id}/root-password/reveal` (admins, audited), `GET v1/discovered` (unadopted
//!   OpenWrt devices the adopted nodes see), zero-touch provisioning (admins: `GET
//!   v1/ztp/pending` ([`ZtpInbox`](uniwrt_model::ztp::ZtpInbox)), `DELETE v1/ztp/pending/{mac}`,
//!   `POST v1/ztp/pending/{mac}/adopt` ([`ZtpAdoptBody`], a job), `PUT` and `DELETE
//!   v1/ztp/approvals/{mac}` ([`ZtpApprovalBody`]), `GET v1/ztp/script?role=`; D-102), the
//!   one-liners (`POST v1/ztp/one-liners` ([`ZtpOneLinerBody`]), `GET` and `DELETE
//!   v1/ztp/one-liners/{token}`; D-103), images built by ASU (`GET v1/ztp/releases`, `GET
//!   v1/ztp/profiles?release=`, `POST v1/ztp/builds` ([`ImageBuildBody`]), `GET
//!   v1/ztp/builds/{hash}`; D-104), firmware upgrades (`GET v1/firmware`,
//!   `POST v1/firmware/nodes/{id}/plan` ([`PlanBody`]) and `…/builds` ([`UpgradeBody`]), `GET
//!   v1/firmware/builds/{hash}`; D-121; uploaded images, `POST v1/firmware/uploads` and `DELETE
//!   …/uploads/{sha256}`, D-122; GitHub sources, `PUT v1/firmware/sources` ([`SourcesBody`]) and
//!   `PUT v1/firmware/nodes/{id}/source`, D-122; installing a prepared upgrade, `POST
//!   v1/firmware/nodes/{id}/install` ([`UpgradeInstallBody`]), D-124; rolling upgrades, `GET` and
//!   `POST v1/firmware/rollouts` ([`RolloutBody`]), `GET …/rollouts/{id}`, `POST
//!   …/rollouts/{id}/pause|resume|cancel` and `…/nodes/{node}/skip`, D-125), the controller's own update (`GET` and `POST
//!   v1/controller/update`, `PUT …/update/settings`, through [`controller_update::SelfUpdate`];
//!   D-123), controller backups (`GET` and `POST v1/controller/backups`, `GET …/backups/{name}`,
//!   `PUT …/backups/passphrase`) and their restore (`GET`, `PUT` and `DELETE
//!   v1/controller/restore`, `POST …/restore/unlock` and `…/restore/apply`; D-129), and [`bootstrap`], the public `GET /b/{token}` the
//!   server serves at its root,
//!   `GET v1/jobs[/{id}]`, `GET v1/topology`, its
//!   replay (`GET v1/topology/timeline`, `GET v1/topology/at/{ms}`) and layout (`GET` and
//!   `DELETE v1/topology/layout`, `PUT` and `DELETE v1/topology/layout/{vertex}`), the cables
//!   that failed the wired backhaul's probe (`GET v1/backhaul/failures`, and an admin's
//!   `DELETE v1/backhaul/failures/{node}/{port}/{peer}/{peer_port}`; see `backhaul`), the floor
//!   plans (`GET`/`POST v1/floors`, an admin's edits of a floor, its image and the nodes placed
//!   on it; see `floors`), the clients
//!   (`GET v1/clients`, `GET` and `PATCH v1/clients/{mac}` ([`ClientDetail`], a rename by an
//!   admin), `GET v1/clients/{mac}/sessions?since=<ms>`, and an admin's `POST
//!   v1/clients/{mac}/kick` ([`ClientKick`], [`KickOutcome`]), `PUT`/`DELETE
//!   v1/clients/{mac}/block` and `POST v1/clients/{mac}/wake` ([`WakeOutcome`], D-137); `GET
//!   v1/clients/{mac}/doctor?hours=` is its Connection Doctor (`uniwrt_clients::doctor::Diagnosis`,
//!   D-144)),
//!   restarts (an admin's `POST v1/reboots`, [`RebootBody`]: a job; see `reboot`), diagnostics runs (`GET v1/diag/runs`, an admin's `POST v1/diag/runs` with a [`DiagRunBody`] and `DELETE v1/diag/runs/{id}`, followed by the WS hub's `diag:<id>`; see `diag`, D-141; a node's tables and an admin's packet capture, `GET v1/nodes/{id}/diag/capture` with a [`CaptureQuery`](uniwrt_model::diag::capture::CaptureQuery), a streamed `.pcap`, D-142; an admin's terminal, `GET v1/nodes/{id}/terminal` as a WebSocket of [`TerminalClientMessage`]s and [`TerminalServerMessage`]s, see `terminal`, D-141; a node's live UCI for the explorer, `GET v1/nodes/{id}/uci`, a [`NodeUci`](uniwrt_model::explorer::NodeUci) with secrets masked, see `uci`, D-143), a node's packages (`GET v1/nodes/{id}/packages`, an admin's `POST …/packages/catalog` and `POST …/packages`: a job; see `packages`, D-139), the metrics (`GET v1/metrics`, an
//!   entity's series downsampled to a width ([`MetricsResponse`]), and `GET v1/metrics/series`,
//!   what is kept ([`SeriesInfo`])), the logs (`GET v1/logs` pages ([`LogPage`]),
//!   `GET v1/logs/histogram`, `GET v1/logs/{id}/context`, `GET v1/logs/sources`,
//!   `GET v1/logs/patterns`, and saved searches: `GET` and `POST v1/logs/searches`,
//!   `DELETE v1/logs/searches/{id}`; see `logs`), the events (`GET v1/events` pages
//!   ([`EventPage`]); see `events`), the alerts (`GET v1/alerts` pages ([`AlertPage`]),
//!   `POST v1/alerts/{id}/acknowledge`, the rules under `v1/alert-rules` ([`RuleView`]) and the
//!   maintenance windows under `v1/maintenance`; see `alerts`), the notifiers (`GET` and
//!   `POST v1/notifiers` ([`NotifierList`], [`NotifierInput`]), `PUT` and
//!   `DELETE v1/notifiers/{id}`, `POST v1/notifiers/test` ([`NotifierTest`]) and
//!   `PUT v1/notifications/settings`; secrets go to the vault and come back only as which are
//!   set ([`SecretsView`]); see `notifiers`), RF insight (`GET v1/rf` ([`RfView`]), `POST` and
//!   `GET v1/rf/scans` ([`ScanRequest`], [`ScansQueued`]), `GET v1/rf/scans/{id}`,
//!   `PUT v1/rf/settings`; see `rf`), the site's desired state (`GET` and `PUT v1/site`
//!   ([`SiteView`], [`SiteSave`]), `POST v1/site/secrets/reveal` ([`RevealSecret`]), and its
//!   history: `GET v1/revisions` ([`RevisionPage`]), `GET v1/revisions/{id}`,
//!   `GET v1/revisions/{id}/diff` ([`RevisionDiff`]), `POST v1/revisions/{id}/restore`
//!   ([`RestoreBody`]); the site as a file: `GET` and `POST v1/site/export` ([`SiteExportBody`]),
//!   `POST v1/site/import/preview` ([`SiteImportBody`]) and `…/accept` ([`SiteImportAccept`]),
//!   D-130; see `site`), a VPN peer's configuration (admins: `POST
//!   v1/vpn/wireguard/peers/{id}/config` ([`VpnPeerConfig`]); see `vpn`, D-140), the gateway's
//!   Tailscale (`GET v1/vpn/tailscale` ([`TailscaleStatus`]); admins: `POST …/login`
//!   ([`TailscaleLogin`]) and `POST …/logout`; D-140), and `v1/ws`
//!   (the hub: GET, or CONNECT over HTTP/2; topics `fleet`, `node:<id>`,
//!   `logs[?node=<id>|host=<name>&min=<severity>]`, `events[?node=<id>&min=<level>]`, `alerts`,
//!   `jobs`, `topology`, `clients`, `client:<mac>`, `rf`, see `ws`). Handlers that need a user
//!   take [`CurrentUser`].
//! - **Auth** (features/security.md; D-040): setup creates the admin only within 10 minutes of a
//!   start without users. Passwords are Argon2id (19 MiB, 2 passes) on the blocking pool, two at
//!   a time; unknown users cost the same as wrong passwords. Logins are throttled per client and
//!   per username. Sessions are 256-bit tokens in a `__Host-` cookie (`HttpOnly`, `Secure`,
//!   SameSite=Strict), stored as SHA-256, ending after 7 idle days or 30 in all. Setup, logins,
//!   failed logins and logouts go to the audit log.
//! - **Invariants:** state-changing requests need `X-Uniwrt-Csrf: 1` and, when they send one, our
//!   `Origin` ([`security`]); roles are enforced at the router (`auth::roles`): a session
//!   everywhere but the public routes, admins for every write but shared view preferences and
//!   for the reads that hold secrets. Writes run to their end even when the client goes away
//!   ([`finish`]). API responses are never cached. Errors never leak internals: a 500
//!   says to read the log, which has the cause. Passwords and tokens are zeroized and never logged.
//! - **Dependencies:** `uniwrt-core`, `uniwrt-model` (with `ts`), `uniwrt-store`, `uniwrt-engine`
//!   (`Fleet`, its events, `Alerts`, `Notify`), `uniwrt-events` (the built-in alert rules),
//!   `uniwrt-notify` (checking notifiers, their secrets), `uniwrt-node` (collect sets), `uniwrt-topo` and `uniwrt-rf` (with `ts`), axum (with `ws`), argon2, ring
//!   (tokens, salts, digests), ts-rs for the DTOs (`web/src/api/gen`).
//! - **Tests:** unit tests per module; `auth/tests.rs` drives the router with
//!   `tower::ServiceExt::oneshot` over a temporary store, on tokio's paused clock where time
//!   matters; `ws/subs_tests.rs` merges deltas over a scripted fleet; `nodes.rs` and
//!   `ws/tests.rs` run against the simulated fleet (`testing::Demo`), the hub over loopback
//!   HTTP/1.1 and HTTP/2 (`cargo nextest run -p uniwrt-api`).

mod adopt;
mod alerts;
mod apply;
pub mod auth;
mod backhaul;
mod backups;
mod blocklists;
mod bootstrap;
mod client;
mod client_actions;
mod clients;
pub mod controller_backups;
#[cfg(test)]
mod controller_backups_tests;
pub mod controller_update;
#[cfg(test)]
mod controller_update_tests;
mod decommission;
mod diag;
mod discovered;
mod dns_stats;
mod doctor;
mod drift;
mod events;
mod feeds;
mod finish;
mod firmware;
mod firmware_github;
mod firmware_install;
#[cfg(test)]
mod firmware_install_tests;
mod firmware_rollout_images;
mod firmware_rollouts;
#[cfg(test)]
mod firmware_rollouts_tests;
mod firmware_sources;
#[cfg(test)]
mod firmware_sources_tests;
#[cfg(test)]
mod firmware_tests;
mod firmware_uploads;
mod floors;
mod health;
mod import;
mod ipam;
#[cfg(test)]
mod ipam_tests;
mod jobs;
mod logs;
mod management;
mod metrics;
mod node_role;
mod nodes;
mod notifiers;
mod packages;
pub mod problem;
mod reboot;
mod replace;
mod rf;
#[cfg(test)]
mod rf_tests;
pub mod security;
mod site;
mod speed;
mod state;
mod support;
mod terminal;
#[cfg(test)]
mod testing;
mod tls;
mod topology;
mod uci;
mod users;
mod vpn;
mod wan;
mod wan_monitor;
#[cfg(test)]
mod wan_tests;
mod wpad;
mod ws;
mod ztp;

use axum::{
    Router, middleware,
    routing::{delete, get, post, put},
};

pub use adopt::{
    AdoptBody, ProbeRequest, ProbeResult,
    batch::{BatchAdoptBody, BatchAdoptResult, BatchNode, Refused},
    local::{LocalAdoptBody, LocalGatewayView},
};
pub use alerts::{
    AlertPage,
    maintenance::WindowList,
    rules::{RuleList, RuleView},
};
pub use apply::ApplyBody;
pub use auth::{
    password::PasswordCost,
    reset::{Reset, ResetError, reset_admin},
    session::CurrentUser,
    setup::SETUP_WINDOW,
};
pub use blocklists::BlocklistsView;
pub use bootstrap::{FoundGateways, GatewayView};
pub use client::Client;
pub use client_actions::{ClientKick, KickOutcome, KickRefusal, KickedNode, WakeOutcome};
pub use clients::{ClientDetail, ClientPatch};
pub use decommission::DecommissionBody;
pub use diag::DiagRunBody;
pub use dns_stats::{DnsClientStats, DnsQueryPage, DnsRange, DnsStats};
pub use drift::DriftMuteBody;
pub use events::EventPage;
pub use feeds::{FeedsView, feed_files};
pub use firmware::{PlanBody, UpgradeBody};
pub use firmware_install::UpgradeInstallBody;
pub use firmware_rollouts::{CanaryBody, RolloutBody, RolloutNodeBody};
pub use firmware_sources::{SourcesBody, TokenChange};
pub use health::BuildInfo;
pub use import::{DriftTarget, ImportAccept, ImportRequest};
pub use ipam::ReservationSuggestion;
pub use logs::{
    LogContext, LogHistogram, LogPage, LogPatterns, LogSourceList, NewSearch, SavedSearches,
};
pub use management::ManagementBody;
pub use metrics::{MetricSeries, MetricsResponse, SeriesInfo};
pub use node_role::RoleBody;
pub use nodes::{NodeDetail, NodeSummary};
pub use notifiers::{
    HeaderInput, NotifierInput, NotifierList, NotifierTest, NotifierView, Placeholder,
    SecretsInput, SecretsView,
};
pub use problem::{ApiError, ApiResult, no_route};
pub use reboot::RebootBody;
pub use replace::{ReplaceBody, RetrustBody};
pub use rf::{ScanRequest, ScansQueued};
pub use site::{
    FirstSite, RevealSecret, RevealedSecret, SecretState, SiteSave, SiteView,
    file::{SiteExportBody, SiteImportAccept, SiteImportBody},
    revisions::{RestoreBody, RevisionDiff, RevisionPage},
};
pub use speed::SpeedTestBody;
pub use state::{Api, ApiConfig};
pub use support::LogTail;
pub use terminal::{TerminalClientMessage, TerminalServerMessage};
pub use tls::{Certificate, TlsInfo};
pub use vpn::{
    PeerConfig as VpnPeerConfig, TailscaleLogin, TailscaleStatus, VpnPeerStatus, VpnStatus,
};
pub use wan::WanTestBody;
pub use wan_monitor::WanMonitorView;
pub use ws::{ClientMessage, FactsPatch, ServerMessage, TimedEvent, TimedRoam};
pub use ztp::{
    HelloAnswer, ZtpAdoptBody, ZtpApprovalBody,
    image::ImageBuildBody,
    one_liner::{ZtpOneLinerBody, bootstrap},
};

/// The API's routes, to nest under `/api`.
pub fn router(api: Api) -> Router {
    Router::new()
        .route("/v1/health", get(health::get))
        .route("/v1/tls", get(tls::info))
        .route("/v1/tls/ca.crt", get(tls::ca))
        .route("/v1/auth", get(auth::state))
        .route("/v1/auth/setup", post(auth::setup))
        .route("/v1/auth/login", post(auth::login))
        .route("/v1/auth/logout", post(auth::logout))
        .route("/v1/auth/me", get(auth::me))
        .route("/v1/auth/password", post(auth::account::change_password))
        .merge(users::routes())
        .route("/v1/jobs", get(jobs::list))
        .route("/v1/jobs/{id}", get(jobs::get))
        .route("/v1/clients", get(clients::list))
        .route("/v1/clients/{mac}", get(clients::get).patch(clients::patch))
        .route("/v1/clients/{mac}/doctor", get(doctor::get))
        .route("/v1/clients/{mac}/sessions", get(clients::sessions))
        .route("/v1/events", get(events::list))
        .route("/v1/alerts", get(alerts::list))
        .route("/v1/alerts/{id}/acknowledge", post(alerts::acknowledge))
        .route(
            "/v1/alert-rules",
            get(alerts::rules::list).post(alerts::rules::create),
        )
        .route(
            "/v1/alert-rules/{id}",
            put(alerts::rules::update).delete(alerts::rules::delete),
        )
        .route("/v1/alert-rules/{id}/reset", post(alerts::rules::reset))
        .route(
            "/v1/maintenance",
            get(alerts::maintenance::list).post(alerts::maintenance::create),
        )
        .route("/v1/maintenance/{id}", delete(alerts::maintenance::delete))
        .route(
            "/v1/notifiers",
            get(notifiers::list).post(notifiers::create),
        )
        .route("/v1/notifiers/test", post(notifiers::test))
        .route(
            "/v1/notifiers/{id}",
            put(notifiers::update).delete(notifiers::delete),
        )
        .route("/v1/notifications/settings", put(notifiers::put_settings))
        .route("/v1/logs", get(logs::list))
        .route("/v1/logs/histogram", get(logs::histogram))
        .route("/v1/logs/sources", get(logs::sources))
        .route("/v1/logs/patterns", get(logs::patterns))
        .route(
            "/v1/logs/searches",
            get(logs::searches).post(logs::save_search),
        )
        .route("/v1/logs/searches/{id}", delete(logs::delete_search))
        .route("/v1/logs/{id}/context", get(logs::context))
        .route("/v1/metrics", get(metrics::get))
        .route("/v1/metrics/series", get(metrics::series))
        .route("/v1/rf", get(rf::get))
        .route("/v1/rf/scans", get(rf::scans).post(rf::scan))
        .route("/v1/rf/scans/{id}", get(rf::one))
        .route("/v1/rf/settings", put(rf::put_settings))
        .route("/v1/rf/plan", get(rf::plan))
        .merge(node_routes())
        .merge(config_routes())
        .merge(adoption_routes())
        .merge(ztp::routes())
        .merge(feeds::routes())
        .merge(firmware::routes())
        .merge(reboot::routes())
        .merge(diag::routes())
        .merge(terminal::routes())
        .merge(packages::routes())
        .merge(client_actions::routes())
        .merge(controller_update::routes())
        .merge(controller_backups::routes())
        .merge(floors::routes())
        .merge(backups::routes())
        .merge(dns_routes())
        .route("/v1/backhaul/failures", get(backhaul::list))
        .route(
            "/v1/backhaul/failures/{node}/{port}/{peer}/{peer_port}",
            delete(backhaul::forget),
        )
        .merge(topology_routes())
        // Over HTTP/2, browsers open WebSockets with an extended CONNECT (RFC 8441).
        .route("/v1/ws", get(ws::upgrade).connect(ws::upgrade))
        // Only on matched routes: an unknown path or method still gets its 404 or 405.
        .route_layer(middleware::from_fn_with_state(
            api.clone(),
            auth::roles::check,
        ))
        .fallback(problem::not_found)
        .method_not_allowed_fallback(problem::method_not_allowed)
        .layer(middleware::from_fn(security::csrf))
        .layer(middleware::map_response(security::no_store))
        .layer(middleware::from_fn(finish::writes))
        .with_state(api)
}

/// The topology, its replay and its pinned layout.
fn topology_routes() -> Router<Api> {
    Router::new()
        .route("/v1/topology", get(topology::get))
        .route("/v1/topology/timeline", get(topology::history::timeline))
        .route("/v1/topology/at/{ms}", get(topology::history::at))
        .route(
            "/v1/topology/layout",
            get(topology::layout::list).delete(topology::layout::reset),
        )
        .route(
            "/v1/topology/layout/{vertex}",
            put(topology::layout::pin).delete(topology::layout::unpin),
        )
}

/// DNS filtering's lists and the DNS query statistics.
fn dns_routes() -> Router<Api> {
    Router::new()
        .route("/v1/services/blocklists", get(blocklists::get))
        .route("/v1/services/blocklists/refresh", post(blocklists::refresh))
        .route("/v1/services/dns/stats", get(dns_stats::stats))
        .route("/v1/services/dns/queries", get(dns_stats::queries))
}

fn node_routes() -> Router<Api> {
    Router::new()
        .route("/v1/nodes", get(nodes::list))
        .route(
            "/v1/nodes/{id}",
            get(nodes::get).delete(decommission::delete),
        )
        .route("/v1/nodes/{id}/decommission", post(decommission::post))
        .route("/v1/nodes/{id}/replace", post(replace::replace))
        .route("/v1/nodes/{id}/reset", post(replace::reset))
        .route("/v1/nodes/{id}/host-key", post(replace::retrust))
        .route("/v1/nodes/{id}/management", put(management::put))
        .route("/v1/nodes/{id}/role", put(node_role::put))
        .route("/v1/nodes/{id}/wpad", post(wpad::post))
        .route("/v1/nodes/{id}/uci", get(uci::get))
}

/// Adoption: probes, adoptions one at a time or in a batch, the first run's gateway and its
/// root password, and discovery.
fn adoption_routes() -> Router<Api> {
    Router::new()
        .route("/v1/adopt/probe", post(adopt::probe))
        .route("/v1/adopt", post(adopt::adopt))
        .route("/v1/adopt/batch", post(adopt::batch::adopt))
        .route(
            "/v1/adopt/local",
            get(adopt::local::read).post(adopt::local::adopt),
        )
        .route("/v1/bootstrap/gateway", get(bootstrap::gateway))
        .route(
            "/v1/nodes/{id}/root-password/reveal",
            post(bootstrap::reveal_root_password),
        )
        .route("/v1/discovered", get(discovered::list))
}

/// The site's configuration: its document and history, applies, import, drift, and the WAN
/// wizard.
fn config_routes() -> Router<Api> {
    Router::new()
        .route("/v1/site", get(site::get).put(site::put))
        .route("/v1/isp/presets", get(wan::presets))
        .route("/v1/ipam/network", get(ipam::network))
        .route("/v1/ipam/reservation", get(ipam::reservation))
        .route("/v1/wan/test", post(wan::test))
        .route(
            "/v1/wan/monitor",
            get(wan_monitor::get).put(wan_monitor::put),
        )
        .route("/v1/support/bundle", get(support::bundle))
        .route("/v1/wan/speed-test", post(speed::start))
        .route("/v1/wan/speed-tests", get(speed::list))
        .route("/v1/site/secrets/reveal", post(site::reveal))
        .route("/v1/vpn/wireguard/peers", get(vpn::stats::peers))
        .route("/v1/vpn/wireguard/peers/{id}/config", post(vpn::config))
        .route("/v1/vpn/tailscale", get(vpn::tailscale::status))
        .route("/v1/vpn/tailscale/login", post(vpn::tailscale::login))
        .route("/v1/vpn/tailscale/logout", post(vpn::tailscale::logout))
        .route(
            "/v1/site/export",
            get(site::file::export_plain).post(site::file::export_secret),
        )
        .route("/v1/site/import/preview", post(site::file::preview))
        .route("/v1/site/import/accept", post(site::file::accept))
        .route("/v1/revisions", get(site::revisions::list))
        .route("/v1/revisions/{id}", get(site::revisions::get))
        .route("/v1/revisions/{id}/diff", get(site::revisions::changes))
        .route("/v1/revisions/{id}/restore", post(site::revisions::restore))
        .route("/v1/apply", post(apply::start))
        .route("/v1/apply/plan", get(apply::plan))
        .route("/v1/apply/applied", get(apply::applied))
        .route("/v1/import/preview", post(import::preview))
        .route("/v1/drift", get(drift::get))
        .route(
            "/v1/nodes/{id}/drift/{package}/acknowledge",
            post(drift::acknowledge),
        )
        .route("/v1/nodes/{id}/drift/{package}/mute", put(drift::mute))
        .route("/v1/import/accept", post(import::accept))
}
