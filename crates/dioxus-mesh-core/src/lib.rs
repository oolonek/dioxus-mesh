//! Core traits and shared types for device-to-device byte streams.

pub mod error;
pub mod frame;
#[cfg(feature = "mock")]
pub mod mock;
pub mod peer;
pub mod transport;

pub use error::{MeshError, MeshResult};
pub use peer::{PeerId, PeerInfo};
pub use transport::{BoxFuture, ByteStream, MeshEvent, MeshTransport};
