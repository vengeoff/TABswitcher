# TABswitcher

A Punto Switcher alternative for macOS: automatically fixes text typed in the wrong keyboard layout (EN/RU). Rust core with a SwiftUI app on top.

## Build

```sh
cargo build --workspace
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

## Manual smoke test of the input layer

```sh
cargo run -p tabswitcher-mac --example tap            # uses ~/Library/Application Support/TABswitcher
cargo run -p tabswitcher-mac --example tap -- /tmp/ts # or a scratch data dir
```

Runs the event tap in the foreground and prints events (`Switched`, `Layout`, `Paused`). Needs an EN (ABC/US) and a Russian keyboard layout enabled, and Accessibility plus Input Monitoring granted to the program that runs it (your terminal): System Settings > Privacy & Security. Without them it prints `start failed: cannot create the event tap ...`. Type `ghbdtn ` to see it fixed to `привет `; double Shift converts the last word; Ctrl+Opt+P pauses. Ctrl-C quits without the final save (data is saved every 30 s).

Live-system tests (skipped by default; one thread, since macOS aborts on concurrent input-source calls): `cargo test -p tabswitcher-mac -- --ignored --test-threads=1`.
