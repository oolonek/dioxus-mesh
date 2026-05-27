//! Integration tests for the BLE transport facade.

use dioxus_mesh_ble::{BleConfig, BleTransport, DEFAULT_SERVICE_UUID};
use dioxus_mesh_core::{MeshEvent, MeshTransport, PeerId, PeerInfo};
use std::future::Future;
use std::pin::pin;
use std::sync::Arc;
use std::task::{Context, Poll, Wake, Waker};

struct NoopWake;

impl Wake for NoopWake {
    fn wake(self: Arc<Self>) {}
}

fn block_on<F: Future>(future: F) -> F::Output {
    let waker = Waker::from(Arc::new(NoopWake));
    let mut context = Context::from_waker(&waker);
    let mut future = pin!(future);

    loop {
        if let Poll::Ready(output) = future.as_mut().poll(&mut context) {
            return output;
        }
    }
}

#[test]
fn config_uses_stable_service_uuid() {
    let config = BleConfig::new(PeerInfo::new(PeerId::new("local"), "Local"));

    assert_eq!(config.service_uuid, DEFAULT_SERVICE_UUID);
}

#[test]
fn mock_ble_transport_implements_mesh_transport() {
    let a = BleConfig::new(PeerInfo::new(PeerId::new("a"), "Device A"));
    let b_peer = PeerInfo::new(PeerId::new("b"), "Device B");
    let b = BleConfig::new(b_peer.clone());
    let (mut transport, _) = BleTransport::mock_pair(a, b);

    block_on(transport.start()).unwrap();

    assert_eq!(
        block_on(transport.poll_event()).unwrap(),
        Some(MeshEvent::Started)
    );
    assert_eq!(
        block_on(transport.poll_event()).unwrap(),
        Some(MeshEvent::PeerDiscovered(b_peer))
    );
}
