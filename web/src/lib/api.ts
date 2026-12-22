import type { Account } from "../api/gen/Account";
import type { AdoptBody } from "../api/gen/AdoptBody";
import type { AlertPage } from "../api/gen/AlertPage";
import type { AlertRecord } from "../api/gen/AlertRecord";
import type { ApplyBody } from "../api/gen/ApplyBody";
import type { ApplyPlan } from "../api/gen/ApplyPlan";
import type { AuthState } from "../api/gen/AuthState";
import type { BackhaulFailure } from "../api/gen/BackhaulFailure";
import type { Backup } from "../api/gen/Backup";
import type { BackupId } from "../api/gen/BackupId";
import type { BatchAdoptBody } from "../api/gen/BatchAdoptBody";
import type { BatchAdoptResult } from "../api/gen/BatchAdoptResult";
import type { BlocklistsView } from "../api/gen/BlocklistsView";
import type { CableEnd } from "../api/gen/CableEnd";
import type { CaptureQuery } from "../api/gen/CaptureQuery";
import type { Client } from "../api/gen/Client";
import type { ClientDetail } from "../api/gen/ClientDetail";
import type { ClientKick } from "../api/gen/ClientKick";
import type { ClientPatch } from "../api/gen/ClientPatch";
import type { ClientSession } from "../api/gen/ClientSession";
import type { ConntrackTable } from "../api/gen/ConntrackTable";
import type { ControllerBackup } from "../api/gen/ControllerBackup";
import type { ControllerBackupStatus } from "../api/gen/ControllerBackupStatus";
import type { ControllerUpdate } from "../api/gen/ControllerUpdate";
import type { ControllerUpdates } from "../api/gen/ControllerUpdates";
import type { Coverage } from "../api/gen/Coverage";
import type { Credentials } from "../api/gen/Credentials";
import type { DecommissionBody } from "../api/gen/DecommissionBody";
import type { Diagnosis } from "../api/gen/Diagnosis";
import type { DiagRun } from "../api/gen/DiagRun";
import type { DiagRunBody } from "../api/gen/DiagRunBody";
import type { DiscoveryReport } from "../api/gen/DiscoveryReport";
import type { DnsOutcome } from "../api/gen/DnsOutcome";
import type { DnsQueryPage } from "../api/gen/DnsQueryPage";
import type { DnsRange } from "../api/gen/DnsRange";
import type { DnsStats } from "../api/gen/DnsStats";
import type { DriftMuteBody } from "../api/gen/DriftMuteBody";
import type { DriftState } from "../api/gen/DriftState";
import type { DriftTarget } from "../api/gen/DriftTarget";
import type { EventCategory } from "../api/gen/EventCategory";
import type { EventLevel } from "../api/gen/EventLevel";
import type { EventPage } from "../api/gen/EventPage";
import type { FeedsView } from "../api/gen/FeedsView";
import type { FirmwareCatalog } from "../api/gen/FirmwareCatalog";
import type { FirmwareProfile } from "../api/gen/FirmwareProfile";
import type { FirmwareReleases } from "../api/gen/FirmwareReleases";
import type { FirmwareUpload } from "../api/gen/FirmwareUpload";
import type { Floor } from "../api/gen/Floor";
import type { FloorFields } from "../api/gen/FloorFields";
import type { FoundGateways } from "../api/gen/FoundGateways";
import type { Health } from "../api/gen/Health";
import type { ImageBuild } from "../api/gen/ImageBuild";
import type { ImageBuildBody } from "../api/gen/ImageBuildBody";
import type { ImageBuildStarted } from "../api/gen/ImageBuildStarted";
import type { ImportAccept } from "../api/gen/ImportAccept";
import type { ImportPreview } from "../api/gen/ImportPreview";
import type { ImportRequest } from "../api/gen/ImportRequest";
import type { InstallBody } from "../api/gen/InstallBody";
import type { Issue } from "../api/gen/Issue";
import type { Job } from "../api/gen/Job";
import type { KickOutcome } from "../api/gen/KickOutcome";
import type { LocalAdoptBody } from "../api/gen/LocalAdoptBody";
import type { LocalGatewayView } from "../api/gen/LocalGatewayView";
import type { LogContext } from "../api/gen/LogContext";
import type { LogFilter } from "../api/gen/LogFilter";
import type { LogHistogram } from "../api/gen/LogHistogram";
import type { LogPage } from "../api/gen/LogPage";
import type { LogPatterns } from "../api/gen/LogPatterns";
import type { LogSourceList } from "../api/gen/LogSourceList";
import type { MaintenanceWindow } from "../api/gen/MaintenanceWindow";
import type { Metric } from "../api/gen/Metric";
import type { MetricsResponse } from "../api/gen/MetricsResponse";
import type { MirrorSettings } from "../api/gen/MirrorSettings";
import type { NeighborEntry } from "../api/gen/NeighborEntry";
import type { Network } from "../api/gen/Network";
import type { NewUser } from "../api/gen/NewUser";
import type { NewWindow } from "../api/gen/NewWindow";
import type { NodeDetail } from "../api/gen/NodeDetail";
import type { NodeId } from "../api/gen/NodeId";
import type { NodePackages } from "../api/gen/NodePackages";
import type { NodeRole } from "../api/gen/NodeRole";
import type { NodeSource } from "../api/gen/NodeSource";
import type { NodeSummary } from "../api/gen/NodeSummary";
import type { NodeUci } from "../api/gen/NodeUci";
import type { NotificationSettings } from "../api/gen/NotificationSettings";
import type { NotifierInput } from "../api/gen/NotifierInput";
import type { NotifierList } from "../api/gen/NotifierList";
import type { NotifierTest } from "../api/gen/NotifierTest";
import type { NotifierView } from "../api/gen/NotifierView";
import type { OptionalToolStatus } from "../api/gen/OptionalToolStatus";
import type { PackageCatalog } from "../api/gen/PackageCatalog";
import type { PackageChanges } from "../api/gen/PackageChanges";
import type { PassphraseBody } from "../api/gen/PassphraseBody";
import type { PasswordChange } from "../api/gen/PasswordChange";
import type { PinRequest } from "../api/gen/PinRequest";
import type { Plan } from "../api/gen/Plan";
import type { PlanBody } from "../api/gen/PlanBody";
import type { Point as PlanPoint } from "../api/gen/Point";
import type { Preset } from "../api/gen/Preset";
import type { ProbeRequest } from "../api/gen/ProbeRequest";
import type { ProbeResult } from "../api/gen/ProbeResult";
import type { Purpose } from "../api/gen/Purpose";
import type { RebootBody } from "../api/gen/RebootBody";
import type { ReplaceBody } from "../api/gen/ReplaceBody";
import type { ReservationSuggestion } from "../api/gen/ReservationSuggestion";
import type { RestoreBody } from "../api/gen/RestoreBody";
import type { RestoreState } from "../api/gen/RestoreState";
import type { RetrustBody } from "../api/gen/RetrustBody";
import type { RevealedSecret } from "../api/gen/RevealedSecret";
import type { RevealSecret } from "../api/gen/RevealSecret";
import type { RevisionDiff } from "../api/gen/RevisionDiff";
import type { RevisionPage } from "../api/gen/RevisionPage";
import type { RfSettings } from "../api/gen/RfSettings";
import type { RfView } from "../api/gen/RfView";
import type { RoleBody } from "../api/gen/RoleBody";
import type { Rollout } from "../api/gen/Rollout";
import type { RolloutBody } from "../api/gen/RolloutBody";
import type { Route } from "../api/gen/Route";
import type { RuleList } from "../api/gen/RuleList";
import type { RuleSpec } from "../api/gen/RuleSpec";
import type { RuleView } from "../api/gen/RuleView";
import type { SavedSearch } from "../api/gen/SavedSearch";
import type { SavedSearches } from "../api/gen/SavedSearches";
import type { Scan } from "../api/gen/Scan";
import type { ScanRequest } from "../api/gen/ScanRequest";
import type { ScanSummary } from "../api/gen/ScanSummary";
import type { ScansQueued } from "../api/gen/ScansQueued";
import type { SeriesInfo } from "../api/gen/SeriesInfo";
import type { SiteExportBody } from "../api/gen/SiteExportBody";
import type { SiteImportAccept } from "../api/gen/SiteImportAccept";
import type { SiteImportBody } from "../api/gen/SiteImportBody";
import type { SiteImportPreview } from "../api/gen/SiteImportPreview";
import type { SiteSave } from "../api/gen/SiteSave";
import type { SiteSources } from "../api/gen/SiteSources";
import type { SiteView } from "../api/gen/SiteView";
import type { SourcesBody } from "../api/gen/SourcesBody";
import type { SpeedTestBody } from "../api/gen/SpeedTestBody";
import type { SpeedTests } from "../api/gen/SpeedTests";
import type { TailscaleLogin } from "../api/gen/TailscaleLogin";
import type { TailscaleStatus } from "../api/gen/TailscaleStatus";
import type { TlsInfo } from "../api/gen/TlsInfo";
import type { Topology } from "../api/gen/Topology";
import type { TopologyPin } from "../api/gen/TopologyPin";
import type { TopologyTimeline } from "../api/gen/TopologyTimeline";
import type { UpgradeBody } from "../api/gen/UpgradeBody";
import type { UpgradeInstallBody } from "../api/gen/UpgradeInstallBody";
import type { UpgradePlan } from "../api/gen/UpgradePlan";
import type { UserInfo } from "../api/gen/UserInfo";
import type { UserPatch } from "../api/gen/UserPatch";
import type { VpnPeerConfig } from "../api/gen/VpnPeerConfig";
import type { VpnStatus } from "../api/gen/VpnStatus";
import type { WakeOutcome } from "../api/gen/WakeOutcome";
import type { Wall } from "../api/gen/Wall";
import type { WanMonitorSettings } from "../api/gen/WanMonitorSettings";
import type { WanMonitorView } from "../api/gen/WanMonitorView";
import type { WanTestBody } from "../api/gen/WanTestBody";
import type { WindowList } from "../api/gen/WindowList";
import type { ZtpAdoptBody } from "../api/gen/ZtpAdoptBody";
import type { ZtpApproval } from "../api/gen/ZtpApproval";
import type { ZtpApprovalBody } from "../api/gen/ZtpApprovalBody";
import type { ZtpInbox } from "../api/gen/ZtpInbox";
import type { ZtpOneLiner } from "../api/gen/ZtpOneLiner";
import type { ZtpOneLinerBody } from "../api/gen/ZtpOneLinerBody";

