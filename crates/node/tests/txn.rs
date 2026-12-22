//! Transactions on real OpenWrt (TESTING.md, Agent; D-069): the footprint installs and goes,
//! and a transaction that replaces `system` and stops dnsmasq is confirmed, rolled back on
//! request, at its deadline or at boot, or refused before it changes anything. Ignored by
//! default: `just test-agent` runs these one at a time after the agent's tests, the boot test
//! last (it restarts the container `UNIWRT_NODE_CONTAINER`).

#![allow(clippy::unwrap_used)]

mod openwrt;

use std::{
    env,
    process::Command as Process,
    time::{Duration, Instant},
};

use openwrt::{adopt, run};
use serde::de::DeserializeOwned;
use uniwrt_node::{
    Credential, Error, Session, SshConfig,
    txn::{self, Command, Footprint, OpenState, Outcome, Reason, Status, TxnId, code},
};

async fn exec<T: DeserializeOwned>(session: &Session, command: &Command<T>) -> Result<T, Error> {
    command.parse(session.exec(&command.request).await?)
}

fn txn_code<T: std::fmt::Debug>(result: Result<T, Error>) -> String {
    match result {
        Err(Error::Txn { code, .. }) => code,
        other => panic!("expected an error of the tool, got {other:?}"),
    }
}

async fn status(session: &Session) -> Status {
    exec(session, &txn::status())
        .await
        .unwrap()
        .expect("the footprint is installed")
}

/// Logs in with the footprint installed and nothing open.
async fn managed() -> Session {
    managed_node().await.0
}

/// [`managed`], with what logs in to the node anew.
async fn managed_node() -> (Session, openwrt::Node) {
    let (session, node) = adopt().await;
    let start = Instant::now();
    while let Some(open) = exec(&session, &txn::status())
        .await
        .unwrap()
        .and_then(|s| s.open)
    {
        if open.state == OpenState::Applied {
            let id = TxnId::new(open.id.clone()).unwrap();
            exec(&session, &txn::rollback(&id)).await.unwrap();
        }
        assert!(start.elapsed() < Duration::from_secs(30), "still {open:?}");
        tokio::time::sleep(Duration::from_millis(250)).await;
    }
    exec(&session, &Footprint::get().install()).await.unwrap();
    (session, node)
}

async fn wait_state(session: &Session, want: OpenState) {
    let start = Instant::now();
    loop {
        let open = status(session).await.open;
        if open.as_ref().is_some_and(|open| open.state == want) {
            return;
        }
        assert!(start.elapsed() < Duration::from_secs(30), "still {open:?}");
        tokio::time::sleep(Duration::from_millis(250)).await;
    }
}

async fn wait_until(session: &Session, what: &str, script: &str) {
    let start = Instant::now();
    while !shell_ok(session, script).await {
        assert!(start.elapsed() < Duration::from_secs(15), "{what}");
        tokio::time::sleep(Duration::from_millis(250)).await;
    }
}

async fn shell_ok(session: &Session, script: &str) -> bool {
    let request = uniwrt_node::ExecRequest::new(["sh", "-c", script]);
    session.exec(&request).await.unwrap().status.success()
}

/// Enabled, and procd has its instance (which may not stay up without a network).
const DNSMASQ_ON: &str = r#"/etc/init.d/dnsmasq enabled && ubus call service list '{"name":"dnsmasq"}' | grep -q instances"#;
const DNSMASQ_OFF: &str = r#"! /etc/init.d/dnsmasq enabled && ! ubus call service list '{"name":"dnsmasq"}' | grep -q instances"#;

/// Stages and applies transaction `id`: `system` with a section marking it, dnsmasq off.
/// Returns `system` as it was.
async fn begin(session: &Session, id: &TxnId, timeout: Duration) -> String {
    let system = run(session, &["cat", "/etc/config/system"]).await;
    let marked = format!("{system}\nconfig uniwrt_test 'probe'\n\toption mark '{id}'\n");
    exec(session, &txn::stage(id, [("dnsmasq", false)]).unwrap())
        .await
        .unwrap();
    exec(session, &txn::put(id, "system", marked).unwrap())
        .await
        .unwrap();
    let checked = exec(session, &txn::check(id)).await.unwrap();
    assert_eq!(checked.packages, ["system"]);
    let armed = exec(session, &txn::apply(id, timeout)).await.unwrap();
    assert_eq!(armed.timeout_s, timeout.as_secs());
    system
}

