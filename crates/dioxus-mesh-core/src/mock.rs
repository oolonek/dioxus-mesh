//! Deterministic in-memory transport for tests and examples.

use crate::{
    BoxFuture, ByteStream, MeshError, MeshEvent, MeshResult, MeshTransport, PeerId, PeerInfo,
};
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

#[derive(Default)]
struct SharedLink {
    a_events: VecDeque<MeshEvent>,
    b_events: VecDeque<MeshEvent>,
    a_inbox: VecDeque<Vec<u8>>,
    b_inbox: VecDeque<Vec<u8>>,
}

#[derive(Clone, Copy)]
enum Side {
    A,
    B,
}

/// In-memory transport paired with another `MockTransport`.
pub struct MockTransport {
    local: PeerInfo,
    remote: PeerInfo,
    side: Side,
    started: bool,
    shared: Arc<Mutex<SharedLink>>,
}

/// In-memory byte stream opened by a `MockTransport`.
pub struct MockStream {
    peer: PeerId,
    side: Side,
    shared: Arc<Mutex<SharedLink>>,
}

impl MockTransport {
    /// Creates two transports connected to each other.
    #[must_use]
    pub fn pair(a: PeerInfo, b: PeerInfo) -> (Self, Self) {
        let shared = Arc::new(Mutex::new(SharedLink::default()));
        (
            Self {
                local: a.clone(),
                remote: b.clone(),
                side: Side::A,
                started: false,
                shared: Arc::clone(&shared),
            },
            Self {
                local: b,
                remote: a,
                side: Side::B,
                started: false,
                shared,
            },
        )
    }

    const fn events_mut<'a>(&self, shared: &'a mut SharedLink) -> &'a mut VecDeque<MeshEvent> {
        match self.side {
            Side::A => &mut shared.a_events,
            Side::B => &mut shared.b_events,
        }
    }
}

impl MeshTransport for MockTransport {
    type Stream = MockStream;

    fn local_peer(&self) -> PeerInfo {
        self.local.clone()
    }

    fn start(&mut self) -> BoxFuture<'_, MeshResult<()>> {
        Box::pin(async move {
            if !self.started {
                self.started = true;
                let mut shared = self.shared.lock().map_err(|_| MeshError::TransportClosed)?;
                self.events_mut(&mut shared).push_back(MeshEvent::Started);
                self.events_mut(&mut shared)
                    .push_back(MeshEvent::PeerDiscovered(self.remote.clone()));
                self.events_mut(&mut shared)
                    .push_back(MeshEvent::Connected(self.remote.clone()));
            }
            Ok(())
        })
    }

    fn stop(&mut self) -> BoxFuture<'_, MeshResult<()>> {
        Box::pin(async move {
            self.started = false;
            let mut shared = self.shared.lock().map_err(|_| MeshError::TransportClosed)?;
            self.events_mut(&mut shared)
                .push_back(MeshEvent::Disconnected(self.remote.id.clone()));
            self.events_mut(&mut shared).push_back(MeshEvent::Stopped);
            Ok(())
        })
    }

    fn poll_event(&mut self) -> BoxFuture<'_, MeshResult<Option<MeshEvent>>> {
        Box::pin(async move {
            let mut shared = self.shared.lock().map_err(|_| MeshError::TransportClosed)?;
            Ok(self.events_mut(&mut shared).pop_front())
        })
    }

    fn open_stream<'a>(&'a mut self, peer: &'a PeerId) -> BoxFuture<'a, MeshResult<Self::Stream>> {
        Box::pin(async move {
            if !self.started || peer != &self.remote.id {
                return Err(MeshError::NotConnected);
            }

            Ok(MockStream {
                peer: peer.clone(),
                side: self.side,
                shared: Arc::clone(&self.shared),
            })
        })
    }
}

impl ByteStream for MockStream {
    fn peer_id(&self) -> PeerId {
        self.peer.clone()
    }

    fn send<'a>(&'a mut self, bytes: &'a [u8]) -> BoxFuture<'a, MeshResult<()>> {
        Box::pin(async move {
            let mut shared = self.shared.lock().map_err(|_| MeshError::TransportClosed)?;
            match self.side {
                Side::A => shared.b_inbox.push_back(bytes.to_vec()),
                Side::B => shared.a_inbox.push_back(bytes.to_vec()),
            }
            drop(shared);
            Ok(())
        })
    }

    fn recv(&mut self) -> BoxFuture<'_, MeshResult<Option<Vec<u8>>>> {
        Box::pin(async move {
            let mut shared = self.shared.lock().map_err(|_| MeshError::TransportClosed)?;
            let bytes = match self.side {
                Side::A => shared.a_inbox.pop_front(),
                Side::B => shared.b_inbox.pop_front(),
            };
            drop(shared);
            Ok(bytes)
        })
    }
}
