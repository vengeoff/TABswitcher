# TABswitcher

A Punto Switcher alternative for macOS: automatically fixes text typed in the wrong keyboard layout (EN/RU). Rust core with a SwiftUI app on top.

## Build

```sh
cargo build --workspace
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```