/** A failed API call. Problem details (RFC 9457) from the server fill `title` and `message`. */
export class ApiError extends Error {
  override readonly name = "ApiError";

  constructor(
    readonly status: number,
    readonly title: string,
    detail?: string,
    /** Seconds to wait before trying again, from `Retry-After` (429). */
    readonly retryAfter?: number,
    /** A refused document's issues by field (422). */
    readonly issues: readonly Issue[] = [],
  ) {
    super(detail ?? title);
  }
}

/** The message of a failed call, for a toast or a form. */
export function errorText(error: unknown): string | undefined {
  return error instanceof Error ? error.message : undefined;
}

let sessionEnded: (() => void) | undefined;

/** Tells the app the session ended (a socket the server closed with 4401). */
export function endSession() {
  sessionEnded?.();
}

/**
 * Called when a request that needs a session gets 401: the session expired or was revoked. The
 * app answers by showing the sign-in screen. Returns a function that removes the handler.
 */
export function onSessionEnded(handler: () => void): () => void {
  sessionEnded = handler;
  return () => {
    if (sessionEnded === handler) sessionEnded = undefined;
  };
}

interface Options {
  method?: "GET" | "POST" | "PUT" | "PATCH" | "DELETE";
  body?: unknown;
  /** A binary body sent as is, typed by the blob (a floor's plan). */
  blob?: Blob;
  signal?: AbortSignal | undefined;
  /** A 401 means the session ended (default); false for sign-in, whose 401 is a wrong password. */
  session?: boolean;
}

/** Sends a request and answers its response, or throws an `ApiError` for an error status. */
async function send(path: string, options: Options = {}): Promise<Response> {
  const method = options.method ?? "GET";
  const headers = new Headers({ accept: "application/json" });
  // Every state-changing request carries the CSRF header (security.md).
  if (method !== "GET") headers.set("x-uniwrt-csrf", "1");
  if (options.body !== undefined) headers.set("content-type", "application/json");
  if (options.blob) headers.set("content-type", options.blob.type);
  const response = await fetch(`/api/v1${path}`, {
    method,
    headers,
    ...(options.body !== undefined && { body: JSON.stringify(options.body) }),
    ...(options.blob && { body: options.blob }),
    ...(options.signal && { signal: options.signal }),
  });
  if (!response.ok) {
    if (response.status === 401 && options.session !== false) sessionEnded?.();
    throw await toError(response);
  }
  return response;
}

async function request<T>(path: string, options: Options = {}): Promise<T> {
  const response = await send(path, options);
  if (response.status === 204) return undefined as T;
  // A 202 may carry no body (a restore's restart): no content, as with 204.
  const text = await response.text();
  return (text ? JSON.parse(text) : undefined) as T;
}

async function toError(response: Response): Promise<ApiError> {
  const retry = Number(response.headers.get("retry-after"));
  const retryAfter = Number.isFinite(retry) && retry > 0 ? retry : undefined;
  if (response.headers.get("content-type")?.startsWith("application/problem+json")) {
    const problem = (await response.json()) as {
      title?: string;
      detail?: string;
      issues?: Issue[];
    };
    return new ApiError(
      response.status,
      problem.title ?? response.statusText,
      problem.detail,
      retryAfter,
      problem.issues ?? [],
    );
  }
  const title = response.statusText || `HTTP ${response.status}`;
  return new ApiError(response.status, title, undefined, retryAfter);
}

/** A file the controller answers as an attachment, and the name it gives it. */
export interface Attachment {
  blob: Blob;
  name: string;
}

/** The body of an attachment, named by its `content-disposition` (else `fallback`). */
async function attachment(path: string, options: Options, fallback: string): Promise<Attachment> {
  const response = await send(path, options);
  const disposition = response.headers.get("content-disposition") ?? "";
  const name = /filename="([^"]+)"/.exec(disposition)?.[1] ?? fallback;
  return { blob: await response.blob(), name };
}

