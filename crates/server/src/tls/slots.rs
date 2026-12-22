//! [`Slots`]: the connections the web listeners hold together, capped in all and per client. An
//! idle connection costs its sender nothing, and nothing ends it, so without a cap one device on
//! the LAN could use up the process's file descriptors (often 1,024), which the controller needs to
//! reach its nodes too. A connection over a cap is closed at once.

use std::{
    collections::HashMap,
    io::{self, IoSlice},
    net::IpAddr,
    pin::Pin,
    sync::{Arc, Mutex, MutexGuard, PoisonError},
    task::{Context, Poll},
};

use ipnet::IpNet;
use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};
use uniwrt_core::client_key;

/// Connections open at once, on both listeners.
pub(crate) const MAX_OPEN: usize = 512;
/// Those of one client ([`client_key`]). A browser holds one or two over HTTP/2, and about seven
/// over HTTP/1.1.
pub(crate) const MAX_PER_CLIENT: usize = 64;

/// Clones share the counts.
#[derive(Clone)]
pub(crate) struct Slots(Arc<Inner>);

struct Inner {
    /// Reverse proxies carry every client's connections: only [`MAX_OPEN`] holds them.
    trusted: Vec<IpNet>,
    open: Mutex<Open>,
}

#[derive(Default)]
struct Open {
    all: usize,
    clients: HashMap<IpAddr, usize>,
}

impl Slots {
    /// None taken; loopback and the `trusted` proxies have no cap of their own.
    pub(crate) fn new(trusted: Vec<IpNet>) -> Self {
        Self(Arc::new(Inner {
            trusted,
            open: Mutex::default(),
        }))
    }

    /// A slot for a connection from `ip`, given back when it drops; `None` at a cap.
    pub(crate) fn take(&self, ip: IpAddr) -> Option<Slot> {
        let ip = ip.to_canonical();
        let own_cap = !ip.is_loopback() && !self.0.trusted.iter().any(|net| net.contains(&ip));
        let client = client_key(ip);
        let mut open = self.0.open();
        let held = open.clients.get(&client).copied().unwrap_or(0);
        if open.all >= MAX_OPEN || (own_cap && held >= MAX_PER_CLIENT) {
            return None;
        }
        open.all += 1;
        open.clients.insert(client, held + 1);
        Some(Slot {
            slots: Arc::clone(&self.0),
            client,
        })
    }
}

impl Inner {
    fn open(&self) -> MutexGuard<'_, Open> {
        self.open.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// One open connection.
pub(crate) struct Slot {
    slots: Arc<Inner>,
    client: IpAddr,
}

impl Drop for Slot {
    fn drop(&mut self) {
        let mut open = self.slots.open();
        open.all -= 1;
        if let Some(held) = open.clients.get_mut(&self.client) {
            *held -= 1;
            if *held == 0 {
                open.clients.remove(&self.client);
            }
        }
    }
}

/// A connection with the slot it holds until it closes, an upgraded WebSocket's too.
pub(crate) struct Held<T> {
    io: T,
    _slot: Slot,
}

impl<T> Held<T> {
    pub(crate) fn new(io: T, slot: Slot) -> Self {
        Self { io, _slot: slot }
    }
}

impl<T: AsyncRead + Unpin> AsyncRead for Held<T> {
    fn poll_read(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        Pin::new(&mut self.io).poll_read(cx, buf)
    }
}

impl<T: AsyncWrite + Unpin> AsyncWrite for Held<T> {
    fn poll_write(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &[u8],
    ) -> Poll<io::Result<usize>> {
        Pin::new(&mut self.io).poll_write(cx, buf)
    }

    fn poll_write_vectored(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        bufs: &[IoSlice<'_>],
    ) -> Poll<io::Result<usize>> {
        Pin::new(&mut self.io).poll_write_vectored(cx, bufs)
    }

    fn is_write_vectored(&self) -> bool {
        self.io.is_write_vectored()
    }

    fn poll_flush(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.io).poll_flush(cx)
    }

    fn poll_shutdown(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.io).poll_shutdown(cx)
    }
}

#[cfg(test)]
mod tests {
    use super::{MAX_OPEN, MAX_PER_CLIENT, Slot, Slots};

    fn take(slots: &Slots, ip: &str, count: usize) -> Vec<Slot> {
        (0..count)
            .map_while(|_| slots.take(ip.parse().unwrap()))
            .collect()
    }

    #[test]
    fn a_client_holds_its_share_until_its_connections_close() {
        let slots = Slots::new(Vec::new());
        let mut held = take(&slots, "192.168.1.20", MAX_PER_CLIENT + 1);
        assert_eq!(held.len(), MAX_PER_CLIENT);
        // The same client over a dual-stack socket; another one has its own share.
        assert!(slots.take("::ffff:192.168.1.20".parse().unwrap()).is_none());
        assert!(slots.take("192.168.1.21".parse().unwrap()).is_some());
        held.pop();
        assert!(slots.take("192.168.1.20".parse().unwrap()).is_some());
        // A host's IPv6 addresses share one.
        assert_eq!(
            take(&slots, "fd00::1", MAX_PER_CLIENT).len(),
            MAX_PER_CLIENT
        );
        let _held = take(&slots, "fd00::2", MAX_PER_CLIENT);
        assert!(slots.take("fd00::3".parse().unwrap()).is_none());
        drop(held);
        assert!(
            !slots
                .0
                .open()
                .clients
                .contains_key(&"192.168.1.20".parse().unwrap())
        );
    }

    #[test]
    fn proxies_and_loopback_share_only_the_whole() {
        let slots = Slots::new(vec!["10.0.0.5/32".parse().unwrap()]);
        let proxied = take(&slots, "10.0.0.5", MAX_PER_CLIENT * 2);
        assert_eq!(proxied.len(), MAX_PER_CLIENT * 2);
        let local = take(&slots, "127.0.0.1", MAX_OPEN);
        assert_eq!(proxied.len() + local.len(), MAX_OPEN);
        assert!(slots.take("192.168.1.20".parse().unwrap()).is_none());
        drop(proxied);
        assert!(slots.take("192.168.1.20".parse().unwrap()).is_some());
    }
}