async fn mark(session: &Session) -> String {
    let request = uniwrt_node::ExecRequest::new(["uci", "-q", "get", "system.probe.mark"]);
    String::from_utf8(session.exec(&request).await.unwrap().stdout)
        .unwrap()
        .trim()
        .to_owned()
}

/// What rolled back transaction `id`, once it did.
fn rolled_back(status: &Status, id: &TxnId) -> Option<Reason> {
    let last = status.last.as_ref()?;
    (last.id == id.as_str() && last.outcome == Outcome::RolledBack)
        .then_some(last.reason)
        .flatten()
}

#[tokio::test]
#[ignore = "needs an OpenWrt container booted with procd: just test-agent"]
async fn the_footprint_installs_by_version_and_uninstalls() {
    let (session, _) = adopt().await;
    exec(&session, &txn::uninstall()).await.unwrap();
    assert_eq!(exec(&session, &txn::status()).await.unwrap(), None);

    exec(&session, &Footprint::get().install()).await.unwrap();
    let installed = status(&session).await;
    assert_eq!(installed.version, Footprint::get().version());
    assert_eq!(installed.open, None);
    assert!(shell_ok(&session, "/etc/init.d/uniwrt-guard enabled").await);
    let keep = run(&session, &["cat", "/lib/upgrade/keep.d/uniwrt"]).await;
    assert_eq!(
        keep,
        "/etc/uniwrt/\n/etc/init.d/uniwrt-guard\n/etc/hotplug.d/iface/90-uniwrt\n"
    );
    assert!(shell_ok(&session, "[ -f /etc/hotplug.d/iface/90-uniwrt ]").await);
    // Installing again is harmless.
    exec(&session, &Footprint::get().install()).await.unwrap();

    exec(&session, &txn::uninstall()).await.unwrap();
    assert_eq!(exec(&session, &txn::status()).await.unwrap(), None);
    assert!(!shell_ok(&session, "[ -e /etc/uniwrt ] || [ -e /etc/init.d/uniwrt-guard ] || [ -e /lib/upgrade/keep.d/uniwrt ] || [ -e /etc/hotplug.d/iface/90-uniwrt ]").await);
}

#[tokio::test]
#[ignore = "needs an OpenWrt container booted with procd: just test-agent"]
async fn a_confirmed_transaction_keeps_its_packages_and_services() {
    let session = managed().await;
    let id = TxnId::new("confirmed").unwrap();
    let system = begin(&session, &id, Duration::from_secs(300)).await;
    // One transaction at a time; and confirming waits for the reload.
    let other = TxnId::new("other").unwrap();
    assert_eq!(
        txn_code(exec(&session, &txn::stage(&other, []).unwrap()).await),
        code::BUSY
    );
    wait_state(&session, OpenState::Applied).await;
    let open = status(&session).await.open.unwrap();
    assert!(
        open.remaining_s > 200 && open.remaining_s <= 300,
        "{open:?}"
    );

    exec(&session, &txn::confirm(&id)).await.unwrap();
    let after = status(&session).await;
    assert_eq!(after.open, None);
    let last = after.last.unwrap();
    assert_eq!(
        (last.id.as_str(), last.outcome),
        ("confirmed", Outcome::Confirmed)
    );
    assert_eq!(mark(&session).await, "confirmed");
    assert!(shell_ok(&session, DNSMASQ_OFF).await);
    // The guard runs nothing once the transaction is confirmed, and the journal is gone.
    assert!(!shell_ok(&session, "pgrep -f '[t]xn wait'").await);
    assert!(!shell_ok(&session, "[ -e /etc/uniwrt/journal/confirmed ]").await);
    assert_eq!(
        txn_code(exec(&session, &txn::confirm(&id)).await),
        code::EXPIRED
    );

    // Undone by another transaction, which starts dnsmasq again.
    let undo = TxnId::new("undo").unwrap();
    exec(&session, &txn::stage(&undo, [("dnsmasq", true)]).unwrap())
        .await
        .unwrap();
    exec(
        &session,
        &txn::put(&undo, "system", system.clone()).unwrap(),
    )
    .await
    .unwrap();
    exec(&session, &txn::check(&undo)).await.unwrap();
    exec(&session, &txn::apply(&undo, Duration::from_secs(60)))
        .await
        .unwrap();
    wait_state(&session, OpenState::Applied).await;
    exec(&session, &txn::confirm(&undo)).await.unwrap();
    assert_eq!(run(&session, &["cat", "/etc/config/system"]).await, system);
    wait_until(&session, "dnsmasq runs again", DNSMASQ_ON).await;
}

