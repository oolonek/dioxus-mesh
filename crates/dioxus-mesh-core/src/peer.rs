//! Peer identity types.

use std::fmt::{Display, Formatter};

/// Stable identifier for a nearby mesh peer.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PeerId(String);

impl PeerId {
    /// Creates a peer identifier from an application-provided value.
    #[must_use]
    pub fn new(value: impl Into<String>) -> Self {
        Self(value.into())
    }

    /// Returns the identifier as a string slice.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl Display for PeerId {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// User-visible metadata for a peer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PeerInfo {
    /// Stable peer identifier used by transport APIs.
    pub id: PeerId,
    /// Human-readable device or app name.
    pub display_name: String,
}

impl PeerInfo {
    /// Creates peer metadata from an identifier and display name.
    #[must_use]
    pub fn new(id: PeerId, display_name: impl Into<String>) -> Self {
        Self {
            id,
            display_name: display_name.into(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn peer_id_displays_inner_value() {
        let id = PeerId::new("phone-a");

        assert_eq!(id.to_string(), "phone-a");
        assert_eq!(id.as_str(), "phone-a");
    }
}
