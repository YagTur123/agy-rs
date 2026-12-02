# agy-rs

Ultra-lightweight pure-Rust TUI and ConnectRPC client for Google Antigravity (`language_server`).

Instead of running a ~500 MB Electron/Chromium shell, `agy-rs` connects directly to the local `language_server` (`127.0.0.1:45157`) over loopback HTTPS + ConnectRPC using ~15 MB RAM.

## Features

- **Pure Rust (`ratatui` + `tokio` + `rustls`)**: Zero Electron, zero WebView, single native binary.
- **Orchestrator & Model Picker (`Ctrl+M`)**: Browse all live models, Orchestrators (`Neon`, `Carbon`, `Argon`), and real-time quota percentages.
- **CLI & TUI Modes**:
  - `agy-rs` — Full-screen terminal UI (conversations sidebar, scrollable chat, prompt input).
  - `agy-rs status` — Check connected core version, port, and model count.
  - `agy-rs models` — Print live models, IDs, and quotas.

## Build & Install

```bash
cargo build --release
./target/release/agy-rs status
./target/release/agy-rs
```

## License

Apache-2.0