#[tokio::test]
#[ignore = "needs an OpenWrt container booted with procd: just test-agent"]
async fn a_rollback_restores_the_snapshot_and_the_services() {
    let session = managed().await;
    let id = TxnId::new("requested").unwrap();
    let system = begin(&session, &id, Duration::from_secs(300)).await;
    wait_state(&session, OpenState::Applied).await;
    assert_eq!(mark(&session).await, "requested");
    assert!(shell_ok(&session, DNSMASQ_OFF).await);

    exec(&session, &txn::rollback(&id)).await.unwrap();
    let after = status(&session).await;
    assert_eq!(after.open, None);
    assert_eq!(rolled_back(&after, &id), Some(Reason::Requested));
    assert_eq!(run(&session, &["cat", "/etc/config/system"]).await, system);
    wait_until(&session, "dnsmasq runs again", DNSMASQ_ON).await;
    assert_eq!(
        txn_code(exec(&session, &txn::rollback(&id)).await),
        code::EXPIRED
    );
}

/// A live apply (D-113) installs `system` with no change for `reload_config` to fire, and its
/// rollback restarts the radios it named (`wifi down`, `wifi up`: a stub, without Wi-Fi here).
#[tokio::test]
#[ignore = "needs an OpenWrt container booted with procd: just test-agent"]
async fn a_live_apply_reloads_nothing_and_its_rollback_restarts_the_radios() {
    let session = managed().await;
    let stub = "[ -x /sbin/wifi ] || { printf '#!/bin/sh\\necho \"$*\" >>/var/run/uniwrt-wifi.log\\n' \
        >/sbin/wifi && chmod 755 /sbin/wifi && touch /var/run/uniwrt-wifi.stub; }; \
        rm -f /var/run/uniwrt-wifi.log; reload_config";
    assert!(shell_ok(&session, stub).await);
    let id = TxnId::new("live").unwrap();
    let system = run(&session, &["cat", "/etc/config/system"]).await;
    let marked = format!("{system}\nconfig uniwrt_test 'probe'\n\toption mark '{id}'\n");
    exec(&session, &txn::stage(&id, []).unwrap()).await.unwrap();
    exec(&session, &txn::put(&id, "system", marked).unwrap())
        .await
        .unwrap();
    exec(&session, &txn::check(&id)).await.unwrap();
    let live = txn::apply_live(&id, Duration::from_secs(300), ["radio0"]).unwrap();
    exec(&session, &live).await.unwrap();
    wait_state(&session, OpenState::Applied).await;
    assert_eq!(mark(&session).await, "live");
    let quiet = r#"s=$(uci show system | md5sum) && grep -qx "${s%% *}  /var/run/config.check/system" /var/run/config.md5"#;
    assert!(
        shell_ok(&session, quiet).await,
        "reload_config would fire system"
    );

    exec(&session, &txn::rollback(&id)).await.unwrap();
    assert_eq!(run(&session, &["cat", "/etc/config/system"]).await, system);
    if shell_ok(&session, "[ -f /var/run/uniwrt-wifi.stub ]").await {
        let log = run(&session, &["cat", "/var/run/uniwrt-wifi.log"]).await;
        assert_eq!(log, "down radio0\nup radio0\n");
        assert!(
            shell_ok(
                &session,
                "rm -f /sbin/wifi /var/run/uniwrt-wifi.stub /var/run/uniwrt-wifi.log"
            )
            .await
        );
    }
}

/// Stages `system` with a mark and dnsmasq off, then applies it with a countdown of `wait`
/// (the mesh's cutover, M6.1 b2).
async fn schedule(session: &Session, id: &TxnId, wait: Duration) -> txn::Armed {
    let system = run(session, &["cat", "/etc/config/system"]).await;
    let marked = format!("{system}\nconfig uniwrt_test 'probe'\n\toption mark '{id}'\n");
    exec(session, &txn::stage(id, [("dnsmasq", false)]).unwrap())
        .await
        .unwrap();
    exec(session, &txn::put(id, "system", marked).unwrap())
        .await
        .unwrap();
    exec(session, &txn::check(id)).await.unwrap();
    exec(session, &txn::apply_at(id, Duration::from_secs(60), wait))
        .await
        .unwrap()
}

