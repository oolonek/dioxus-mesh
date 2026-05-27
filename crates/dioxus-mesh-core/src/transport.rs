//! Transport traits used by protocol crates.

use crate::{MeshResult, PeerId, PeerInfo};
use std::future::Future;
use std::pin::Pin;

/// Boxed future used by transport traits without requiring an async-trait macro.
pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

/// Events emitted by a mesh transport.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MeshEvent {
    /// The local transport started scanning, advertising, or both.
    Started,
    /// A peer was discovered and may be connectable.
    PeerDiscovered(PeerInfo),
    /// A byte stream can be opened to the peer.
    Connected(PeerInfo),
    /// Bytes were received from the peer.
    BytesReceived {
        /// Peer that sent the payload.
        peer: PeerId,
        /// Raw payload bytes received from the peer.
        bytes: Vec<u8>,
    },
    /// The peer disconnected.
    Disconnected(PeerId),
    /// The local transport stopped.
    Stopped,
}

/// Bidirectional byte stream connected to one peer.
pub trait ByteStream: Send {
    /// Returns the peer associated with this stream.
    fn peer_id(&self) -> PeerId;

    /// Sends bytes to the peer.
    fn send<'a>(&'a mut self, bytes: &'a [u8]) -> BoxFuture<'a, MeshResult<()>>;

    /// Receives the next payload from the peer.
    ///
    /// Returns `Ok(None)` when no payload is currently available.
    ///
    /// # Errors
    ///
    /// Returns a transport-specific error when the stream cannot receive data.
    fn recv(&mut self) -> BoxFuture<'_, MeshResult<Option<Vec<u8>>>>;
}

/// Protocol implementation that discovers peers and opens byte streams.
pub trait MeshTransport: Send {
    /// Stream type produced by this transport.
    type Stream: ByteStream;

    /// Returns metadata for the local peer.
    fn local_peer(&self) -> PeerInfo;

    /// Starts discovery, advertising, or the protocol-specific equivalent.
    ///
    /// # Errors
    ///
    /// Returns a transport-specific error when startup fails.
    fn start(&mut self) -> BoxFuture<'_, MeshResult<()>>;

    /// Stops the transport and releases protocol resources.
    ///
    /// # Errors
    ///
    /// Returns a transport-specific error when shutdown fails.
    fn stop(&mut self) -> BoxFuture<'_, MeshResult<()>>;

    /// Polls for the next transport event.
    ///
    /// Returns `Ok(None)` when no event is currently available.
    ///
    /// # Errors
    ///
    /// Returns a transport-specific error when the event source fails.
    fn poll_event(&mut self) -> BoxFuture<'_, MeshResult<Option<MeshEvent>>>;

    /// Opens a byte stream to a connected peer.
    ///
    /// # Errors
    ///
    /// Returns a transport-specific error when the peer is unknown, disconnected,
    /// or the stream cannot be opened.
    fn open_stream<'a>(&'a mut self, peer: &'a PeerId) -> BoxFuture<'a, MeshResult<Self::Stream>>;
}
