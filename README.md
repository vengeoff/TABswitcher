<div align="center">

<img src="site/assets/icon.svg" width="96" height="96" alt="Tab Switcher icon">

# Tab Switcher

Fixes text typed in the wrong keyboard layout on your Mac: `ghbdtn` becomes `привет`, `руддщ` becomes `hello`.<br>
A free, open-source Punto Switcher alternative for Russian and English. Rust core, native SwiftUI menu-bar app.

[![License: MIT](https://img.shields.io/github/license/vengeoff/tab-switcher)](LICENSE)
[![macOS 14+](https://img.shields.io/badge/macOS-14%2B-111?logo=apple)](#install)
[![Apple Silicon](https://img.shields.io/badge/Apple%20Silicon-arm64-111)](#install)
[![Latest release](https://img.shields.io/github/v/release/vengeoff/tab-switcher)](https://github.com/vengeoff/tab-switcher/releases/latest)
[![CI](https://github.com/vengeoff/tab-switcher/actions/workflows/ci.yml/badge.svg)](https://github.com/vengeoff/tab-switcher/actions/workflows/ci.yml)

[**Download DMG**](https://github.com/vengeoff/tab-switcher/releases/latest) · [Website](https://vengeoff.github.io/tab-switcher/) · [По-русски](#по-русски)

<img src="site/assets/hotkeys.webp" width="760" alt="Tab Switcher settings window, Hotkeys tab: fix last word with double Shift, fix selection with Option Shift Space, transliterate with Control Option T, change case with Control Option C, pause with Control Option P.">

</div>

## Why Tab Switcher

Tab Switcher keeps the behavior Punto Switcher users know (fix on space, double Shift, exceptions, autoreplace) and adds what the Mac version lacks:

| | Tab Switcher | Punto Switcher for Mac |
|---|---|---|
| Source code | Open, MIT | Closed |
| Price | Free | Free |
| Import and export of dictionaries | TXT and CSV, with a per-line error report | No |
| Learning from your corrections | Yes, on your Mac; the learned list is visible, exportable and deletable | No |
| Network | Only the update check, which you can turn off; no analytics or telemetry, verifiable in the code | Closed source, cannot be verified |

Compared with the Mac version as of December 2026. If something here is out of date, please [open an issue](https://github.com/vengeoff/tab-switcher/issues).

## Features

- Fixes the word after a space, punctuation or Enter, in both directions (RU ↔ EN), and switches the layout.
- Can fix mid-word, before you finish typing, when the layout is clearly wrong. Off with one switch.
- When in doubt it leaves the word alone: a wrong fix costs more than a missed one.
- Fixes two leading capitals: `ПРивет` → `Привет`.
- Autoreplace: your own abbreviations expand into text (`спс` → `спасибо`).
- Exceptions: words it never touches (`ssh`, `npm`, `kubectl`), apps where it stays quiet, automatic pause in password fields.
- Learns from your undos and manual fixes, locally.
- Plain-file dictionaries you can import, export and edit in any text editor.

## Install

Requires macOS 14 (Sonoma) or later on Apple Silicon (M1 or newer). Intel Macs are not supported.

1. **Download** `TabSwitcher-<version>.dmg` from [Releases](https://github.com/vengeoff/tab-switcher/releases/latest), open it and drag Tab Switcher to Applications.
   Homebrew: `brew install --cask vengeoff/tap/tab-switcher` (tap coming soon).
2. **Open it the first time.** If the release notes say **unsigned build**, macOS blocks a double click. Right-click Tab Switcher.app in Applications, choose Open, then Open again. This is needed once.
3. **Grant two permissions** in System Settings → Privacy & Security. The app's permission window has buttons that open the right panes and closes itself once both are on.
   - **Input Monitoring**, to see keystrokes and notice a word in the wrong layout. Keystrokes are not stored or sent anywhere.
   - **Accessibility**, to erase the word, type the fixed one, and read selected text for the selection hotkeys.
4. **Check your layouts.** English (ABC or US) and Russian (Russian or Russian – PC) must be enabled. Type `ghbdtn` and a space.

## Hotkeys

| Action | Default |
|---|---|
| Fix the last word, or undo the fix | <kbd>⇧</kbd> <kbd>⇧</kbd> (double Shift) |
| Fix the selected text | <kbd>⌥</kbd><kbd>⇧</kbd><kbd>Space</kbd> |
| Transliterate the selection | <kbd>⌃</kbd><kbd>⌥</kbd><kbd>T</kbd> |
| Change the case of the selection | <kbd>⌃</kbd><kbd>⌥</kbd><kbd>C</kbd> |
| Pause and resume | <kbd>⌃</kbd><kbd>⌥</kbd><kbd>P</kbd> |

All of them can be changed in Settings → Хоткеи.

## How learning works

Everything happens on your Mac and is shown in Settings → Обучение, where learning can also be turned off.

- **Two undos** of a fix for the same word: it stops fixing that word.
- **Two manual fixes** (double Shift) of a word it missed: it starts fixing that word by itself.
- **Words you keep**: a letters-only word of 2 to 24 characters that is not in the dictionary and that you type 4 times is learned as yours (names, nicknames, jargon). Counters live in memory, for at most 10 000 words.
- **Per-app prior**: it counts how many words you type in Russian and English in each app, so Terminal leans English and a chat app may lean Russian.

## Import and export

Exceptions, autoreplace and learned words are stored in `~/Library/Application Support/TABswitcher/` in the same format used for import and export: UTF-8, Windows line endings and a BOM are accepted. Import merges or replaces and reports how many lines were added, how many were duplicates, and which lines had errors.

| File | Format | Example |
|---|---|---|
| `exceptions.txt` | one word per line, `#` starts a comment | `ssh` |
| `autoreplace.csv` | CSV with header `from,to` | `спс,спасибо` |
| `learned.csv` | CSV with header `word,lang,count`, `lang` is `ru` or `en` | `kubectl,en,4` |

## Privacy

Keystrokes are never logged or sent anywhere. In memory the app keeps the current and previous word, a short list of recent fixes for the menu and, while learning is on, the counters described above. Text typed in excluded apps and in secure password fields is not processed or remembered.

A letters-only password typed into a field that is not marked as a password field can end up in `learned.csv`, like any other repeated unknown word. You can view, export or delete the list, or turn learning off.

The only network access is the update check by [Sparkle](https://sparkle-project.org) in release builds: it downloads `appcast.xml` from this project's GitHub Pages site and, when you accept an update, the DMG from GitHub Releases. Sparkle asks on the second launch whether to check automatically. Builds made from source have no updater and make no network requests at all. Full text: [privacy policy](https://vengeoff.github.io/tab-switcher/privacy.html) (in Russian).

## Performance

Measured on an M1 Pro, release builds. Method, caveats and raw numbers: [docs/perf.md](docs/perf.md).

| Metric | Result |
|---|---|
| Key handling inside the app (in-process benchmark, 2 004 keys, no OS overhead) | p50 0.2 µs, p99 about 5 µs |
| Key handling with the real event tap | not measured yet |
| Idle CPU (app and service, 60 s) | 0.0% |
| Memory, app with the core running (`phys_footprint`, Activity Monitor "Memory") | about 28 MB (estimate) |
| Detector on the bundled evaluation set, 3 106 cases | precision 100%, recall 98% |

## Architecture

The core is plain Rust with no macOS dependencies, so it is fully unit-tested. The macOS layer owns the event tap, text injection and input sources. The SwiftUI app talks to it through UniFFI.

```mermaid
flowchart LR
    key([Key press]) --> tap["Event tap<br/>CGEventTap, crates/mac"]
    tap --> engine["core::Engine<br/>word buffer, detector, learning"]
    engine -->|"Action::Replace"| inject["Injection<br/>backspaces + typed text"]
    engine -->|"switch_to"| tis["Input source<br/>TISSelectInputSource"]
    engine <--> store[("settings.toml, exceptions.txt,<br/>autoreplace.csv, learned.csv")]
    app["SwiftUI menu-bar app"] <-->|UniFFI| engine
```

Synthetic events are marked and ignored by the tap. The keycode-to-character table is built at runtime with `UCKeyTranslate` from the layouts you actually have installed, so layout variants and ISO/ANSI keyboards work.

```
crates/core/          detection, engine, learning, storage, import/export (no macOS APIs)
crates/core/tests/    eval harness and eval.tsv
crates/mac/           event tap, injection, input sources, UniFFI export
tools/build-models/   builds the dictionaries and trigram models
assets/models/        generated models (CC BY-SA 4.0)
assets/defaults/      default exception lists
app/                  SwiftUI app, generated with XcodeGen from app/project.yml
scripts/              build.sh (Rust library + Swift bindings), dmg.sh
site/                 the website, deployed to GitHub Pages
```

## Build from source

Needs Rust (via rustup, stable), Xcode 26 or newer and [XcodeGen](https://github.com/yonaskolb/XcodeGen).

```sh
cargo build --workspace
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

The Xcode project is generated from `app/project.yml` and is not committed. Its pre-build phase runs `scripts/build.sh`, which builds the Rust static library and the Swift bindings into `app/Generated/`.

```sh
brew install xcodegen
cd app && xcodegen generate
xcodebuild -project TABswitcher.xcodeproj -scheme TABswitcher -configuration Debug \
  -destination 'platform=macOS,arch=arm64' build
```

**Keep permissions between rebuilds.** Local builds are signed ad hoc by default, and macOS ties Input Monitoring and Accessibility to the signature, so every rebuild asks again. Create the git-ignored `app/Config/Local.xcconfig` with your own identity (see `app/Config/Signing.xcconfig`):

```
CODE_SIGN_IDENTITY = <SHA-1 from `security find-identity -v -p codesigning`>
DEVELOPMENT_TEAM = <your team id>
```

Internal names (bundle id, data folder, crates, Xcode scheme) keep the old `TABswitcher` spelling on purpose; see [docs/RELEASING.md](docs/RELEASING.md). Releases are built by `.github/workflows/release.yml` from a `v*` tag.

### Try the input layer without the app

```sh
cargo run -p tabswitcher-mac --example tap            # uses ~/Library/Application Support/TABswitcher
cargo run -p tabswitcher-mac --example tap -- /tmp/ts # or a scratch data dir
```

Runs the event tap in the foreground and prints events (`Switched`, `Layout`, `Paused`), including every switched word: a developer tool only. Grant Accessibility and Input Monitoring to your terminal first. Type `ghbdtn ` to see `привет `. Ctrl-C quits without the final save (data is saved every 30 s).

Live-system tests are skipped by default and must run on one thread, since macOS aborts on concurrent input-source calls: `cargo test -p tabswitcher-mac -- --ignored --test-threads=1`.

## Roadmap

Plans without dates; details in [docs/plan-wave2.md](docs/plan-wave2.md).

- **Windows**: the same Rust core with a native shell.
- **More languages**: Ukrainian and other layouts beyond Russian and English.
- **Better corrections**: fewer missed words while keeping the rule "when in doubt, leave it".

## Contributing

Issues and pull requests are welcome. Before a PR, run `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace`. Changes to the detector should keep the eval thresholds (precision ≥ 99.5%, recall ≥ 95%) and print the report:

```sh
cargo test --release -p tabswitcher-core --test eval -- --nocapture
```

Good first contributions:

- Add misfixed or missed words to `crates/core/tests/data/eval.tsv` (format: `lang`, `typed`, `switch` or `keep`, source).
- Extend the default exception lists in `assets/defaults/`.
- Run the real-tap measurement from [docs/perf.md](docs/perf.md) on your Mac and report the numbers.
- Test in Electron and Java apps and report where fast synthetic backspaces get lost.
- Translate the website to English.

## License

Code: [MIT](LICENSE). The dictionary data in `assets/models/` is derived from [FrequencyWords](https://github.com/hermitdave/FrequencyWords) by Hermit Dave (built from OpenSubtitles) and licensed under [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/); see [assets/models/ATTRIBUTION.md](assets/models/ATTRIBUTION.md).

Punto Switcher is a trademark of its owner. Tab Switcher is not affiliated with it.

## Acknowledgements

- [FrequencyWords](https://github.com/hermitdave/FrequencyWords) for the word frequency lists.
- [Sparkle](https://sparkle-project.org) for updates.
- [UniFFI](https://github.com/mozilla/uniffi-rs), [fst](https://github.com/BurntSushi/fst) and [XcodeGen](https://github.com/yonaskolb/XcodeGen).

## По-русски

Tab Switcher исправляет текст, набранный не в той раскладке (`ghbdtn` → `привет`), и переключает раскладку. Бесплатный аналог Punto Switcher для macOS 14+ на Apple Silicon с открытым кодом. Учится на ваших исправлениях прямо на Mac, хранит исключения, автозамены и выученные слова в обычных TXT и CSV, не собирает телеметрию.

[Скачать DMG](https://github.com/vengeoff/tab-switcher/releases/latest) · [Сайт с инструкцией по установке и ответами на вопросы](https://vengeoff.github.io/tab-switcher/) · [Политика конфиденциальности](https://vengeoff.github.io/tab-switcher/privacy.html)