/// A scheduled apply installs at once and reloads, and stops what goes off, only when its
/// countdown ends; its timer counts from then. Rolled back before that, nothing ever stopped.
#[tokio::test]
#[ignore = "needs an OpenWrt container booted with procd: just test-agent"]
async fn a_scheduled_apply_waits_for_its_countdown() {
    let session = managed().await;
    let id = TxnId::new("scheduled").unwrap();
    let armed = schedule(&session, &id, Duration::from_secs(8)).await;
    let started = Instant::now();
    assert_eq!(armed.timeout_s, 60);
    assert!(
        armed.wait_ms.is_some_and(|ms| (6000..=8000).contains(&ms)),
        "{armed:?}"
    );
    assert_eq!(mark(&session).await, "scheduled");
    let open = status(&session).await.open.unwrap();
    assert_eq!(open.state, OpenState::Reloading);
    assert!(open.remaining_s >= 65, "{open:?}");
    assert!(
        shell_ok(&session, DNSMASQ_ON).await,
        "dnsmasq stopped early"
    );
    wait_state(&session, OpenState::Applied).await;
    assert!(
        started.elapsed() >= Duration::from_secs(5),
        "reloaded early"
    );
    assert!(shell_ok(&session, DNSMASQ_OFF).await);
    let log = run(&session, &["sh", "-c", "logread -e uniwrt-txn | tail -n 1"]).await;
    assert!(log.contains("scheduled reloads as scheduled"), "{log}");
    exec(&session, &txn::rollback(&id)).await.unwrap();
    wait_until(&session, "dnsmasq back on", DNSMASQ_ON).await;

    // Rolled back during the countdown: dnsmasq never stops, and the reload never comes.
    let id = TxnId::new("unscheduled").unwrap();
    schedule(&session, &id, Duration::from_secs(5)).await;
    exec(&session, &txn::rollback(&id)).await.unwrap();
    assert_eq!(
        rolled_back(&status(&session).await, &id),
        Some(Reason::Requested)
    );
    tokio::time::sleep(Duration::from_secs(7)).await;
    assert!(shell_ok(&session, DNSMASQ_ON).await, "dnsmasq stopped");
    assert_eq!(mark(&session).await, "");
    assert!(status(&session).await.open.is_none());

    // The countdown is in milliseconds, up to ten minutes.
    let too_long = uniwrt_node::ExecRequest::new([txn::TOOL, "apply", "x", "60", "+600001"]);
    let out = session.exec(&too_long).await.unwrap();
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stdout).contains(code::BAD_REQUEST));
}

/// How often `port` lost its carrier, and whether it has one now.
async fn carrier(session: &Session, port: &str) -> (u32, bool) {
    let dir = format!("/sys/class/net/{port}");
    let lost = run(session, &["cat", &format!("{dir}/carrier_down_count")]).await;
    let up = run(session, &["cat", &format!("{dir}/carrier")]).await;
    (lost.trim().parse().unwrap(), up.trim() == "1")
}

async fn wait_carrier(session: &Session, port: &str, lost: u32) {
    let start = Instant::now();
    loop {
        let now = carrier(session, port).await;
        if now == (lost, true) {
            return;
        }
        assert!(
            start.elapsed() < Duration::from_secs(15),
            "{port}: {now:?}, not ({lost}, true)"
        );
        tokio::time::sleep(Duration::from_millis(250)).await;
    }
}

#[tokio::test]
#[ignore = "needs an OpenWrt container booted with procd: just test-agent"]
async fn a_bounce_drops_the_carrier_once_applied_and_again_at_a_rollback() {
    let session = managed().await;
    // A cable inside the node: what `uwa` does, its peer `uwb` sees. BusyBox's `ip` names the
    // peer itself, so it is found by its index and renamed.
    let cable = r#"ip link del uwa 2>/dev/null; ip link add uwa type veth || exit 1
        peer=$(cat /sys/class/net/uwa/iflink)
        for dev in /sys/class/net/*; do
            [ "$(cat "$dev/ifindex")" = "$peer" ] && name=${dev##*/}
        done
        ip link set "$name" name uwb && ip link set uwa up && ip link set uwb up"#;
    assert!(shell_ok(&session, cable).await, "a veth pair");
    let id = TxnId::new("bounce").unwrap();
    let bounce = txn::bounce(["uwa"], Duration::from_secs(1)).unwrap();
    assert_eq!(txn_code(exec(&session, &bounce).await), code::BAD_REQUEST);

    begin(&session, &id, Duration::from_secs(300)).await;
    wait_state(&session, OpenState::Applied).await;
    let missing = txn::bounce(["uwa", "nosuch0"], Duration::from_secs(1)).unwrap();
    assert_eq!(txn_code(exec(&session, &missing).await), code::NOT_FOUND);
    let (lost, up) = carrier(&session, "uwb").await;
    assert!(up, "the cable is up");
    assert_eq!(exec(&session, &bounce).await.unwrap().ports, 1);
    wait_carrier(&session, "uwb", lost + 1).await;

    // The rollback bounces it once more, so the hosts behind it return.
    exec(&session, &txn::rollback(&id)).await.unwrap();
    wait_carrier(&session, "uwb", lost + 2).await;
    wait_until(&session, "dnsmasq runs again", DNSMASQ_ON).await;
    assert!(shell_ok(&session, "ip link del uwa").await);
}

