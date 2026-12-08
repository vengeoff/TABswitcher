# TABswitcher

A Punto Switcher alternative for macOS: automatically fixes text typed in the wrong keyboard layout (EN/RU). Rust core with a SwiftUI app on top.

## Install

Requires macOS 14 (Sonoma) or later on Apple Silicon.

- **DMG:** download `TABswitcher-<version>.dmg` from the [Releases](../../releases) page, open it and drag TABswitcher to Applications.
- **Homebrew:** `brew install --cask <owner>/tap/tabswitcher`, where `<owner>` is the GitHub account that publishes the tap (see [docs/RELEASING.md](docs/RELEASING.md)).

If the release notes say **unsigned build**, macOS blocks the first launch with a double click. Right-click TABswitcher.app in Applications, choose Open, then Open again. This is needed once.

On first launch TABswitcher asks for Input Monitoring and Accessibility (System Settings > Privacy & Security).

## Privacy

Keystrokes are never logged or sent anywhere; learned words stay in `~/Library/Application Support/TABswitcher/` on your Mac. The only network access is the update check by [Sparkle](https://sparkle-project.org): it downloads `appcast.xml` from this project's GitHub Pages site and, when you accept an update, the DMG from GitHub Releases. Sparkle asks on the second launch whether to check automatically; you can also check from the menu bar (Проверить обновления…). Builds made from source have no updater and make no network requests at all.

## Build

```sh
cargo build --workspace
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

## App

The Xcode project is generated from `app/project.yml` with [XcodeGen](https://github.com/yonaskolb/XcodeGen) and is not committed. Its pre-build phase runs `scripts/build.sh` (Rust library + Swift bindings).

```sh
brew install xcodegen
cd app && xcodegen generate
xcodebuild -project TABswitcher.xcodeproj -scheme TABswitcher -configuration Debug -destination 'platform=macOS,arch=arm64' build
```

Local builds are signed ad hoc, so macOS may ask for Accessibility and Input Monitoring again after a rebuild.

## Manual smoke test of the input layer

```sh
cargo run -p tabswitcher-mac --example tap            # uses ~/Library/Application Support/TABswitcher
cargo run -p tabswitcher-mac --example tap -- /tmp/ts # or a scratch data dir
```

Runs the event tap in the foreground and prints events (`Switched`, `Layout`, `Paused`). Needs an EN (ABC/US) and a Russian keyboard layout enabled, and Accessibility plus Input Monitoring granted to the program that runs it (your terminal): System Settings > Privacy & Security. Without them it prints `start failed: cannot create the event tap ...`. Type `ghbdtn ` to see it fixed to `привет `; double Shift converts the last word; Ctrl+Opt+P pauses. Ctrl-C quits without the final save (data is saved every 30 s).

Live-system tests (skipped by default; one thread, since macOS aborts on concurrent input-source calls): `cargo test -p tabswitcher-mac -- --ignored --test-threads=1`.
