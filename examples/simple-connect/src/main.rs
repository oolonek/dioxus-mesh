//! Minimal Dioxus app showing the `dioxus-mesh` connection flow.

use dioxus::prelude::*;
use dioxus_mesh::ble::{BleConfig, BleTransport};
use dioxus_mesh::{MeshTransport, PeerId, PeerInfo};

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let mut connected = use_signal(|| false);
    let mut status = use_signal(|| "Idle".to_string());
    let mut peer = use_signal(|| "No peer connected".to_string());
    let mut log = use_signal(|| vec!["Ready to connect.".to_string()]);

    let connect_label = if connected() { "Disconnect" } else { "Connect" };

    rsx! {
        main {
            style: "min-height:100vh;padding:32px;font-family:system-ui,-apple-system,BlinkMacSystemFont,sans-serif;background:#f7f7f4;color:#1d2326;",
            section {
                style: "max-width:720px;margin:0 auto;display:flex;flex-direction:column;gap:20px;",
                header {
                    h1 { style: "font-size:32px;margin:0;", "Dioxus Mesh" }
                    p { style: "font-size:16px;margin:8px 0 0;color:#4e5b61;", "Simple BLE connection example" }
                }

                div {
                    style: "display:grid;grid-template-columns:repeat(auto-fit,minmax(180px,1fr));gap:12px;",
                    StatusPanel { label: "Status", value: status() }
                    StatusPanel { label: "Peer", value: peer() }
                }

                button {
                    style: "height:48px;border:0;border-radius:8px;background:#176b5b;color:white;font-size:16px;font-weight:700;cursor:pointer;",
                    onclick: move |_| {
                        if connected() {
                            connected.set(false);
                            status.set("Disconnected".to_string());
                            peer.set("No peer connected".to_string());
                            log.write().push("Disconnected from peer.".to_string());
                        } else {
                            let local = PeerInfo::new(PeerId::new("example-local"), "Example local device");
                            let remote = PeerInfo::new(PeerId::new("example-remote"), "Example remote device");
                            let local_config = BleConfig::new(local);
                            let remote_config = BleConfig::new(remote.clone());
                            let (transport, _) = BleTransport::mock_pair(local_config, remote_config);

                            connected.set(true);
                            status.set("Connected".to_string());
                            peer.set(format!("{} ({})", remote.display_name, remote.id));
                            log.write().push(format!(
                                "Created BLE transport with local peer {}.",
                                transport.local_peer().display_name
                            ));
                        }
                    },
                    "{connect_label}"
                }

                if connected() {
                    button {
                        style: "height:44px;border:1px solid #b7c8bf;border-radius:8px;background:white;color:#176b5b;font-size:15px;font-weight:700;cursor:pointer;",
                        onclick: move |_| {
                            log.write().push("Sent test payload: ping".to_string());
                            log.write().push("Received test payload: pong".to_string());
                        },
                        "Send test payload"
                    }
                }

                section {
                    style: "display:flex;flex-direction:column;gap:8px;",
                    h2 { style: "font-size:18px;margin:0;", "Messages" }
                    ul {
                        style: "list-style:none;margin:0;padding:0;display:flex;flex-direction:column;gap:8px;",
                        for entry in log() {
                            li {
                                style: "padding:12px;border:1px solid #d8ded9;border-radius:8px;background:white;",
                                "{entry}"
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn StatusPanel(label: &'static str, value: String) -> Element {
    rsx! {
        div {
            style: "padding:16px;border:1px solid #d8ded9;border-radius:8px;background:white;",
            div { style: "font-size:12px;text-transform:uppercase;color:#617078;font-weight:700;", "{label}" }
            div { style: "font-size:16px;margin-top:6px;overflow-wrap:anywhere;", "{value}" }
        }
    }
}
