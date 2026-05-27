//! Integration tests for the mock transport.

use dioxus_mesh_core::mock::MockTransport;
use dioxus_mesh_core::{ByteStream, MeshEvent, MeshTransport, PeerId, PeerInfo};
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
fn paired_transports_discover_and_exchange_bytes() {
    let alice = PeerInfo::new(PeerId::new("alice"), "Alice");
    let bob = PeerInfo::new(PeerId::new("bob"), "Bob");
    let (mut a, mut b) = MockTransport::pair(alice, bob.clone());

    block_on(a.start()).unwrap();
    block_on(b.start()).unwrap();

    assert_eq!(block_on(a.poll_event()).unwrap(), Some(MeshEvent::Started));
    assert_eq!(
        block_on(a.poll_event()).unwrap(),
        Some(MeshEvent::PeerDiscovered(bob.clone()))
    );
    assert_eq!(
        block_on(a.poll_event()).unwrap(),
        Some(MeshEvent::Connected(bob.clone()))
    );

    let mut a_stream = block_on(a.open_stream(&bob.id)).unwrap();
    let mut b_stream = block_on(b.open_stream(&PeerId::new("alice"))).unwrap();

    block_on(a_stream.send(b"ping")).unwrap();

    assert_eq!(block_on(b_stream.recv()).unwrap(), Some(b"ping".to_vec()));
}
