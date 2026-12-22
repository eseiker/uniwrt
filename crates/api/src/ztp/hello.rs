//! `POST /api/v1/ztp/hello`, without a session (features/adoption.md, Path B; D-102): a ZTP
//! device's call home. The hello is checked ([`ZtpHello`]: a unicast MAC, an OpenSSH host key,
//! short printable strings), kept in the inbox under its MAC with the request's address (at
//! most [`ZtpInbox::MAX_PENDING`] devices, the least recently seen dropped), and answered with the
//! device's state. A hello with a one-liner's fetched token (Path D, D-103), else a
//! pre-approved MAC's first hello, uses it up and starts the adoption. Each client (IPv6: its /64) may send [`PER_WINDOW`] hellos per [`WINDOW`]; the
//! device's script sends one a minute.

use std::{
    collections::{HashMap, VecDeque},
    net::IpAddr,
    sync::{Mutex, PoisonError},
    time::Duration,
};

use axum::{
    Json,
    extract::{State, rejection::JsonRejection},
};
use tokio::time::Instant;
use tracing::{info, warn};
use uniwrt_core::client_key;
use uniwrt_model::{
    job::JobState,
    user::{AuditAction, AuditEntry},
    ztp::{HelloAnswer, HelloState, ZtpApproval, ZtpHello, ZtpInbox, ZtpOneLiner},
};
use uniwrt_store::{AuditRepo as _, NodeRepo as _, ZtpRepo as _};

use crate::{Api, ApiError, ApiResult, Client};

pub(crate) const WINDOW: Duration = Duration::from_mins(10);
pub(crate) const PER_WINDOW: usize = 20;
const MAX_TRACKED: usize = 10_000;

pub(crate) async fn hello(
    State(api): State<Api>,
    client: Client,
    body: Result<Json<ZtpHello>, JsonRejection>,
) -> ApiResult<Json<HelloAnswer>> {
    if let Some(wait) = api.hellos().hit(client.ip) {
        return Err(ApiError::TooManyRequests(wait));
    }
    let Json(hello) = body?;
    let device =
        uniwrt_node::ztp::pending(&hello, client.ip, api.now()).map_err(ApiError::BadRequest)?;
    let mac = device.mac;
    let answer = |state| Ok(Json(HelloAnswer { state }));

    let now = api.now();
    // A node reset to its defaults awaits this device (D-131): its record isn't adopted, and
    // its approval stays until the adoption records the device (any path may).
    let awaiting = api
        .store()
        .ztp_approvals(now)
        .await?
        .into_iter()
        .find(|approval| approval.mac == mac && approval.node.is_some());
    if awaiting.is_none()
        && api
            .store()
            .nodes()
            .await?
            .iter()
            .any(|node| node.mac == mac)
    {
        api.store().forget_ztp_pending(mac).await?;
        return answer(HelloState::Adopted);
    }
    let stored = api.store().ztp_hello(device, ZtpInbox::MAX_PENDING).await?;
    match super::job_state(&api, &stored).await? {
        Some(JobState::Running) => return answer(HelloState::Adopting),
        // An earlier adoption of the device, before its reset, doesn't count.
        Some(JobState::Succeeded) if awaiting.is_none() => return answer(HelloState::Adopted),
        _ => {}
    }
    // A one-liner's token first, then a pre-approval of the MAC.
    let redeemed = hello
        .token
        .as_deref()
        .and_then(|token| api.one_liners().redeem(token, mac, now));
    let grant = if let Some(one_liner) = redeemed {
        Grant::OneLiner(one_liner)
    } else if let Some(approval) = awaiting {
        Grant::Approval(approval)
    } else {
        let Some(approval) = api.store().take_ztp_approval(mac, now).await? else {
            info!(%mac, address = %stored.address, "a ZTP device waits for adoption");
            return answer(HelloState::Pending);
        };
        Grant::Approval(approval)
    };
    let (name, role, by, how) = match &grant {
        Grant::OneLiner(one) => (
            one.name.clone(),
            Some(one.role),
            &one.created_by,
            "a one-liner",
        ),
        Grant::Approval(approval) => (
            approval.name.clone(),
            approval.role,
            &approval.created_by,
            "pre-approved",
        ),
    };
    match super::start(&api, &stored, name, role, None, None).await {
        Ok(job) => {
            api.store()
                .record(AuditEntry {
                    at: api.now(),
                    action: AuditAction::Adopt,
                    user_id: None,
                    username: by.clone(),
                    ip: Some(client.ip.to_string()),
                    detail: Some(format!(
                        "{mac} {how} by {}, at {}, job {}",
                        by.as_deref().unwrap_or("an admin"),
                        stored.address,
                        job.id
                    )),
                })
                .await?;
            answer(HelloState::Adopting)
        }
        Err(err) => {
            // Not used after all: the next hello tries again.
            warn!(%mac, %err, "cannot adopt a {how} ZTP device");
            match grant {
                Grant::OneLiner(one) => api.one_liners().restore(&one.token, api.now()),
                Grant::Approval(approval) => api.store().put_ztp_approval(approval).await?,
            }
            answer(HelloState::Pending)
        }
    }
}

/// What lets a hello start its device's adoption.
enum Grant {
    OneLiner(ZtpOneLiner),
    Approval(ZtpApproval),
}

/// Hellos per client within [`WINDOW`], in memory and bounded; lost at restart, which only
/// lifts the limit early.
#[derive(Default)]
pub(crate) struct HelloLimiter {
    clients: Mutex<HashMap<IpAddr, VecDeque<Instant>>>,
}

impl HelloLimiter {
    /// Counts a hello from `ip`; how long it must wait instead, when over the limit.
    pub(crate) fn hit(&self, ip: IpAddr) -> Option<Duration> {
        let now = Instant::now();
        let mut clients = self.clients.lock().unwrap_or_else(PoisonError::into_inner);
        if clients.len() >= MAX_TRACKED && !clients.contains_key(&client_key(ip)) {
            clients.retain(|_, seen| {
                seen.back()
                    .is_some_and(|last| now.saturating_duration_since(*last) < WINDOW)
            });
            if clients.len() >= MAX_TRACKED {
                let oldest = clients
                    .iter()
                    .min_by_key(|(_, seen)| seen.back().copied())
                    .map(|(ip, _)| *ip);
                if let Some(oldest) = oldest {
                    clients.remove(&oldest);
                }
            }
        }
        let seen = clients.entry(client_key(ip)).or_default();
        while seen
            .front()
            .is_some_and(|first| now.saturating_duration_since(*first) >= WINDOW)
        {
            seen.pop_front();
        }
        if seen.len() >= PER_WINDOW {
            let first = *seen.front()?;
            return Some(WINDOW.saturating_sub(now.saturating_duration_since(first)));
        }
        seen.push_back(now);
        None
    }
}
