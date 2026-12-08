# Tab Switcher

A Punto Switcher alternative for macOS: automatically fixes text typed in the wrong keyboard layout (EN/RU). Rust core with a SwiftUI app on top.

## Install

Requires macOS 14 (Sonoma) or later on Apple Silicon.

- **DMG:** download `TabSwitcher-<version>.dmg` from the [Releases](../../releases) page, open it and drag Tab Switcher to Applications.
- **Homebrew:** `brew install --cask <owner>/tap/tab-switcher`, where `<owner>` is the GitHub account that publishes the tap (see [docs/RELEASING.md](docs/RELEASING.md)).

If the release notes say **unsigned build**, macOS blocks the first launch with a double click. Right-click Tab Switcher.app in Applications, choose Open, then Open again. This is needed once.

On first launch Tab Switcher asks for Input Monitoring and Accessibility (System Settings > Privacy & Security).

## Privacy

Keystrokes are never logged or sent anywhere. In memory the app keeps the current and previous word and, while learning is on, counters for up to 10 000 words not found in the dictionary. A letters-only word of 2–24 characters that is not in the dictionary and that you type 4 or more times is saved to `learned.csv`, as are words you convert with the hotkey or whose correction you undo. These are usually names, nicknames and jargon, but a letters-only password typed into a field that is not a secure password field can end up there too. Learning can be turned off, and the list viewed, deleted or exported, in Settings → Обучение. Text typed in excluded apps and in secure password fields is not processed or remembered. All files stay in `~/Library/Application Support/TABswitcher/` on your Mac. The only network access is the update check by [Sparkle](https://sparkle-project.org): it downloads `appcast.xml` from this project's GitHub Pages site and, when you accept an update, the DMG from GitHub Releases. Sparkle asks on the second launch whether to check automatically; you can also check from the menu bar (Проверить обновления…). Builds made from source have no updater and make no network requests at all.

## License

Code: MIT (see [LICENSE](LICENSE)). The dictionary data in `assets/models/` is derived from [FrequencyWords](https://github.com/hermitdave/FrequencyWords) and licensed under CC BY-SA 4.0; see [assets/models/ATTRIBUTION.md](assets/models/ATTRIBUTION.md).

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

Runs the event tap in the foreground and prints events (`Switched`, `Layout`, `Paused`). It prints every switched word to stdout: a developer tool only, not part of the app. Needs an EN (ABC/US) and a Russian keyboard layout enabled, and Accessibility plus Input Monitoring granted to the program that runs it (your terminal): System Settings > Privacy & Security. Without them it prints `start failed: cannot create the event tap ...`. Type `ghbdtn ` to see it fixed to `привет `; double Shift converts the last word; Ctrl+Opt+P pauses. Ctrl-C quits without the final save (data is saved every 30 s).

Live-system tests (skipped by default; one thread, since macOS aborts on concurrent input-source calls): `cargo test -p tabswitcher-mac -- --ignored --test-threads=1`.