#[tokio::test]
#[ignore = "needs an OpenWrt container booted with procd: just test-agent"]
async fn an_unconfirmed_transaction_rolls_back_at_its_deadline() {
    let session = managed().await;
    let id = TxnId::new("deadline").unwrap();
    let system = begin(&session, &id, txn::MIN_TIMEOUT).await;
    wait_state(&session, OpenState::Applied).await;
    // Extending moves the deadline.
    let armed = exec(&session, &txn::extend(&id, Duration::from_secs(40)))
        .await
        .unwrap();
    assert_eq!(armed.timeout_s, 40);
    // The timer survives being killed: procd starts it again.
    run(
        &session,
        &["sh", "-c", "kill $(pgrep -f '[t]xn wait') || true"],
    )
    .await;
    let start = Instant::now();
    let reason = loop {
        if let Some(reason) = rolled_back(&status(&session).await, &id) {
            break reason;
        }
        assert!(start.elapsed() < Duration::from_secs(60), "not rolled back");
        tokio::time::sleep(Duration::from_millis(500)).await;
    };
    assert_eq!(reason, Reason::Timeout);
    assert!(
        start.elapsed() >= Duration::from_secs(30),
        "{:?}",
        start.elapsed()
    );
    assert_eq!(run(&session, &["cat", "/etc/config/system"]).await, system);
    wait_until(&session, "dnsmasq runs again", DNSMASQ_ON).await;
    assert_eq!(
        txn_code(exec(&session, &txn::confirm(&id)).await),
        code::EXPIRED
    );
}

#[tokio::test]
#[ignore = "needs an OpenWrt container booted with procd: just test-agent"]
async fn invalid_transactions_are_refused_before_anything_changes() {
    let session = managed().await;
    let system = run(&session, &["cat", "/etc/config/system"]).await;
    let id = TxnId::new("invalid").unwrap();
    exec(&session, &txn::stage(&id, []).unwrap()).await.unwrap();
    assert_eq!(
        txn_code(exec(&session, &txn::check(&id)).await),
        code::BAD_REQUEST
    );
    exec(
        &session,
        &txn::put(&id, "system", "config a b c d\n").unwrap(),
    )
    .await
    .unwrap();
    assert_eq!(
        txn_code(exec(&session, &txn::check(&id)).await),
        code::INVALID
    );
    let apply = exec(&session, &txn::apply(&id, Duration::from_secs(60))).await;
    assert_eq!(txn_code(apply), code::BAD_REQUEST);
    exec(
        &session,
        &txn::stage(&id, [("no-such-service", true)]).unwrap(),
    )
    .await
    .unwrap();
    assert_eq!(
        txn_code(exec(&session, &txn::check(&id)).await),
        code::INVALID
    );
    let short = exec(&session, &txn::apply(&id, Duration::from_secs(5))).await;
    assert_eq!(txn_code(short), code::BAD_REQUEST);
    assert_eq!(status(&session).await.open, None);
    assert_eq!(run(&session, &["cat", "/etc/config/system"]).await, system);
}

