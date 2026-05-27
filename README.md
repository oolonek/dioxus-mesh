# dioxus-mesh

`dioxus-mesh` is a Rust workspace for peer-to-peer byte-stream communication
between devices running Dioxus apps.

The workspace is split into a small stable core API, protocol implementation
crates, and a facade crate that exposes protocol implementations behind feature
gates.

## Workspace

- `crates/dioxus-mesh-core` defines shared types, errors, framing, and transport
  traits.
- `crates/dioxus-mesh` is the public facade crate. Enable protocol crates here
  with Cargo features.
- `crates/dioxus-mesh-ble` is the first protocol crate. It owns the BLE-facing
  configuration and transport implementation boundary.
- `examples/simple-connect` is a Dioxus app with a single connect button and a
  small send-test flow.

Planned protocol crates follow the same shape:

- `dioxus-mesh-android-nearby`
- `dioxus-mesh-multipeer`
- `dioxus-mesh-bonjour`

## Cargo Features

Use the facade crate from applications:

```toml
dioxus-mesh = { version = "0.1", features = ["ble"] }
```

Current features:

- `ble`: re-exports the BLE protocol crate as `dioxus_mesh::ble`.
- `mock`: enables deterministic in-memory transports for tests and local
  examples.

The BLE crate currently includes a mock-backed transport so the API, tests, and
example can run before native Android/iOS BLE glue lands.

## Example App

Run the simple Dioxus example on desktop:

```sh
dx serve --package dioxus-mesh-simple-connect
```

Build for mobile with Dioxus:

```sh
dx build --package dioxus-mesh-simple-connect --features mobile,ble
```

For real BLE testing, use two physical devices. Android builds will need
Bluetooth runtime permissions, and iOS builds will need Bluetooth usage
description keys in the app metadata.

## Test

Run the workspace tests:

```sh
cargo test --workspace
```

Run benchmarks:

```sh
cargo bench --workspace
```

Run fuzzing:

```sh
cargo fuzz run frame_decode
```

Run coverage with tarpaulin's LLVM engine:

```sh
cargo tarpaulin --workspace --engine llvm --out Html
```

## Development Notes

The core crate should stay protocol-agnostic. Protocol crates implement the core
traits and may use target-specific modules for platform APIs. The facade crate is
where application developers opt into protocols through feature gates.
