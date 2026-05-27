//! BLE transport crate for `dioxus-mesh`.
//!
//! The crate exposes the BLE transport boundary today and keeps native
//! Android/iOS bindings isolated behind this package as they are added.

use dioxus_mesh_core::mock::MockTransport;
use dioxus_mesh_core::{BoxFuture, MeshEvent, MeshResult, MeshTransport, PeerId, PeerInfo};

/// Default BLE service UUID used by Dioxus mesh peers.
pub const DEFAULT_SERVICE_UUID: &str = "5b5ca6d6-8c1f-44b9-b34d-2d10a7c6a101";

/// Configuration required to start a BLE mesh transport.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BleConfig {
    /// BLE service UUID used for discovery and advertising.
    pub service_uuid: String,
    /// Metadata advertised for the local peer.
    pub local_peer: PeerInfo,
}

impl BleConfig {
    /// Creates a BLE configuration using the default Dioxus mesh service UUID.
    #[must_use]
    pub fn new(local_peer: PeerInfo) -> Self {
        Self {
            service_uuid: DEFAULT_SERVICE_UUID.to_string(),
            local_peer,
        }
    }
}

/// BLE transport implementation.
///
/// The current implementation delegates to a deterministic mock transport while
/// native Android and iOS BLE backends are added behind this crate boundary.
pub struct BleTransport {
    config: BleConfig,
    inner: MockTransport,
}

impl BleTransport {
    /// Creates two mock-backed BLE transports connected to each other.
    #[must_use]
    pub fn mock_pair(a: BleConfig, b: BleConfig) -> (Self, Self) {
        let (a_inner, b_inner) = MockTransport::pair(a.local_peer.clone(), b.local_peer.clone());
        (
            Self {
                config: a,
                inner: a_inner,
            },
            Self {
                config: b,
                inner: b_inner,
            },
        )
    }

    /// Returns the configuration used to construct this transport.
    #[must_use]
    pub const fn config(&self) -> &BleConfig {
        &self.config
    }
}

impl MeshTransport for BleTransport {
    type Stream = <MockTransport as MeshTransport>::Stream;

    fn local_peer(&self) -> PeerInfo {
        self.inner.local_peer()
    }

    fn start(&mut self) -> BoxFuture<'_, MeshResult<()>> {
        self.inner.start()
    }

    fn stop(&mut self) -> BoxFuture<'_, MeshResult<()>> {
        self.inner.stop()
    }

    fn poll_event(&mut self) -> BoxFuture<'_, MeshResult<Option<MeshEvent>>> {
        self.inner.poll_event()
    }

    fn open_stream<'a>(&'a mut self, peer: &'a PeerId) -> BoxFuture<'a, MeshResult<Self::Stream>> {
        self.inner.open_stream(peer)
    }
}