/// Waits until transaction `id` rolled back, and says why.
async fn wait_rolled_back(session: &Session, id: &TxnId, within: Duration) -> Reason {
    let start = Instant::now();
    loop {
        if let Some(reason) = rolled_back(&status(session).await, id) {
            return reason;
        }
        assert!(start.elapsed() < within, "not rolled back");
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
}

#[tokio::test]
#[ignore = "needs an OpenWrt container booted with procd: just test-agent"]
async fn an_apply_whose_journal_cannot_be_written_changes_nothing() {
    let session = managed().await;
    let system = run(&session, &["cat", "/etc/config/system"]).await;
    let id = TxnId::new("nojournal").unwrap();
    exec(&session, &txn::stage(&id, [("dnsmasq", false)]).unwrap())
        .await
        .unwrap();
    let marked = format!("{system}\nconfig uniwrt_test 'probe'\n\toption mark '{id}'\n");
    exec(&session, &txn::put(&id, "system", marked).unwrap())
        .await
        .unwrap();
    exec(&session, &txn::check(&id)).await.unwrap();
    // A directory where the journal's last write goes fails it, as a full flash would.
    run(
        &session,
        &["mkdir", "-p", "/etc/uniwrt/journal/current.tmp"],
    )
    .await;
    let apply = exec(&session, &txn::apply(&id, Duration::from_secs(60))).await;
    run(&session, &["rmdir", "/etc/uniwrt/journal/current.tmp"]).await;
    assert_eq!(txn_code(apply), code::FAILED);
    assert_eq!(status(&session).await.open, None);
    assert_eq!(run(&session, &["cat", "/etc/config/system"]).await, system);
    assert!(!shell_ok(&session, "[ -e /etc/uniwrt/journal/nojournal ]").await);
    wait_until(&session, "dnsmasq still runs", DNSMASQ_ON).await;
}

#[tokio::test]
#[ignore = "needs an OpenWrt container booted with procd: just test-agent"]
async fn a_corrupt_deadline_rolls_back_at_once() {
    let session = managed().await;
    let id = TxnId::new("corrupt").unwrap();
    let system = begin(&session, &id, Duration::from_secs(600)).await;
    wait_state(&session, OpenState::Applied).await;
    run(
        &session,
        &[
            "sh",
            "-c",
            "echo garbage >/etc/uniwrt/journal/corrupt/deadline",
        ],
    )
    .await;
    let reason = wait_rolled_back(&session, &id, Duration::from_secs(30)).await;
    assert_eq!(reason, Reason::Timeout);
    assert_eq!(run(&session, &["cat", "/etc/config/system"]).await, system);
    wait_until(&session, "dnsmasq runs again", DNSMASQ_ON).await;
}

#[tokio::test]
#[ignore = "needs an OpenWrt container booted with procd: just test-agent"]
async fn a_rollback_that_cannot_restore_keeps_its_snapshot_and_tries_again() {
    let session = managed().await;
    let id = TxnId::new("restore").unwrap();
    let system = begin(&session, &id, Duration::from_secs(600)).await;
    wait_state(&session, OpenState::Applied).await;
    // A directory where the restore writes `system` fails it, as a full flash would.
    run(&session, &["mkdir", "-p", "/etc/config/system.uniwrt/x"]).await;
    let rollback = exec(&session, &txn::rollback(&id)).await;
    let open = status(&session).await.open;
    let kept = shell_ok(&session, "[ -f /etc/uniwrt/journal/restore/config/system ]").await;
    run(&session, &["rm", "-rf", "/etc/config/system.uniwrt"]).await;
    assert_eq!(txn_code(rollback), code::FAILED);
    assert_eq!(open.map(|open| open.state), Some(OpenState::RollingBack));
    assert!(kept, "the snapshot is kept");
    // The timer tries again, for the same reason.
    let reason = wait_rolled_back(&session, &id, Duration::from_secs(40)).await;
    assert_eq!(reason, Reason::Requested);
    assert_eq!(run(&session, &["cat", "/etc/config/system"]).await, system);
    wait_until(&session, "dnsmasq runs again", DNSMASQ_ON).await;
}

/// 24.10's ddns-scripts forks its updaters from the init script rather than through procd: the
/// tool's lock must not go with them, or confirm and the timer's rollback would wait for good.
#[tokio::test]
#[ignore = "needs an OpenWrt container booted with procd: just test-agent"]
async fn a_daemon_that_a_service_forks_does_not_hold_the_lock() {
    let session = managed().await;
    let service = r"printf '%s\n' '#!/bin/sh /etc/rc.common' 'START=95' 'start() { sleep 97 & }' \
        'stop() { kill $(pgrep -f [s]leep.97); }' >/etc/init.d/uw_forks
        chmod 755 /etc/init.d/uw_forks";
    assert!(shell_ok(&session, service).await);

    let id = TxnId::new("forks").unwrap();
    exec(&session, &txn::stage(&id, [("uw_forks", true)]).unwrap())
        .await
        .unwrap();
    exec(&session, &txn::check(&id)).await.unwrap();
    exec(&session, &txn::apply(&id, Duration::from_secs(60)))
        .await
        .unwrap();
    wait_state(&session, OpenState::Applied).await;
    let runs = shell_ok(&session, "pgrep -f '[s]leep 97'").await;
    let confirmed =
        tokio::time::timeout(Duration::from_secs(10), exec(&session, &txn::confirm(&id))).await;
    // Gone before the asserts: the other tests need the lock too.
    let gone = "/etc/init.d/uw_forks stop; /etc/init.d/uw_forks disable; rm /etc/init.d/uw_forks";
    assert!(shell_ok(&session, gone).await);
    assert!(runs, "the daemon runs once the transaction is applied");
    confirmed.expect("the lock is free").unwrap();
    assert_eq!(status(&session).await.open, None);
}

/// Last: it restarts the container, after which only `docker exec` reaches it.
#[tokio::test]
#[ignore = "needs an OpenWrt container booted with procd: just test-agent"]
async fn the_guard_rolls_back_an_open_transaction_at_boot() {
    let container = env::var("UNIWRT_NODE_CONTAINER").expect("UNIWRT_NODE_CONTAINER");
    let session = managed().await;
    let id = TxnId::new("boot").unwrap();
    let system = begin(&session, &id, Duration::from_secs(600)).await;
    wait_state(&session, OpenState::Applied).await;
    // A snapshot that a power cut left behind.
    assert!(shell_ok(&session, "mkdir -p /etc/uniwrt/journal/orphan/config").await);
    session.close().await;

    let docker = |args: &[&str]| Process::new("docker").args(args).output().unwrap();
    assert!(docker(&["restart", "-t", "2", &container]).status.success());
    let inside = |script: &str| docker(&["exec", &container, "sh", "-c", script]);
    let start = Instant::now();
    while !inside("ubus call network.interface.lan status | grep -q '\"up\": true'")
        .status
        .success()
    {
        assert!(
            start.elapsed() < Duration::from_secs(60),
            "the container did not boot"
        );
        std::thread::sleep(Duration::from_millis(250));
    }
    let last = String::from_utf8(inside("cat /etc/uniwrt/journal/last").stdout).unwrap();
    assert!(
        last.contains("\"id\":\"boot\"") && last.contains("\"reason\":\"boot\""),
        "{last}"
    );
    assert!(
        !inside("[ -e /etc/uniwrt/journal/current ]")
            .status
            .success()
    );
    let snapshots = String::from_utf8(inside("ls -d /etc/uniwrt/journal/*/").stdout).unwrap();
    assert_eq!(snapshots, "", "no snapshot stays on the flash");
    let restored = String::from_utf8(inside("cat /etc/config/system").stdout).unwrap();
    assert_eq!(restored, system);
    let start = Instant::now();
    while !inside(DNSMASQ_ON).status.success() {
        assert!(
            start.elapsed() < Duration::from_secs(15),
            "dnsmasq does not run after boot"
        );
        std::thread::sleep(Duration::from_millis(250));
    }
}

/// dropbear as render writes a stock node's file hardened (D-150), bound to `iface`.
fn hardened_dropbear(iface: &str) -> String {
    format!(
        "\nconfig dropbear 'main'\n\toption enable '1'\n\toption PasswordAuth 'off'\n\
         \toption RootPasswordAuth 'off'\n\toption Port '22'\n\toption DirectInterface '{iface}'\n\n"
    )
}

/// procd's dropbear instances, as the agent's `services` set reads them.
const DROPBEAR: &str = r#"ubus call service list '{"name":"dropbear"}'"#;

async fn login(node: &openwrt::Node, credential: &Credential) -> Result<Session, Error> {
    Session::connect(
        &node.target,
        None,
        &node.host_key,
        credential,
        &SshConfig::default(),
    )
    .await
}

/// A new login with the key, within 15 s (the server restarts after the reload).
async fn key_login(node: &openwrt::Node) -> Session {
    let start = Instant::now();
    loop {
        match login(node, &Credential::Key(node.key.clone())).await {
            Ok(session) => return session,
            Err(err) => assert!(start.elapsed() < Duration::from_secs(15), "{err}"),
        }
        tokio::time::sleep(Duration::from_millis(250)).await;
    }
}

fn password() -> Credential {
    Credential::Password(zeroize::Zeroizing::new(
        env::var("UNIWRT_NODE_PASSWORD").expect("UNIWRT_NODE_PASSWORD"),
    ))
}

/// Applies `dropbear` as transaction `id` and waits for its servers to run with `flags`.
async fn apply_dropbear(session: &Session, id: &TxnId, text: String, flags: &str) {
    exec(session, &txn::stage(id, []).unwrap()).await.unwrap();
    exec(session, &txn::put(id, "dropbear", text).unwrap())
        .await
        .unwrap();
    exec(session, &txn::check(id)).await.unwrap();
    exec(session, &txn::apply(id, Duration::from_secs(300)))
        .await
        .unwrap();
    wait_state(session, OpenState::Applied).await;
    wait_until(
        session,
        "dropbear runs as applied",
        &format!("{DROPBEAR} | tr -d ' \\t\\n' | grep -q '{flags}'"),
    )
    .await;
}

#[tokio::test]
#[ignore = "needs an OpenWrt container booted with procd: just test-agent"]
async fn hardened_ssh_takes_keys_alone_and_a_lockout_rolls_back() {
    let (session, node) = managed_node().await;
    let before = run(&session, &["cat", "/etc/config/dropbear"]).await;

    // Keys only, on lan's bridge alone: the key logs in anew, a password doesn't.
    let id = TxnId::new("hardened").unwrap();
    apply_dropbear(&session, &id, hardened_dropbear("lan"), r#""-l","br-lan""#).await;
    let ps = run(&session, &["sh", "-c", DROPBEAR]).await;
    assert!(ps.contains(r#""-s""#) && ps.contains(r#""-g""#), "{ps}");
    let fresh = key_login(&node).await;
    assert_eq!(run(&fresh, &["echo", "in"]).await, "in\n");
    // Bound to lan's bridge alone, nothing answers on loopback: the controller on its own
    // gateway needs a server there too (D-166).
    let silent = run(
        &fresh,
        &[
            "sh",
            "-c",
            "(sleep 1) | nc 127.0.0.1 22 2>/dev/null | head -c 8",
        ],
    )
    .await;
    assert_eq!(silent, "", "a server answered on loopback");
    let refused = login(&node, &password()).await;
    assert!(
        matches!(refused, Err(Error::AuthRejected { .. })),
        "{refused:?}"
    );
    // The login the transaction ran over outlived the restart, and rolls it back.
    exec(&session, &txn::rollback(&id)).await.unwrap();
    wait_until(
        &session,
        "dropbear takes passwords again",
        &format!("! {DROPBEAR} | grep -q '\"-s\"'"),
    )
    .await;
    assert_eq!(
        run(&session, &["cat", "/etc/config/dropbear"]).await,
        before
    );
    let start = Instant::now();
    while let Err(err) = login(&node, &password()).await {
        assert!(start.elapsed() < Duration::from_secs(15), "{err}");
        tokio::time::sleep(Duration::from_millis(250)).await;
    }

    // On the gateway it runs on, the controller keeps a server on loopback beside the bound one
    // (D-166): two servers on one port, each bound to its device; both take a login.
    let id = TxnId::new("loopback").unwrap();
    let both = format!(
        "{}config dropbear 'uniwrt_loopback'\n\toption enable '1'\n\toption PasswordAuth 'off'\n\
         \toption RootPasswordAuth 'off'\n\toption Port '22'\n\toption DirectInterface 'loopback'\n\n",
        hardened_dropbear("lan")
    );
    apply_dropbear(&session, &id, both, r#""-l","lo""#).await;
    let ps = run(
        &session,
        &["sh", "-c", &format!("{DROPBEAR} | tr -d ' \\t\\n'")],
    )
    .await;
    assert!(ps.contains(r#""-l","br-lan""#), "{ps}");
    let fresh = key_login(&node).await;
    let start = Instant::now();
    loop {
        let banner = run(
            &fresh,
            // BusyBox's nc has no timeout: a second of input keeps it reading.
            &["sh", "-c", "(sleep 1) | nc 127.0.0.1 22 | head -c 8"],
        )
        .await;
        if banner == "SSH-2.0-" {
            break;
        }
        assert!(
            start.elapsed() < Duration::from_secs(15),
            "nothing answers SSH on loopback: {banner:?}"
        );
        tokio::time::sleep(Duration::from_millis(250)).await;
    }
    exec(&session, &txn::rollback(&id)).await.unwrap();
    let start = Instant::now();
    while let Err(err) = login(&node, &password()).await {
        assert!(start.elapsed() < Duration::from_secs(15), "{err}");
        tokio::time::sleep(Duration::from_millis(250)).await;
    }

    // Bound where this controller doesn't come from: no new login gets in, and the old one
    // rolls it back (as the apply's verify would, or the deadline).
    let id = TxnId::new("locked-out").unwrap();
    apply_dropbear(&session, &id, hardened_dropbear("loopback"), r#""-l","lo""#).await;
    for _ in 0..3 {
        let shut = login(&node, &Credential::Key(node.key.clone())).await;
        assert!(shut.is_err(), "a login got in through lo");
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
    exec(&session, &txn::rollback(&id)).await.unwrap();
    let back = key_login(&node).await;
    assert_eq!(run(&back, &["cat", "/etc/config/dropbear"]).await, before);
}
