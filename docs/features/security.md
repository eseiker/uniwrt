# Security

Read this when working on authentication, sessions, TLS, secrets, node hardening, the container, or supply chain and releases.
Milestones: M1.6 (TLS, vault), M1.6b (auth and sessions), M3.1 (vault for config secrets), M9.3 (review, fuzzing).

## Threat model (home LAN)

The summary below; the full model (assets, adversaries, entry points, threats by surface and what M9.3 checks) is in [threat-model.md](threat-model.md).

| Threat | Mitigation |
|---|---|
| A LAN attacker targets the controller UI/API | HTTPS; Argon2id passwords; login rate limiting and lockout; secure session cookies; CSRF defenses; no default credentials (first-run setup) |
| A stolen backup or data volume | Secrets encrypted at rest (vault); encrypted backups |
| MITM between the controller and nodes | SSH with pinned host keys; quarantine on key change |
| Hostile data from clients or nodes (hostnames, SSIDs, DHCP options, log lines) | Treated as untrusted: strict parsing, size limits, no `innerHTML` (Solid escapes by default), a strict CSP |
| Command injection through config values | Agent ops take argv arrays and JSON, never shell strings; the UCI serializer validates and escapes values |
| A compromised node feeding bogus telemetry | Everything is validated and bounded; a node can't affect other nodes' config; anomalies raise alerts |
| A rogue device getting adopted | Adoption needs explicit admin approval: a click in the ZTP inbox, or a single-use pre-approval of a MAC that expires after 7 days, whose node must match the hello's board and MAC (D-102), or a one-liner's single-use 15-minute token whose script runs only with the SHA-256 in the command (D-103); host-key fingerprints are shown (the one-liner's device prints its own) |
| Supply-chain compromise | Locked dependencies, cargo-deny, Dependabot, SBOM and provenance attestations, signed images |

## Controller authentication & sessions

The `api` crate implements it (`crates/api/src/auth/`; D-040).

- **First-run setup:** there are no default credentials. A controller that starts without users accepts `POST /api/v1/auth/setup` for 10 minutes, then refuses it until restarted, so a forgotten controller cannot be claimed by someone else on the LAN (owner's choice). Setup creates the admin and logs them in; creating it is one statement, so two setups cannot both win. Demo mode, whose database is thrown away, creates `demo` / `demo` instead.
- **Users** (`api/src/users.rs`; D-153): lowercase usernames of 1–64 letters, digits, `.`, `_` and `-`, with the role admin or viewer. Admins list users (with each one's last activity, while a session is kept), add one with a role and a first password they hand over, change a role, set a new password, and delete one (`/api/v1/users`). A role change, a password set or a deletion ends that user's sessions, except the session asking. The last admin can't be demoted or deleted (the store checks it in the same write); an admin can't delete themselves (another admin can) or set their own password there.
- **Your own password:** anyone changes it with the current one (`POST /api/v1/auth/password`, a viewer's write too). A wrong current password answers 400 (not 401, which would end the session) and counts toward the username's login throttle; a change ends the user's other sessions and keeps this one.
- **A forgotten admin password:** `uniwrt reset-admin [USERNAME]` on the controller's host (`docker exec uniwrt /uniwrt reset-admin`) gives the admin (the only one, or the one named) a random password of 20 unambiguous characters (about 99 bits) in groups of five, prints it once and ends their sessions. It opens the database beside the running controller (WAL), so it needs no restart, and refuses a data directory without a database rather than create one. The audit log records it without an address. Shell access to the host is the proof: whoever has it has the database anyway.
- **Roles at the router** (`api/src/auth/roles.rs`; D-150): every API route needs a session unless it is one of the public few (health, TLS, the auth state, setup, login, logout, the ZTP hello; the restore's routes while setup is open); viewers read, and every state-changing route is for admins unless it is a shared view preference (saved log searches, the topology's pinned layout); reads that hold secrets or open a shell are for admins too. The layer refuses before the handler's extractors run (401, or 403 *Only admins can do this*), and handlers keep their own checks; a test drives every route the source declares through it.
- **Passwords:** at least 12 characters and at most 1,024 bytes, no composition rules (NIST SP 800-63B). Argon2id with OWASP's minimum cost (19 MiB, 2 passes, 1 lane; about 50 ms on a Raspberry Pi 4), a 128-bit salt from ring, as a PHC string, so a later cost change still verifies old hashes. Hashing runs on the blocking pool, two at a time. A login for an unknown user verifies a dummy hash (computed at startup), so it takes as long as a wrong password.
- **Throttling** (in memory, bounded to 10,000 entries per kind): a client (IPv6: its /64) with 10 failed logins in 15 minutes waits until the oldest ages out; a username with 5 failures in a row waits 1 minute, doubling to 15, until a success. Answers are 429 with `Retry-After`. The limit is asked again once a check gets its turn at the hasher, so of a burst of guesses sent at once, those still queued when it is reached are refused too (at most one goes past it; D-170). A check whose client left keeps its turn until its hash ends.
- **Writes finish** (`api/src/finish.rs`; D-170): a state-changing request runs in a task of its own, so a client that goes away (hyper then drops the handler) can't leave a revision saved without its audit entry or the engine told, or a job's targets held for a job that never started.
- **Connections** (`server/src/tls/slots.rs`; D-170): the HTTP and HTTPS listeners hold at most 512 at once, 64 per client (IPv6: its /64; loopback and the trusted proxies only count toward the whole), so one device's idle connections can't use up the file descriptors; one over a cap is closed at once.
- **Sessions:**
  - a random 256-bit token in `__Host-uniwrt-session` (`HttpOnly`, `Secure`, `SameSite=Strict`, `Path=/`, no `Domain`); the store keeps only its SHA-256, so a copy of the database cannot log in
  - they end after 7 days without a request or 30 days in all; use is recorded at most every 5 minutes; logout deletes the session, and logins delete the ended ones
  - CSRF defense: `SameSite=Strict`; state-changing API requests need `X-Uniwrt-Csrf: 1` and, when the browser sends one, our own `Origin` (`https://<host>`, from the request or a trusted proxy's `X-Forwarded-Proto`/`-Host`); `Sec-Fetch-Site: cross-site` is refused. The WebSocket upgrade (a GET, or an extended CONNECT over HTTP/2) checks `Origin` itself; its session is checked again every minute, and the socket closes (4401) when it ends (D-041)
- **Who the client is:** the listener decides (`uniwrt_api::Client`): over HTTPS the connection's peer; through a trusted proxy the rightmost `X-Forwarded-For` address that is not itself a trusted proxy. Nobody else's forwarded headers count.
- **API tokens:** scoped and revocable, for scripts (not yet).
- **2FA:** TOTP, then passkeys (WebAuthn) once the controller is served under a name with a certificate the browser trusts (backlog, D-163; not built).
- **Audit log** (`audit` table): every login, change, apply, terminal session and secret view. Recorded now: setup, logins, failed logins (with the username tried), logouts, password changes (and refusals), user changes, `reset-admin` and adoptions (with the target as detail), each with the client's address.

## HTTP response headers

Every response carries these headers (`crates/server/src/http/security.rs`); a handler that needs a different value sets it first.

- `Content-Security-Policy: default-src 'self'; img-src 'self' data:; object-src 'none'; base-uri 'none'; frame-ancestors 'none'; form-action 'self'`. There are no inline scripts or styles: the UI sets dynamic geometry through the CSSOM, which the policy allows.
- `X-Content-Type-Options: nosniff`, `X-Frame-Options: DENY`, `Referrer-Policy: no-referrer`, `Cross-Origin-Opener-Policy: same-origin` and `Cross-Origin-Resource-Policy: same-origin`.
- API responses are `Cache-Control: no-store`, and API errors are RFC 9457 problem+json.

## TLS

The controller is its own small CA (D-039, `crates/server/src/tls/`):

- **The local CA:** ECDSA P-256 (asked for by name: rcgen's default is P-384 since 0.14.11, D-168), 10 years, `pathlen:0`, created on the first run and kept in the vault (`tls/ca`). Its critical name constraints permit only `localhost`, `lan`, `home.arpa`, `local`, `internal`, the loopback, private (RFC 1918, RFC 4193), shared (100.64.0.0/10) and link-local ranges, plus the names the first run's leaf needed beyond them (the host name, `--tls-names`). So a device that trusts it cannot be fooled about any other site, even by someone who stole the CA's key. Its key is read from the vault only to sign.
- **The leaf:** ECDSA P-256, 397 days (Apple's limit is 398), server authentication only, served with the CA as its chain. It covers `localhost`, `uniwrt.lan`, the host name and `<host>.lan` (not Docker's 12-digit container IDs), loopback, the HTTPS listen address, the private addresses the host routes from, and `--tls-names` (`UNIWRT_TLS_NAMES`). A daily check reissues it 30 days before expiry, or when its names or its CA change, and swaps it in without a restart. Names the CA may not sign are left out, with a warning: configure them before the first run.
- **Trust:** `GET /api/v1/tls/ca.crt` downloads the CA (PEM, `application/x-x509-ca-cert`), and `GET /api/v1/tls` shows its SHA-256 fingerprint, which the log also prints at startup, to compare on the device. Trusting it once removes the warnings for good.
- **rustls** with the ring provider: TLS 1.3 and 1.2 with rustls' safe defaults (no post-quantum key exchange: ring has no ML-KEM, D-168), ALPN `h2` and `http/1.1`. Handshakes run concurrently, at most 128 at once and 10 s each.
- **Plain HTTP** (8080) redirects to HTTPS with a 307 (not cached, unlike 308). The exceptions carry only public data or come from a TLS-terminating proxy: the health check (Docker probes it), requests from `--trusted-proxies` (`UNIWRT_TRUSTED_PROXIES`, networks; they get the whole application). The ZTP hello is not one: devices send it over HTTPS without checking the certificate, since OpenWrt's mbedtls refuses the CA's critical name constraints, and it carries only public data (D-102).
- **No HSTS** while the certificate comes from the local CA: on a device that does not trust it, HSTS would make the warning impossible to click through. Custom certificate upload and ACME DNS-01 are in the backlog; HSTS comes with them.

## Secrets vault

- Each secret is sealed with XChaCha20-Poly1305 under an HKDF-SHA256 subkey of the master key (`uniwrt vault v1`), with a random 192-bit nonce and the secret's name as associated data, so a sealed value cannot be moved to another name (`crates/store/src/vault/`).
- **The master key** is 32 random bytes, kept as 64 hexadecimal digits: in `UNIWRT_MASTER_KEY` (the process's environment is readable by its UID and root only, but `docker inspect` shows it to anyone with Docker access: prefer the file or a Docker secret), or in a file, by default `/data/master.key` (mode 0600, created on the first run; a warning if others can read it). `--master-key-file` (`UNIWRT_MASTER_KEY_FILE`) puts the file elsewhere, such as a Docker secret, so that a copy of the data volume alone does not open the vault. Back the key up apart from the database: without it the secrets are lost.
- **Opening** the vault tries the key on every sealed row and refuses to start if any does not open, so a wrong key fails at once. A missing key file is replaced by a new key only while nothing is sealed. Opening also reseals the rows that the M1.2 stub stored unencrypted (`alg = 'plain'`, D-032). Demo mode's key exists only in memory.
- The first secrets are the controller's SSH key (`controller/ssh_key`), the local CA (`tls/ca`) and the HTTPS certificate (`tls/leaf`); the roaming key (`controller/roaming_key`, 32 random bytes) is made the first time a WLAN fast-roams, and each WLAN's 802.11r key is derived from it (features/wifi.md, Roaming; D-085); adoption adds a node's root password (`node/<id>/root_password`) when the user asks to keep it, and always the random one it gives a node that had none (sealed under `adopt/<mac>/root_password` before `passwd` runs, moved once the node is recorded; D-080). Admins can see it: `POST /api/v1/nodes/{id}/root-password/reveal` (audited).
- **Controller backups** (D-129) hold the master key with the database, so they are encrypted under a passphrase (age, scrypt) that an admin sets; the passphrase is sealed in the vault (`controller/backup_passphrase`). A restore onto a host that keeps its own key reseals every secret and node backup under that key.
- **Configuration backups** (`sysupgrade -b` tarballs hold password hashes, private host keys and Wi-Fi keys) are sealed the same way in `node_backups`, with `backup/<sha256>` as associated data (D-042).
- It holds: the controller SSH private key, node root passwords, Wi-Fi passphrases, mesh and FT keys, PPPoE credentials, WireGuard keys and notifiers' secrets (`notifier/<id>`, one JSON value: a webhook's URL and headers, an ntfy token or password, an SMTP password; D-063). The API takes notifiers' secrets but never returns them: it says which are set, and a webhook's URL only by its scheme and host.
- Config revisions store only references: each new value of a configuration secret (a Wi-Fi passphrase, the mesh key, the PPPoE password, and a raw section's option that holds one, such as a WireGuard `private_key` that brownfield import kept, D-073, or a masked option typed in the UCI explorer, D-143) is sealed under a new random name, `config/<32 hex digits>`, in the same transaction as the revision that introduces it, so older revisions keep their values and a failed save leaves nothing behind (D-065). Viewing a secret (`POST /api/v1/site/secrets/reveal`) is admin-only and audited.

## Node hardening (opt-in per node; recommended in managed mode)

- a random root password (in the vault), given at adoption to a root that had none (adoption.md)
- **SSH hardening** (M9.3a2b2, D-150), per node on its Config tab (*SSH hardening*), saved as a revision and applied like any change; the node's `ssh` (`key_only`, `management_only`) is written into its own `dropbear` file (`uniwrt_render`'s `dropbear`), so turning it on manages `dropbear`, and the package stays managed so turning it off undoes it. Render owns three options of every `dropbear` section; ports, banners and other instances stay the node's:
  - **keys only:** `PasswordAuth` and `RootPasswordAuth` `off` (else OpenWrt's `on`). The controller always logs in with its key, so it is in place and working before passwords go; the root password still opens LuCI and the console.
  - **SSH on the management network only:** `DirectInterface` is the management network's interface (the `mgmt` network, else the default one), so dropbear binds that device (`-l`): no other network reaches it, not even through the node's address there. It needs `network` managed (the interface is render's). The gateway is bound only while this controller logs in to it from inside that network's subnet (its `SSH_CONNECTION`), else the apply refuses it with the address it came from; an access point holds an address only on that network, so any route reaches it there. On the gateway this controller runs on (its login comes from loopback, D-166) render adds a server of its own, `uniwrt_loopback`, bound to `loopback` on the port of the node's first enabled server, since `DirectInterface` binds one device; it drops that section whenever the servers aren't bound or the controller isn't local, and brownfield import ignores it. Two servers on one port bound to two devices run side by side (checked in the agent containers).
  - **Never locked out:** a transaction that rewrites `dropbear` restarts its servers while the logins it was applied over live on, so the verify step checks the servers procd runs against the file (`services` set's `ssh`: each instance's flags) and then logs in anew before it confirms; otherwise everything rolls back (or the node does at its deadline). Brownfield import reads a node's own hardening back into `ssh`. Decommissioning turns passwords back on where no other key is left in `authorized_keys`, so the node isn't left without a way in.
- WAN-side SSH and LuCI blocked (the OpenWrt default)
- LuCI optional; remove it on small devices
- a controller key rotation job: add the new key → verify → remove the old one

## Container

Runs as UID/GID 65532 and works with a read-only root filesystem (it writes only to `/data`, 0700 in the image). Every command sets a 077 umask first, so each file the controller writes is 0600 and each directory 0700, in the container or on a host (`--data-dir`); serve warns when the data directory lets other users in (D-150). The image contains no shell or tools and needs no extra capabilities unless it binds ports below 1024.

## Supply chain & releases

- `Cargo.lock` and `bun.lock` are committed.
- npm dependencies are pinned to exact versions (`web/bunfig.toml`, D-027). Crates, npm packages, tools and actions are kept at their newest releases, with no cooldown (D-049); cargo-deny's advisory check and Dependabot's security updates catch known-bad versions.
- cargo-deny (advisories, licenses, bans, sources) runs in CI, osv-scanner checks the web packages' lockfile, zizmor audits the workflows, and CodeQL analyzes the Rust and TypeScript code (D-150; dev/BUILD.md).
- Dependabot covers cargo, the web packages (bun), GitHub Actions and the Dockerfile's base image, proposing releases as they come out; actions are pinned by commit SHA.
- Images ship with SBOM and provenance attestations and cosign keyless signatures; binaries ship with SHA256SUMS and build provenance attestations, and embed their dependency list (cargo-auditable).