/** What `api.metrics.get` reads: an entity's metrics over a time range (ms). */
export interface MetricsQuery {
  entity: string;
  metrics: readonly Metric[];
  from: number;
  to: number;
  width: number;
}

/** Which stored DNS queries to read (`crates/api/src/dns_stats.rs`); empty parts left out. */
export interface DnsQueryFilter {
  /** A MAC, or the address of a client no MAC was known for. */
  client?: string | undefined;
  outcome?: DnsOutcome | undefined;
  /** Text the domain contains. */
  domain?: string | undefined;
}

/** The query string of a page of DNS queries: `before` is the previous page's `next`. */
export function dnsQueryParams(
  filter: DnsQueryFilter,
  before: string | null,
  limit: number,
): URLSearchParams {
  const params = new URLSearchParams();
  if (filter.client) params.set("client", filter.client);
  if (filter.outcome) params.set("outcome", filter.outcome);
  const domain = filter.domain?.trim();
  if (domain) params.set("domain", domain);
  if (before !== null) params.set("before", before);
  params.set("limit", String(limit));
  return params;
}

/** A log filter as the logs routes read it (`crates/api/src/logs.rs`); empty parts left out. */
export function logParams(filter: LogFilter): URLSearchParams {
  const params = new URLSearchParams();
  const list = (name: string, values: readonly (string | number)[]) => {
    if (values.length > 0) params.set(name, values.join(","));
  };
  list("nodes", filter.nodes);
  list("hosts", filter.hosts);
  list("programs", filter.programs);
  if (filter.min !== null) params.set("min", filter.min);
  if (filter.text !== null && filter.text.trim() !== "") params.set("q", filter.text);
  if (filter.annotated) params.set("annotated", "true");
  if (filter.from !== null) params.set("from", String(Math.round(filter.from)));
  if (filter.to !== null) params.set("to", String(Math.round(filter.to)));
  return params;
}

/** Which events to read, as `GET v1/events` takes them (`model::events::EventFilter`). */
export interface EventFilter {
  categories: EventCategory[];
  /** Of these kinds only, such as `client_steered` (none: every kind). */
  kinds?: string[];
  /** The least that matters to include: `warning` keeps warnings and critical ones. */
  min: EventLevel | null;
  nodes: number[];
  clients: string[];
  from: number | null;
  to: number | null;
}

/** An event filter as the events route reads it (`crates/api/src/events.rs`); empty parts left out. */
export function eventParams(filter: EventFilter): URLSearchParams {
  const params = new URLSearchParams();
  const list = (name: string, values: readonly (string | number)[]) => {
    if (values.length > 0) params.set(name, values.join(","));
  };
  list("categories", filter.categories);
  list("kinds", filter.kinds ?? []);
  list("nodes", filter.nodes);
  list("clients", filter.clients);
  if (filter.min !== null) params.set("min", filter.min);
  if (filter.from !== null) params.set("from", String(Math.round(filter.from)));
  if (filter.to !== null) params.set("to", String(Math.round(filter.to)));
  return params;
}

/** Which alerts to read, as `GET v1/alerts` takes them (`model::alerts::AlertFilter`). */
export interface AlertFilter {
  /** Only those still firing. */
  active: boolean;
  /** The least that matters to include. */
  min: EventLevel | null;
  nodes: number[];
  rules: number[];
  /** When they started. */
  from: number | null;
  to: number | null;
}

/** An alert filter as the alerts route reads it (`crates/api/src/alerts`); empty parts left out. */
export function alertParams(filter: AlertFilter): URLSearchParams {
  const params = new URLSearchParams();
  if (filter.active) params.set("active", "true");
  if (filter.min !== null) params.set("min", filter.min);
  if (filter.nodes.length > 0) params.set("nodes", filter.nodes.join(","));
  if (filter.rules.length > 0) params.set("rules", filter.rules.join(","));
  if (filter.from !== null) params.set("from", String(Math.round(filter.from)));
  if (filter.to !== null) params.set("to", String(Math.round(filter.to)));
  return params;
}

/** The local CA's certificate, as a plain link downloads it (public: needed before a login). */
export const CA_URL = "/api/v1/tls/ca.crt";

