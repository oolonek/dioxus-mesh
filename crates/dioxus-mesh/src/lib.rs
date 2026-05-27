//! Public facade for Dioxus mesh transports.

#![doc = "Enable protocol implementations with Cargo features such as `ble`."]

pub use dioxus_mesh_core::*;

#[cfg(feature = "ble")]
/// BLE transport re-exports.
pub mod ble {
    pub use dioxus_mesh_ble::*;
}
