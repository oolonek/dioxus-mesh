//! Error types shared by all mesh transports.

use std::fmt::{Display, Formatter};

/// Result type returned by mesh APIs.
pub type MeshResult<T> = Result<T, MeshError>;

/// Errors that can be reported by transport implementations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MeshError {
    /// No suitable platform adapter is available.
    AdapterUnavailable,
    /// The operating system denied a required transport permission.
    PermissionDenied,
    /// The requested peer is not connected.
    NotConnected,
    /// A byte frame failed validation or decoding.
    InvalidFrame,
    /// The transport closed before the requested operation completed.
    TransportClosed,
    /// A transport-specific error that does not fit another variant.
    Other(String),
}

impl Display for MeshError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::AdapterUnavailable => f.write_str("mesh adapter is unavailable"),
            Self::PermissionDenied => f.write_str("mesh permission was denied"),
            Self::NotConnected => f.write_str("peer is not connected"),
            Self::InvalidFrame => f.write_str("invalid mesh frame"),
            Self::TransportClosed => f.write_str("mesh transport is closed"),
            Self::Other(message) => f.write_str(message),
        }
    }
}

impl std::error::Error for MeshError {}