/** The typed API client; components reach the server only through this (CONVENTIONS.md). */
export const api = {
  health: (signal?: AbortSignal) => request<Health>("/health", { signal }),
  /** What the HTTPS certificate covers and the local CA's fingerprint (public). */
  tls: (signal?: AbortSignal) => request<TlsInfo>("/tls", { signal, session: false }),
  auth: {
    state: (signal?: AbortSignal) => request<AuthState>("/auth", { signal, session: false }),
    setup: (credentials: Credentials) =>
      request<UserInfo>("/auth/setup", { method: "POST", body: credentials, session: false }),
    login: (credentials: Credentials) =>
      request<UserInfo>("/auth/login", { method: "POST", body: credentials, session: false }),
    logout: () => request<void>("/auth/logout", { method: "POST", session: false }),
    /** Changes the session's own password; the user's other sessions end (D-153). */
    password: (change: PasswordChange) =>
      request<void>("/auth/password", { method: "POST", body: change }),
  },
  /** The controller's users, for admins (security.md, Users; D-153). */
  users: {
    list: (signal?: AbortSignal) => request<Account[]>("/users", { signal }),
    create: (user: NewUser) => request<UserInfo>("/users", { method: "POST", body: user }),
    /** A new role or password ends the user's sessions. */
    update: (id: number, patch: UserPatch) =>
      request<UserInfo>(`/users/${id}`, { method: "PATCH", body: patch }),
    remove: (id: number) => request<void>(`/users/${id}`, { method: "DELETE" }),
  },
  nodes: {
    list: (signal?: AbortSignal) => request<NodeSummary[]>("/nodes", { signal }),
    get: (id: NodeId, signal?: AbortSignal) => request<NodeDetail>(`/nodes/${id}`, { signal }),
    /** Starts the job that turns management on or off (admins); the `jobs` topic follows it. */
    manage: (id: NodeId, enabled: boolean) =>
      request<Job>(`/nodes/${id}/management`, { method: "PUT", body: { enabled } }),
    /** Changes the node's role (admins, D-100); the next apply renders it. */
    role: (id: NodeId, role: NodeRole) =>
      request<RoleBody>(`/nodes/${id}/role`, { method: "PUT", body: { role } }),
    /** Starts the job that swaps a managed node's basic wpad for the full one (admins, D-089). */
    wpad: (id: NodeId) => request<Job>(`/nodes/${id}/wpad`, { method: "POST" }),
    /** The node's installed packages as last read, each with its lock (D-139). */
    packages: (id: NodeId, signal?: AbortSignal) =>
      request<NodePackages>(`/nodes/${id}/packages`, { signal }),
    /** What a managed node's feeds offer, its index refreshed first: can take a minute (admins). */
    packageCatalog: (id: NodeId) =>
      request<PackageCatalog>(`/nodes/${id}/packages/catalog`, { method: "POST" }),
    /**
     * Starts the job that removes, upgrades and installs packages on a managed node (admins); 409
     * in observe mode, 422 for a locked or malformed name.
     */
    changePackages: (id: NodeId, body: PackageChanges) =>
      request<Job>(`/nodes/${id}/packages`, { method: "POST", body }),
    /**
     * Every package in the node's `/etc/config`, read live: secrets masked, each package's owner
     * and each section's raw overrides (D-143); 409 offline, 502 when the read fails.
     */
    uci: (id: NodeId, signal?: AbortSignal) => request<NodeUci>(`/nodes/${id}/uci`, { signal }),
    /** The root password the vault keeps for the node (admins; audited); 404 when it keeps none. */
    rootPassword: (id: NodeId) =>
      request<RevealedSecret>(`/nodes/${id}/root-password/reveal`, { method: "POST" }),
    /**
     * Replace, reset and remove a node (admins, D-131), each a job followed on the WS topic `jobs`;
     * 409 with the reason when the site's rules refuse it.
     */
    replace: (id: NodeId, body: ReplaceBody) =>
      request<Job>(`/nodes/${id}/replace`, { method: "POST", body }),
    reset: (id: NodeId) => request<Job>(`/nodes/${id}/reset`, { method: "POST" }),
    /** Trusts a node's changed host key once its device is checked to be its own (D-154). */
    retrust: (id: NodeId, body: RetrustBody) =>
      request<Job>(`/nodes/${id}/host-key`, { method: "POST", body }),
    decommission: (id: NodeId, body: DecommissionBody) =>
      request<Job>(`/nodes/${id}/decommission`, { method: "POST", body }),
    forget: (id: NodeId) => request<Job>(`/nodes/${id}`, { method: "DELETE" }),
    /** Configuration backups (D-126); the jobs are followed on the WS topic `jobs`. */
    backups: {
      /** The node's backups, newest first. */
      list: (id: NodeId, signal?: AbortSignal) =>
        request<Backup[]>(`/nodes/${id}/backups`, { signal }),
      /** *Back up now* (admins). */
      create: (id: NodeId) => request<Job>(`/nodes/${id}/backups`, { method: "POST" }),
      /** The `sysupgrade -b` tarball (admins; audited): a link, not a request. */
      archiveUrl: (id: NodeId, backup: BackupId) => `/api/v1/nodes/${id}/backups/${backup}/archive`,
      /** Its `/etc/config` back onto the managed node (admins; audited). */
      restore: (id: NodeId, backup: BackupId) =>
        request<Job>(`/nodes/${id}/backups/${backup}/restore`, { method: "POST" }),
    },
  },
  /** First run (adoption.md, Path E): the routers that could be the gateway to set up (admins). */
  bootstrap: {
    gateways: (signal?: AbortSignal) => request<FoundGateways>("/bootstrap/gateway", { signal }),
  },
  /** The site's desired state (lifecycle.md, Desired state & revisions). */
  site: {
    get: (signal?: AbortSignal) => request<SiteView>("/site", { signal }),
    /** Saves the next revision (admins); 409 when `base` is no longer the latest. */
    save: (save: SiteSave) => request<SiteView>("/site", { method: "PUT", body: save }),
    /** A secret of the latest revision by its path, such as a WLAN's passphrase (admins; audited). */
    reveal: (path: string) => {
      const body: RevealSecret = { path };
      return request<RevealedSecret>("/site/secrets/reveal", { method: "POST", body });
    },
  },
  /** The site as a file (lifecycle.md, Backups: Site export/import; D-130). */
  siteFile: {
    /** The latest revision without its secrets (any session). */
    export: () => attachment("/site/export", {}, "uniwrt-site.json"),
    /** The same with its secrets sealed for the passphrase (admins; audited). */
    exportSecrets: (body: SiteExportBody) =>
      attachment("/site/export", { method: "POST", body }, "uniwrt-site.json"),
    /** What importing the file would save; held 15 minutes (admins). 400 for a wrong passphrase. */
    preview: (body: SiteImportBody) =>
      request<SiteImportPreview>("/site/import/preview", { method: "POST", body }),
    /** Saves the held preview: 404 once not held, 409 when stale, 422 with errors (still held). */
    accept: (body: SiteImportAccept) =>
      request<SiteView>("/site/import/accept", { method: "POST", body }),
  },
  /** The address plan's suggestions (network.md, Address plan; D-077); nothing is saved. */
  ipam: {
    /**
     * A new network of `purpose` on `vlan` or its usual VLAN, with its /24 and pool; 409 when
     * the VLAN is taken or no VLAN or /24 is free.
     */
    network: (purpose: Exclude<Purpose, "default">, vlan?: number) =>
      request<Network>(
        `/ipam/network?purpose=${purpose}${vlan === undefined ? "" : `&vlan=${vlan}`}`,
      ),
    /**
     * The address to reserve for a client ("Fix IP"): the reservation `mac` has already, else
     * on the network holding `ip`; 404 when no network serves `ip`, 409 when it is full.
     */
    reservation: (ip: string, mac?: string) =>
      request<ReservationSuggestion>(
        `/ipam/reservation?ip=${encodeURIComponent(ip)}${mac ? `&mac=${encodeURIComponent(mac)}` : ""}`,
      ),
  },
  /** The WAN wizard (wan.md; D-075). */
  wan: {
    /** Every ISP preset, generic ones first, then by country and name. */
    presets: (signal?: AbortSignal) => request<Preset[]>("/isp/presets", { signal }),
    /**
     * Tries a WAN on the managed gateway and rolls it back (admins); the `jobs` topic follows
     * the job. 422 with the WAN's issues, 409 while the gateway is in observe mode.
     */
    test: (body: WanTestBody) => request<Job>("/wan/test", { method: "POST", body }),
    /**
     * Measures the line from the gateway (admins; D-076); `bypass_sqm` stops SQM for it (a
     * managed gateway, else 409). The `jobs` topic follows the job.
     */
    speedTest: (body: SpeedTestBody) => request<Job>("/wan/speed-test", { method: "POST", body }),
    /** The speed tests, newest first, with what the newest test of the line suggests. */
    speedTests: (signal?: AbortSignal, limit = 20) =>
      request<SpeedTests>(`/wan/speed-tests?limit=${limit}`, { signal }),
    /** The WAN quality monitor (D-144): its targets, the latest round and what it says. */
    monitor: (signal?: AbortSignal) => request<WanMonitorView>("/wan/monitor", { signal }),
    /** Saves the monitor's targets (admins; checked, 400 with why) and runs a round at once. */
    saveMonitor: (settings: WanMonitorSettings) =>
      request<WanMonitorView>("/wan/monitor", { method: "PUT", body: settings }),
  },
  /** The support bundle (D-144): a `.tar.gz` of what the controller and the nodes hold; admins. */
  support: {
    bundle: () => attachment("/support/bundle", {}, "uniwrt-support.tar.gz"),
  },
  /** Applying the site's latest revision (lifecycle.md, Render → diff → apply); admins only. */
  apply: {
    /**
     * What applying the latest revision would do to each node, read fresh from every managed
     * node (it logs in to each, so it takes seconds); nothing changes on them.
     */
    plan: (signal?: AbortSignal) => request<ApplyPlan>("/apply/plan", { signal }),
    /** Starts applying `revision`, which must still be the latest (409 otherwise); the `jobs` topic follows it. */
    start: (revision: number) => {
      const body: ApplyBody = { revision };
      return request<Job>("/apply", { method: "POST", body });
    },
  },
  /** Drift (lifecycle.md, Drift; D-074); acknowledging and muting are admins'. */
  drift: {
    get: (signal?: AbortSignal) => request<DriftState>("/drift", { signal }),
    /** Accepts the drift as it is until the file changes again; 404 without such a drift. */
    acknowledge: (node: NodeId, pkg: string) =>
      request<void>(`/nodes/${node}/drift/${encodeURIComponent(pkg)}/acknowledge`, {
        method: "POST",
      }),
    /** Stops watching the package (`true`) or watches it again. */
    mute: (node: NodeId, pkg: string, muted: boolean) => {
      const body: DriftMuteBody = { muted };
      return request<void>(`/nodes/${node}/drift/${encodeURIComponent(pkg)}/mute`, {
        method: "PUT",
        body,
      });
    },
  },
  /** Brownfield import (lifecycle.md, Brownfield import; D-073); admins only. A drift's import
   * reads only that package as its node holds it (D-074). */
  import: {
    /**
     * Reads every adopted node (it logs in to each, so it takes seconds; nothing changes on
     * them) and what importing them into the latest revision would change; the controller holds
     * it for 15 minutes.
     */
    preview: (signal?: AbortSignal, drift?: DriftTarget) => {
      const body: ImportRequest | undefined = drift ? { drift } : undefined;
      return request<ImportPreview>("/import/preview", { method: "POST", body, signal });
    },
    /** Saves the held preview `id` as the next revision: 404 once expired, 409 when stale. */
    accept: (id: string, message: string | null) => {
      const body: ImportAccept = { id, message };
      return request<SiteView>("/import/accept", { method: "POST", body });
    },
  },
  adopt: {
    /** Reads the node's host key, for the user to confirm before adopting it. */
    probe: (target: ProbeRequest) =>
      request<ProbeResult>("/adopt/probe", { method: "POST", body: target }),
    /** Starts adopting a node; the job that answers is followed on the WS topic `jobs`. */
    start: (body: AdoptBody) => request<Job>("/adopt", { method: "POST", body }),
    batch: (body: BatchAdoptBody) =>
      request<BatchAdoptResult>("/adopt/batch", { method: "POST", body }),
    /** The router this controller runs on (admins; D-166): `null` off OpenWrt. */
    local: (signal?: AbortSignal) => request<LocalGatewayView | null>("/adopt/local", { signal }),
    /** Adopts the router this controller runs on as the gateway, over loopback. */
    startLocal: (body: LocalAdoptBody) => request<Job>("/adopt/local", { method: "POST", body }),
  },
  /** Live clients come over the WS topics `clients` and `client:<mac>`. */
  clients: {
    list: (signal?: AbortSignal) => request<Client[]>("/clients", { signal }),
    get: (mac: string, signal?: AbortSignal) =>
      request<ClientDetail>(`/clients/${encodeURIComponent(mac)}`, { signal }),
    /** The client's sessions that went on at or after `since` (ms), oldest first. */
    /** What the Connection Doctor finds over the last `hours` (1–168). */
    doctor: (mac: string, hours: number, signal?: AbortSignal) =>
      request<Diagnosis>(`/clients/${encodeURIComponent(mac)}/doctor?hours=${hours}`, { signal }),
    sessions: (mac: string, since: number, signal?: AbortSignal) =>
      request<ClientSession[]>(
        `/clients/${encodeURIComponent(mac)}/sessions?since=${Math.round(since)}`,
        { signal },
      ),
    /** Gives the client an alias, or takes it away (blank or null); admins only. */
    rename: (mac: string, patch: ClientPatch) =>
      request<Client>(`/clients/${encodeURIComponent(mac)}`, { method: "PATCH", body: patch }),
    /** Deauthenticates the client on every managed access point, keeping it off a while; admins. */
    kick: (mac: string, body: ClientKick) =>
      request<KickOutcome>(`/clients/${encodeURIComponent(mac)}/kick`, { method: "POST", body }),
    /** Keeps the client off every managed access point until unblocked; admins only. */
    block: (mac: string) =>
      request<Client>(`/clients/${encodeURIComponent(mac)}/block`, { method: "PUT" }),
    unblock: (mac: string) =>
      request<Client>(`/clients/${encodeURIComponent(mac)}/block`, { method: "DELETE" }),
    /**
     * Has the gateway send the client a Wake-on-LAN packet; admins only. The first may take
     * minutes: a managed gateway without `etherwake` installs it first.
     */
    wake: (mac: string) =>
      request<WakeOutcome>(`/clients/${encodeURIComponent(mac)}/wake`, { method: "POST" }),
  },
  /** Restarts managed nodes one at a time, the gateway last: a job on the `jobs` topic; admins. */
  reboots: {
    start: (body: RebootBody) => request<Job>("/reboots", { method: "POST", body }),
  },
  /** The diagnostics toolkit (observability.md, Diagnostics toolkit; D-141, D-142). */
  diag: {
    /** The runs the controller keeps, newest first, without their lines. */
    runs: (signal?: AbortSignal) => request<DiagRun[]>("/diag/runs", { signal }),
    /** Starts a tool on a node (admins; audited): 202 with the run, which `diag:<id>` follows. */
    start: (body: DiagRunBody) => request<DiagRun>("/diag/runs", { method: "POST", body }),
    /** Stops a run (admins): the run as it is; it ends shortly. */
    stop: (id: number) => request<DiagRun>(`/diag/runs/${id}`, { method: "DELETE" }),
    /** Whether the node has each optional tool, read live from its package database; 409 offline. */
    tools: (node: NodeId, signal?: AbortSignal) =>
      request<OptionalToolStatus[]>(`/nodes/${node}/diag/tools`, { signal }),
    /** The node's neighbor cache (ARP and NDP), read live; 409 offline. */
    neighbors: (node: NodeId, signal?: AbortSignal) =>
      request<NeighborEntry[]>(`/nodes/${node}/diag/neighbors`, { signal }),
    /** Every routing table of both families, read live; 409 offline. */
    routes: (node: NodeId, signal?: AbortSignal) =>
      request<Route[]>(`/nodes/${node}/diag/routes`, { signal }),
    /** The first 4,096 tracked connections and the kernel's count, read live; 409 offline. */
    conntrack: (node: NodeId, signal?: AbortSignal) =>
      request<ConntrackTable>(`/nodes/${node}/diag/conntrack`, { signal }),
    /**
     * Starts a packet capture (admins; audited once tcpdump runs): the answer, once tcpdump has
     * written the file's header, streams the `.pcap` as it is captured, until a cap, tcpdump's end
     * or the body's cancel. 400 in tcpdump's words, 409 offline, without tcpdump or capturing.
     */
    capture: async (node: NodeId, query: CaptureQuery, signal?: AbortSignal) => {
      const params = new URLSearchParams({
        interface: query.interface,
        seconds: String(query.seconds),
        max_mib: String(query.max_mib),
      });
      if (query.filter?.trim()) params.set("filter", query.filter.trim());
      if (query.snaplen !== null) params.set("snaplen", String(query.snaplen));
      const response = await send(`/nodes/${node}/diag/capture?${params}`, { signal });
      const disposition = response.headers.get("content-disposition") ?? "";
      const name = /filename="([^"]+)"/.exec(disposition)?.[1] ?? `capture-${node}.pcap`;
      return { response, name };
    },
  },
  /** Stored time series (observability.md, Metrics). */
  metrics: {
    /** An entity's series over `from`–`to` (ms), each reduced to about `width` points. */
    get: (query: MetricsQuery, signal?: AbortSignal) => {
      const params = new URLSearchParams({
        entity: query.entity,
        metrics: query.metrics.join(","),
        from: String(Math.round(query.from)),
        to: String(Math.round(query.to)),
        width: String(Math.round(query.width)),
      });
      return request<MetricsResponse>(`/metrics?${params}`, { signal });
    },
    /** The series kept, for every entity, or for `under` and the entities below it. */
    series: (under?: string, signal?: AbortSignal) =>
      request<SeriesInfo[]>(
        under === undefined
          ? "/metrics/series"
          : `/metrics/series?under=${encodeURIComponent(under)}`,
        { signal },
      ),
  },
  /** Stored log entries (observability.md, Logs); new ones come over the WS topic `logs`. */
  logs: {
    /** Entries newest first, `limit` at a time; `before` is the previous page's `next`. */
    page: (filter: LogFilter, before: string | null, limit: number, signal?: AbortSignal) => {
      const params = logParams(filter);
      if (before !== null) params.set("before", before);
      params.set("limit", String(limit));
      return request<LogPage>(`/logs?${params}`, { signal });
    },
    /** How many entries each of `buckets` spans of the filter's range holds, by severity. */
    histogram: (filter: LogFilter, buckets: number, signal?: AbortSignal) => {
      const params = logParams(filter);
      params.set("buckets", String(Math.round(buckets)));
      return request<LogHistogram>(`/logs/histogram?${params}`, { signal });
    },
    /** The entry with `around` entries before and after it, from every source, oldest first. */
    context: (id: number, around: number, signal?: AbortSignal) =>
      request<LogContext>(`/logs/${id}/context?around=${Math.round(around)}`, { signal }),
    /** The hosts and programs that logged lately. */
    sources: (signal?: AbortSignal) => request<LogSourceList>("/logs/sources", { signal }),
    /** What each annotation id means. */
    patterns: (signal?: AbortSignal) => request<LogPatterns>("/logs/patterns", { signal }),
    /** Saved searches, shared by every user. */
    searches: (signal?: AbortSignal) => request<SavedSearches>("/logs/searches", { signal }),
    save: (name: string, filter: LogFilter) =>
      request<SavedSearch>("/logs/searches", { method: "POST", body: { name, filter } }),
    remove: (id: number) => request<void>(`/logs/searches/${id}`, { method: "DELETE" }),
  },
  /** Recorded events (observability.md, Events); new ones come over the WS topic `events`. */
  events: {
    /** Events newest first, `limit` at a time; `before` is the previous page's `next`. */
    page: (filter: EventFilter, before: string | null, limit: number, signal?: AbortSignal) => {
      const params = eventParams(filter);
      if (before !== null) params.set("before", before);
      params.set("limit", String(limit));
      return request<EventPage>(`/events?${params}`, { signal });
    },
  },
  /** Alerts (observability.md, Alerts); the active ones come over the WS topic `alerts`. */
  alerts: {
    /** Alerts newest first by start, `limit` at a time; `before` is the previous page's `next`. */
    page: (filter: AlertFilter, before: string | null, limit: number, signal?: AbortSignal) => {
      const params = alertParams(filter);
      if (before !== null) params.set("before", before);
      params.set("limit", String(limit));
      return request<AlertPage>(`/alerts?${params}`, { signal });
    },
    /** Acknowledges an alert still firing; admins only. */
    acknowledge: (id: number) =>
      request<AlertRecord>(`/alerts/${id}/acknowledge`, { method: "POST" }),
  },
  /** Alert rules, built in and the user's; changes are admins'. */
  alertRules: {
    list: (signal?: AbortSignal) => request<RuleList>("/alert-rules", { signal }),
    create: (spec: RuleSpec) => request<RuleView>("/alert-rules", { method: "POST", body: spec }),
    update: (id: number, spec: RuleSpec) =>
      request<RuleView>(`/alert-rules/${id}`, { method: "PUT", body: spec }),
    /** Deletes one of the user's rules (built-in ones are disabled instead). */
    remove: (id: number) => request<void>(`/alert-rules/${id}`, { method: "DELETE" }),
    /** Puts a built-in rule back as it shipped. */
    reset: (id: number) => request<RuleView>(`/alert-rules/${id}/reset`, { method: "POST" }),
  },
  /** Maintenance windows, on now or to come, which silence alerts; changes are admins'. */
  maintenance: {
    list: (signal?: AbortSignal) => request<WindowList>("/maintenance", { signal }),
    create: (window: NewWindow) =>
      request<MaintenanceWindow>("/maintenance", { method: "POST", body: window }),
    remove: (id: number) => request<void>(`/maintenance/${id}`, { method: "DELETE" }),
  },
  /** Where alerts are sent (ntfy, webhooks, email) and the settings they share; changes are admins'. */
  notifiers: {
    list: (signal?: AbortSignal) => request<NotifierList>("/notifiers", { signal }),
    create: (input: NotifierInput) =>
      request<NotifierView>("/notifiers", { method: "POST", body: input }),
    /** Secrets left out are kept, `null` removes one. */
    update: (id: number, input: NotifierInput) =>
      request<NotifierView>(`/notifiers/${id}`, { method: "PUT", body: input }),
    remove: (id: number) => request<void>(`/notifiers/${id}`, { method: "DELETE" }),
    /** Sends a test at once; a 502's detail says why it failed. */
    test: (test: NotifierTest) => request<void>("/notifiers/test", { method: "POST", body: test }),
    settings: (settings: NotificationSettings) =>
      request<NotificationSettings>("/notifications/settings", { method: "PUT", body: settings }),
  },
  /** The site's history (lifecycle.md, Desired state & revisions). */
  revisions: {
    /** Revisions newest first, `limit` at a time; `before` is the last one's id. */
    page: (before: number | null, limit: number, signal?: AbortSignal) => {
      const params = new URLSearchParams({ limit: String(limit) });
      if (before !== null) params.set("before", String(before));
      return request<RevisionPage>(`/revisions?${params}`, { signal });
    },
    /** The changes from `against` (its parent when `null`) to revision `id`. */
    diff: (id: number, against: number | null, signal?: AbortSignal) =>
      request<RevisionDiff>(
        `/revisions/${id}/diff${against === null ? "" : `?against=${against}`}`,
        { signal },
      ),
    /** Makes revision `id`'s document the next revision (admins); 409 when `base` is no longer the latest. */
    restore: (id: number, body: RestoreBody) =>
      request<SiteView>(`/revisions/${id}/restore`, { method: "POST", body }),
  },
  /** RF insight (wifi.md); the view itself comes over the WS topic `rf`. */
  rf: {
    get: (signal?: AbortSignal) => request<RfView>("/rf", { signal }),
    /** Queues scans of every radio, a node's, or one of its radios; admins only. */
    scan: (body: ScanRequest) => request<ScansQueued>("/rf/scans", { method: "POST", body }),
    /** Stored scans, newest first, without what they heard. */
    scans: (query: { node?: number; radio?: string; limit?: number }, signal?: AbortSignal) => {
      const params = new URLSearchParams();
      if (query.node !== undefined) params.set("node", String(query.node));
      if (query.radio !== undefined) params.set("radio", query.radio);
      if (query.limit !== undefined) params.set("limit", String(query.limit));
      return request<ScanSummary[]>(`/rf/scans?${params}`, { signal });
    },
    scanById: (id: number, signal?: AbortSignal) => request<Scan>(`/rf/scans/${id}`, { signal }),
    settings: (settings: RfSettings) =>
      request<RfSettings>("/rf/settings", { method: "PUT", body: settings }),
    /** The RF planner's plan for the site as it is (a preview: nothing is applied). */
    plan: (signal?: AbortSignal) => request<Plan>("/rf/plan", { signal }),
  },
  /** The unadopted OpenWrt devices the adopted nodes see; waits up to 3 s for new probes. */
  discovered: (signal?: AbortSignal) => request<DiscoveryReport>("/discovered", { signal }),
  /** Zero-touch provisioning (admins; adoption.md, Paths B and D): the inbox, pre-approvals and one-liners. */
  ztp: {
    inbox: (signal?: AbortSignal) => request<ZtpInbox>("/ztp/pending", { signal }),
    /** Starts adopting a waiting device; the job is followed on the WS topic `jobs`. */
    adopt: (mac: string, body: ZtpAdoptBody) =>
      request<Job>(`/ztp/pending/${encodeURIComponent(mac)}/adopt`, { method: "POST", body }),
    dismiss: (mac: string) =>
      request<void>(`/ztp/pending/${encodeURIComponent(mac)}`, { method: "DELETE" }),
    approve: (mac: string, body: ZtpApprovalBody) =>
      request<ZtpApproval>(`/ztp/approvals/${encodeURIComponent(mac)}`, { method: "PUT", body }),
    withdraw: (mac: string) =>
      request<void>(`/ztp/approvals/${encodeURIComponent(mac)}`, { method: "DELETE" }),
    /** Where the first-boot script downloads from (a link, not a request). */
    scriptUrl: (role: "ap" | "bridge" | "gateway") => `/api/v1/ztp/script?role=${role}`,
    releases: (signal?: AbortSignal) => request<FirmwareReleases>("/ztp/releases", { signal }),
    profiles: (release: string, signal?: AbortSignal) =>
      request<FirmwareProfile[]>(`/ztp/profiles?release=${encodeURIComponent(release)}`, {
        signal,
      }),
    builds: {
      create: (body: ImageBuildBody) =>
        request<ImageBuildStarted>("/ztp/builds", { method: "POST", body }),
      get: (hash: string, signal?: AbortSignal) =>
        request<ImageBuild>(`/ztp/builds/${encodeURIComponent(hash)}`, { signal }),
    },
    oneLiners: {
      create: (body: ZtpOneLinerBody) =>
        request<ZtpOneLiner>("/ztp/one-liners", { method: "POST", body }),
      get: (token: string, signal?: AbortSignal) =>
        request<ZtpOneLiner>(`/ztp/one-liners/${encodeURIComponent(token)}`, { signal }),
      withdraw: (token: string) =>
        request<void>(`/ztp/one-liners/${encodeURIComponent(token)}`, { method: "DELETE" }),
    },
  },
  /** Cables that failed the wired backhaul's probe (D-097); forgetting one (admins) has the next apply probe it again. */
  firmware: {
    catalog: (signal?: AbortSignal) => request<FirmwareCatalog>("/firmware", { signal }),
    /**
     * Works out the upgrade with an image source (D-122): ASU's or an official image reads the
     * node's packages again; an upload is checked against its board. Nothing changes on it.
     */
    plan: (node: number, body: PlanBody, signal?: AbortSignal) =>
      request<UpgradePlan>(`/firmware/nodes/${node}/plan`, { method: "POST", body, signal }),
    builds: {
      create: (node: number, body: UpgradeBody) =>
        request<ImageBuildStarted>(`/firmware/nodes/${node}/builds`, { method: "POST", body }),
      get: (hash: string, signal?: AbortSignal) =>
        request<ImageBuild>(`/firmware/builds/${encodeURIComponent(hash)}`, { signal }),
    },
    /**
     * Starts upgrading a managed node with a prepared image (D-124); the job follows on `jobs`.
     */
    install: (node: number, body: UpgradeInstallBody) =>
      request<Job>(`/firmware/nodes/${node}/install`, { method: "POST", body }),
    /** Uploaded images (D-122), listed by the catalog; the file is sent as is. */
    uploads: {
      create: (file: File) =>
        request<FirmwareUpload>(`/firmware/uploads?name=${encodeURIComponent(file.name)}`, {
          method: "POST",
          blob: file,
        }),
      remove: (sha256: string) =>
        request<void>(`/firmware/uploads/${encodeURIComponent(sha256)}`, { method: "DELETE" }),
    },
    /** The site's image sources (D-122): its GitHub repo, prereleases, the token. */
    sources: (body: SourcesBody) =>
      request<SiteSources>("/firmware/sources", { method: "PUT", body }),
    /** A node's own image source. */
    source: (node: number, body: NodeSource) =>
      request<NodeSource>(`/firmware/nodes/${node}/source`, { method: "PUT", body }),
    /**
     * Rolling upgrades (D-125): the latest 20, one, and for admins starting one (202) and its
     * pause, resume, cancel and a node's skip, each answering the rollout as it is then.
     */
    rollouts: {
      list: (signal?: AbortSignal) => request<Rollout[]>("/firmware/rollouts", { signal }),
      get: (id: number, signal?: AbortSignal) =>
        request<Rollout>(`/firmware/rollouts/${id}`, { signal }),
      create: (body: RolloutBody) =>
        request<Rollout>("/firmware/rollouts", { method: "POST", body }),
      act: (id: number, action: "pause" | "resume" | "cancel") =>
        request<Rollout>(`/firmware/rollouts/${id}/${action}`, { method: "POST" }),
      skip: (id: number, node: number) =>
        request<Rollout>(`/firmware/rollouts/${id}/nodes/${node}/skip`, { method: "POST" }),
    },
  },
  /** The controller's own update (D-123): the release on offer, its install, the automatic one. */
  /** The feed mirror (D-147): its settings and what it holds; settings and refresh for admins. */
  feeds: {
    view: (signal?: AbortSignal) => request<FeedsView>("/feeds", { signal }),
    settings: (body: MirrorSettings) =>
      request<FeedsView>("/feeds/settings", { method: "PUT", body }),
    /** Starts a refresh (409 while the mirror is off). */
    refresh: () => request<FeedsView>("/feeds/refresh", { method: "POST" }),
  },
  controller: {
    update: (signal?: AbortSignal) => request<ControllerUpdate>("/controller/update", { signal }),
    install: (body: InstallBody) =>
      request<ControllerUpdate>("/controller/update", { method: "POST", body }),
    settings: (body: ControllerUpdates) =>
      request<ControllerUpdates>("/controller/update/settings", { method: "PUT", body }),
    /** The controller's own backups (D-129): with a session; taking, downloading and the passphrase for admins. */
    backups: {
      status: (signal?: AbortSignal) =>
        request<ControllerBackupStatus>("/controller/backups", { signal }),
      /** Takes one now; answers once it is written (409 without a passphrase or while one runs). */
      create: () => request<ControllerBackup>("/controller/backups", { method: "POST" }),
      fileUrl: (name: string) => `/api/v1/controller/backups/${encodeURIComponent(name)}`,
      passphrase: (body: PassphraseBody) =>
        request<void>("/controller/backups/passphrase", { method: "PUT", body }),
    },
    /**
     * Restoring a controller backup (D-129), by an admin or, during first-run setup, anyone: the
     * upload, its unlock, the restart that puts it in place, or its discard. `session: false`
     * reads the state without ending the session on a 401 (after the restart, the restored
     * controller doesn't know this one).
     */
    restore: {
      state: (signal?: AbortSignal, session = true) =>
        request<RestoreState>("/controller/restore", { signal, session }),
      upload: (file: File) =>
        request<RestoreState>("/controller/restore", {
          method: "PUT",
          blob: file.type ? file : new Blob([file], { type: "application/octet-stream" }),
        }),
      unlock: (body: PassphraseBody) =>
        request<RestoreState>("/controller/restore/unlock", { method: "POST", body }),
      apply: () => request<void>("/controller/restore/apply", { method: "POST" }),
      discard: () => request<void>("/controller/restore", { method: "DELETE" }),
    },
  },
  /** The gateway's VPNs (network.md, VPN; D-140). */
  vpn: {
    wireguard: {
      /** The revision's peers as the gateway's tunnel reports them (any user). */
      peers: (signal?: AbortSignal) => request<VpnStatus>("/vpn/wireguard/peers", { signal }),
      /** A peer's `.conf` from the latest revision (admins; audited as a secret revealed). */
      config: (id: string) =>
        request<VpnPeerConfig>(`/vpn/wireguard/peers/${encodeURIComponent(id)}/config`, {
          method: "POST",
        }),
    },
    tailscale: {
      /** The daemon as the gateway reports it, against the site's settings (any user). */
      status: (signal?: AbortSignal) => request<TailscaleStatus>("/vpn/tailscale", { signal }),
      /** Starts a login and answers its URL (admins; audited): whoever opens it joins the tailnet. */
      login: () => request<TailscaleLogin>("/vpn/tailscale/login", { method: "POST" }),
      /** Logs the gateway out (admins; audited); its settings stay. */
      logout: () => request<TailscaleLogin>("/vpn/tailscale/logout", { method: "POST" }),
    },
  },
  /** The gateway's services beyond the site document (network.md, DHCP & local DNS; D-133). */
  services: {
    /** DNS filtering: the catalog, each list's download state, the compile and the gateway's copy. */
    blocklists: (signal?: AbortSignal) =>
      request<BlocklistsView>("/services/blocklists", { signal }),
    /** Downloads the lists again now (admins); 409 while blocking is off, saved and applied. */
    refreshBlocklists: () =>
      request<BlocklistsView>("/services/blocklists/refresh", { method: "POST" }),
    /** DNS query statistics over `range` (network.md, Query statistics). */
    dnsStats: (range: DnsRange, signal?: AbortSignal) =>
      request<DnsStats>(`/services/dns/stats?range=${range}`, { signal }),
    /** A page of the stored DNS queries, newest first. */
    dnsQueries: (
      filter: DnsQueryFilter,
      before: string | null,
      limit: number,
      signal?: AbortSignal,
    ) =>
      request<DnsQueryPage>(`/services/dns/queries?${dnsQueryParams(filter, before, limit)}`, {
        signal,
      }),
  },
  backhaul: {
    failures: (signal?: AbortSignal) =>
      request<BackhaulFailure[]>("/backhaul/failures", { signal }),
    forget: ([a, b]: readonly [CableEnd, CableEnd]) =>
      request<void>(
        `/backhaul/failures/${a.node}/${encodeURIComponent(a.port)}/${b.node}/${encodeURIComponent(b.port)}`,
        { method: "DELETE" },
      ),
  },
  /** Floor plans (D-117): everyone reads; admins edit, and each edit answers with the floor. */
  floors: {
    list: (signal?: AbortSignal) => request<Floor[]>("/floors", { signal }),
    coverage: (signal?: AbortSignal) => request<Coverage>("/floors/coverage", { signal }),
    create: (fields: FloorFields) => request<Floor>("/floors", { method: "POST", body: fields }),
    update: (id: number, fields: FloorFields) =>
      request<Floor>(`/floors/${id}`, { method: "PUT", body: fields }),
    remove: (id: number) => request<void>(`/floors/${id}`, { method: "DELETE" }),
    /** The plan, as the browser normalized it (WebP, else PNG). */
    upload: (id: number, plan: Blob) =>
      request<Floor>(`/floors/${id}/image`, { method: "PUT", blob: plan }),
    /** Where the plan's version is served; each version has its own URL, cached for good. */
    imageUrl: (id: number, version: number) => `/api/v1/floors/${id}/image?v=${version}`,
    place: (id: number, node: number, at: PlanPoint) =>
      request<Floor>(`/floors/${id}/nodes/${node}`, { method: "PUT", body: at }),
    unplace: (id: number, node: number) =>
      request<void>(`/floors/${id}/nodes/${node}`, { method: "DELETE" }),
    /** Replaces every wall of the floor. */
    walls: (id: number, walls: readonly Wall[]) =>
      request<Floor>(`/floors/${id}/walls`, { method: "PUT", body: walls }),
  },
  /** The live topology comes over the WS topic `topology`; these serve its replay and layout. */
  topology: {
    /** How far back the replay goes, and when the topology changed. */
    timeline: (signal?: AbortSignal) => request<TopologyTimeline>("/topology/timeline", { signal }),
    /** The topology at a time, as the history keeps it (no traffic or load). */
    at: (ms: number, signal?: AbortSignal) =>
      request<Topology>(`/topology/at/${Math.round(ms)}`, { signal }),
    /** The pinned vertices, shared by every user and browser. */
    layout: (signal?: AbortSignal) => request<TopologyPin[]>("/topology/layout", { signal }),
    pin: (vertex: string, at: PinRequest) =>
      request<void>(`/topology/layout/${encodeURIComponent(vertex)}`, { method: "PUT", body: at }),
    unpin: (vertex: string) =>
      request<void>(`/topology/layout/${encodeURIComponent(vertex)}`, { method: "DELETE" }),
    unpinAll: () => request<void>("/topology/layout", { method: "DELETE" }),
  },
};
