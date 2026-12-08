# Tab Switcher — implementation plan

Обзор, мотивация и функции: `docs/overview.md`. Этот файл — задачи с точными интерфейсами. Каждая задача самодостаточна; значения и сигнатуры отсюда использовать дословно.

## Global Constraints

- Target: `aarch64-apple-darwin` only, macOS ≥ 14. Rust edition 2024, toolchain Homebrew rustc 1.96.
- Idle (settings window closed): phys_footprint (Activity Monitor "Memory") ≤ 30 MB for app + core, CPU ≈ 0%. (Revised from "RSS ≤ 25 MB" on 2026-12-08: ps RSS counts shared system framework pages; an empty SwiftUI app alone is ~74 MB RSS / 14 MB footprint.)
- Event-tap callback: p99 ≤ 1 ms. On `kCGEventTapDisabledByTimeout` / `ByUserInput` the tap re-enables itself.
- Detector on eval corpus: precision ≥ 99.5%, recall ≥ 95% for words with length ≥ 3.
- `crates/core` has no macOS-specific dependencies and builds/tests on any OS.
- No network operations in any crate that ships in the app (`crates/core`, `crates/mac`). Dev tooling may download data via shell scripts only.
- Keystrokes are never logged. Only learned words are persisted, and only when learning is enabled (rules in Task 7).
- All user files live in `~/Library/Application Support/TABswitcher/`; writes are atomic (temp file in same dir + rename).
- Conventional commits (`feat:`, `fix:`, `chore:`, `test:`, `docs:`, `refactor:`), each ending with `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.
- `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` stay green after every task.
- Minimal code: no abstraction, option or dependency that the task does not need.

## Shared types (crates/core)

```rust
// crates/core/src/layout.rs
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Lang { En, Ru }
impl Lang { pub fn other(self) -> Lang }

// crates/core/src/engine.rs
pub struct KeyInput { pub keycode: u16, pub shift: bool, pub caps: bool, pub cmd: bool, pub ctrl: bool, pub opt: bool }
pub enum Action {
    None,
    /// Delete `delete` chars before the caret, type `insert`, switch layout if `switch_to`,
    /// then (if `repost`) re-post the triggering key event so it is produced in the new layout.
    Replace { delete: usize, insert: String, switch_to: Option<Lang>, repost: bool },
}
```

---

### Task 1: Workspace scaffold + CI

Files: `Cargo.toml` (workspace, `resolver = "3"`, members `crates/core`, `crates/mac`, `tools/build-models`), `crates/core/{Cargo.toml,src/lib.rs}`, `crates/mac/{Cargo.toml,src/lib.rs}`, `tools/build-models/{Cargo.toml,src/main.rs}` (prints usage, nothing else), `.gitignore` (`/target`, `.superpowers/`, `.DS_Store`, `app/build/`, `app/Generated/`, `*.xcodeproj/xcuserdata`), `rust-toolchain.toml` is NOT added (Homebrew toolchain), `.github/workflows/ci.yml`, `README.md` (one paragraph + build commands), `LICENSE` (MIT, copyright "Tab Switcher contributors").

- Package names: `tabswitcher-core` (lib name `tabswitcher_core`), `tabswitcher-mac` (lib name `tabswitcher`), `build-models`.
- Workspace `[profile.release]`: `lto = "fat"`, `codegen-units = 1`, `opt-level = 3`, `panic = "abort"`, `strip = true`.
- CI: on push/PR, `runs-on: macos-15` (arm64), steps: checkout, `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`.
- `assets/defaults/exceptions-en.txt` and `exceptions-ru.txt` already exist (moved from gemini files) — commit them untouched, plus `docs/`.
- Acceptance: `cargo build --workspace`, fmt, clippy, test all pass locally. One commit `chore: scaffold workspace and CI`.

### Task 2: core::layout — key map and conversion

File: `crates/core/src/layout.rs` (+ `Lang` as in Shared types; add `serde` with `derive` to core deps).

```rust
pub struct KeyMap { /* per Lang: (keycode, shift) -> char and char -> (keycode, shift) */ }
impl KeyMap {
    /// rows: (keycode, unshifted char, shifted char). Built at runtime by crates/mac via UCKeyTranslate.
    pub fn new(en: &[(u16, char, char)], ru: &[(u16, char, char)]) -> KeyMap;
    pub fn char_for(&self, lang: Lang, keycode: u16, shift: bool) -> Option<char>;
    pub fn key_for(&self, lang: Lang, ch: char) -> Option<(u16, bool)>;
    /// Char-by-char via physical key. Unmapped chars pass through unchanged.
    pub fn convert(&self, text: &str, from: Lang, to: Lang) -> String;
    /// Fixtures matching macOS "ABC"/"U.S." + "Russian" and "Russian – PC" on ANSI keyboards.
    pub fn us_russian() -> KeyMap;
    pub fn us_russian_pc() -> KeyMap;
}
```

- Fixture keycodes are macOS virtual keycodes (kVK_ANSI_*, e.g. A=0, S=1, … Q=12, Grave=50, Comma=43, Period=47, Slash=44, Semicolon=41, Quote=39, LeftBracket=33, RightBracket=30, number row 18–29). Cover all letter keys, the number row with shift, and punctuation keys. Encode the real differences between Russian (Mac) and Russian – PC (e.g. ё on Grave vs `]`/`\`, punctuation on number row and Slash). Verify against `/System/Library/Keyboard Layouts/` is impossible (they are compiled); use Apple's documented layouts; write one comment citing the layout name per table.
- Caps: conversion preserves case per char (shifted char ↔ shifted char).
- Tests: `ghbdtn`→`привет`, `Ghbdtn`→`Привет`, `руддщ`→`hello`, `vbh`→`мир`, `,`(EN Comma key)→`б`, `ntcn123`→`тест123`, round-trip `convert(convert(s))==s` for all mapped chars of both fixtures, unmapped chars (`€`, emoji) pass through.
- Commit `feat(core): layout key map and conversion`.

### Task 3: tools/build-models — dictionaries and trigram models

Files: `tools/build-models/fetch.sh`, `tools/build-models/src/main.rs`, output `assets/models/{en,ru}.dict.fst`, `assets/models/{en,ru}.tri.fst`, `assets/models/ATTRIBUTION.md`.

- `fetch.sh`: `curl -fsSL` hermitdave/FrequencyWords 2018 `content/2018/en/en_full.txt` and `content/2018/ru/ru_full.txt` into `target/corpus/` (git-ignored); idempotent (skip if present). Data license CC BY-SA 4.0 → `ATTRIBUTION.md` with source URL and license.
- `build-models` (deps: `fst`): reads `<word> <count>` lines; normalizes to lowercase; keeps words that consist only of letters of that language (EN: `a-z` and `'`; RU: `а-яё`), length 1..=24; takes the top 200 000 by count.
  - `*.dict.fst`: `fst::Map`, key = word (UTF-8), value = count (u64).
  - `*.tri.fst`: `fst::Map` of character trigrams over `^^word$` (`^`,`$` boundary markers; so first trigram is `^^w`), value = quantized negative log10 probability `round(-log10(P(c3|c1c2)) * 1000)` with add-k smoothing (k=0.1) computed from count-weighted occurrences; plus key `"\u{1}"` = quantized cost for an unseen trigram (the smoothing floor). Keys must be inserted in sorted byte order.
- Deterministic output (same input → byte-identical files). Total size of 4 files ≤ 8 MB (assert in tool and print sizes).
- Usage: `tools/build-models/fetch.sh && cargo run --release -p build-models -- target/corpus assets/models`.
- Run it and commit the generated files. Test: a unit test in the tool for trigram extraction of `"кот"` → `^^к`, `^ко`, `кот`, `от$`.
- Commit `feat(tools): build dictionary and trigram models`.

### Task 4: core::detect + eval harness

Files: `crates/core/src/detect.rs`, `crates/core/tests/eval.rs`, `crates/core/tests/data/eval.tsv`, generator subcommand in `tools/build-models` (`gen-eval`).

```rust
pub struct LangModel { dict: fst::Map<&'static [u8]>, tri: fst::Map<&'static [u8]> }
pub struct Detector { en: LangModel, ru: LangModel }
pub enum Decision { Keep, Switch }
/// User-specific evidence; implemented by learn::UserData in Task 7. Default impl = no evidence.
pub trait Evidence {
    fn is_exception(&self, word_lower: &str) -> bool { false }
    fn learned(&self, word_lower: &str, lang: Lang) -> u32 { 0 }   // count; >= LEARNED_K means valid word
    fn app_prior(&self, app: &str, lang: Lang) -> f32 { 0.5 }        // P(lang | app)
}
pub const LEARNED_K: u32 = 4;
impl Detector {
    pub fn embedded() -> Detector;   // include_bytes! from assets/models, zero-copy
    pub fn score(&self, word: &str, lang: Lang) -> f32; // higher = more plausible
    pub fn decide(&self, typed: &str, typed_lang: Lang, other: &str, ev: &dyn Evidence, app: &str) -> Decision;
    /// Mid-word early switch: true only with very high confidence (see rules).
    pub fn decide_prefix(&self, typed: &str, typed_lang: Lang, other: &str, ev: &dyn Evidence) -> bool;
}
```

Rules (tune constants on eval, document them as `const` with one-line comments):
- Strip leading/trailing chars that are not letters of the candidate's language before scoring; letters must be ≥ 1 after stripping. Non-letter chars inside a candidate (except `'` for EN, `-` for both) make it implausible.
- Any digit in typed → Keep. Length (after strip) ≤ 1 → Keep. Typed is exception or `learned(typed) >= LEARNED_K` → Keep. `learned(other) >= LEARNED_K` → Switch.
- Dict lookup is lowercase with `ё`→`е` fallback. Score = dictionary bonus based on log frequency if present, else trigram average cost (lower cost = higher score). Impossible patterns → `f32::NEG_INFINITY` (RU: word starts with `ъ`, `ь`, `ы`; three identical letters; EN: no vowel incl. `y` in word of length ≥ 5, etc. — keep the list short and justified by eval).
- Length 2: Switch only if `other` is a dictionary word in the top 5 000 and `typed` is not in the dictionary at all.
- Length ≥ 3: Switch when `score(other) - score(typed)` exceeds `MARGIN` (+ small bias from `app_prior`). When unsure → Keep.
- `decide_prefix`: typed prefix len ≥ 3, typed is not a prefix of any dict word of typed_lang (`fst` `Str::starts_with` automaton), other is a prefix of at least one dict word in top 50 000, and typed contains an impossible pattern or a trigram above a high-cost threshold.
- Eval corpus (`gen-eval` subcommand, deterministic seed): ~3 000 rows `typed_lang<TAB>typed<TAB>expected(keep|switch)`. Sources: words from ranks 1–100k (dict) and ranks 200k–300k of the full lists (held-out, not in dict) for both languages, each in correct layout (expected keep) and converted to the wrong layout via `KeyMap::us_russian()` (expected switch), plus every word of `assets/defaults/*.txt` typed correctly (keep), plus ~50 handcrafted tricky cases (names, `ok`, `ты`/`ns`, mixed). Commit the TSV.
- `tests/eval.rs` (runs in `cargo test`, prints a table): precision = correct switches / all switches, recall = correct switches / expected switches, over rows with length ≥ 3. Asserts precision ≥ 0.995 and recall ≥ 0.95. Also unit tests in `detect.rs` for each rule.
- Commit `feat(core): layout-aware language detector with eval harness`.

### Task 5: core::engine — keystroke state machine

Files: `crates/core/src/engine.rs`, `crates/core/src/text.rs`, `crates/core/src/settings.rs` (only the `Settings` struct + `Default`; persistence is Task 6).

```rust
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Settings {
    pub version: u32,           // 1
    pub enabled: bool,          // true
    pub auto_switch: bool,      // true
    pub early_switch: bool,     // true
    pub fix_two_capitals: bool, // true
    pub learning: bool,         // true
    pub sound: bool,            // false
    pub excluded_apps: Vec<String>,   // bundle ids; default empty
    pub hotkey_convert_last: String,  // "double:shift"
    pub hotkey_convert_selection: String, // "opt+shift+49"
    pub hotkey_transliterate: String, // "ctrl+opt+17"
    pub hotkey_toggle_case: String,   // "ctrl+opt+8"
    pub hotkey_pause: String,         // "ctrl+opt+35"
    pub key_delay_us: u32,            // 0; per-event delay for synthetic events
}

pub struct Engine { /* KeyMap, Detector, Settings, Box<dyn Evidence + LearnSink>, buffer of KeyInput, last action info */ }
pub trait LearnSink { fn undo(&mut self, typed_lower: &str, lang: Lang); fn manual(&mut self, word_lower: &str, lang: Lang); fn accepted(&mut self, word_lower: &str, lang: Lang, app: &str); fn autoreplace(&self, word: &str) -> Option<String>; }
impl Engine {
    pub fn new(keymap: KeyMap, detector: Detector, settings: Settings, user: Box<dyn UserState>) -> Engine; // trait UserState: Evidence + LearnSink
    pub fn set_settings(&mut self, s: Settings);
    pub fn on_key(&mut self, k: KeyInput, layout: Lang, app: &str) -> Action;
    pub fn on_reset(&mut self);                              // mouse click, focus/app change, arrows, cmd/ctrl shortcuts
    pub fn on_convert_last(&mut self, layout: Lang) -> Action; // hotkey: undo last auto action, else manual convert of last word
}
// text.rs
pub fn convert_selection(keymap: &KeyMap, det: &Detector, text: &str) -> (String, Lang); // per-word direction by score; returns text and target layout
pub fn transliterate_ru_en(text: &str) -> String; // ГОСТ 7.79-2000 system B, both directions detected per char
pub fn toggle_case(text: &str) -> String;        // all lower → Title → UPPER → lower cycle based on current state
```

Behavior:
- Buffer holds `KeyInput`s of the current word. Word keys = keys that produce a letter in either layout (so EN `,` `.` `;` `'` `[` `]` `` ` `` count, because they are RU letters) or `'`/`-`. Boundary keys: Space (49), Return (36), Tab (48), Enter (76), and keys producing non-letter punctuation in both layouts. Backspace (51) pops one key. Any key with cmd/ctrl, arrows, Home/End/PageUp/Down, Escape → `on_reset`.
- On boundary: autoreplace first (exact match of typed text, else of converted text) → `Replace { delete: word_len, insert: replacement, switch_to: None, repost: true }`. Else if `auto_switch` and `Detector::decide == Switch` → `Replace { delete: word_len, insert: converted, switch_to: Some(other), repost: true }`. Else case fixes (if enabled): `ПРивет`→`Привет` (first two uppercase, then ≥ 2 lowercase letters and no uppercase; `IDs`, `PCs` stay). Else `accepted()` to learn sink for the previous word (accepted means: not undone before the next boundary) and `Action::None`.
- Early switch: on a word key when `early_switch` and buffer len ≥ 3 and `decide_prefix` → `Replace { delete: buffer_len, insert: converted_prefix, switch_to: Some(other), repost: true }`; the word continues in the new layout.
- `on_convert_last`: if the last Action was an auto switch and nothing was typed since except the boundary → undo: delete inserted text + boundary char, insert original typed + boundary, switch back, `learn.undo(typed)`. Otherwise convert the last word (current buffer, or the previous word if buffer empty) to the other layout, switch layout, `learn.manual(converted)`.
- Disabled (`enabled == false`) or an excluded app → the engine is fully inactive: always `Action::None`, and state (buffer, previous word, undo, pending accepted) is reset, because keys reach the screen unseen. `set_settings` resets when `enabled` or `excluded_apps` change.
- Tests (with `KeyMap::us_russian()`, `Detector::embedded()`, an in-test `UserState` stub): `ghbdtn`+Space → Replace to `привет`; `hello`+Space in EN → None; backspaces handled; reset on click; undo flow; manual convert flow; autoreplace; two-capitals; early switch on `ghbd`; excluded app; disabled. `text.rs` unit tests incl. transliteration examples `Щука`↔`Shchuka`.
- Commit `feat(core): keystroke engine, settings and text transforms`.

### Task 6: core::io + core::store — file formats and persistence

Files: `crates/core/src/io.rs`, `crates/core/src/store.rs`. Deps: `csv`, `toml`.

```rust
// io.rs
pub enum Mode { Merge, Replace }
#[derive(Debug, Default, PartialEq)] pub struct Report { pub added: usize, pub duplicates: usize, pub errors: Vec<(usize /*1-based line*/, String)> }
pub fn read_words(text: &str) -> (Vec<String>, Report);                    // TXT
pub fn write_words(words: &[String]) -> String;
pub fn read_pairs(text: &str) -> (Vec<(String, String)>, Report);           // CSV from,to
pub fn write_pairs(pairs: &[(String, String)]) -> String;
pub fn read_learned(text: &str) -> (Vec<(String, Lang, u32)>, Report);      // CSV word,lang,count
pub fn write_learned(rows: &[(String, Lang, u32)]) -> String;
pub fn merge<T: Clone + PartialEq>(into: &mut Vec<T>, new: Vec<T>, key: impl Fn(&T) -> String, mode: Mode, report: &mut Report);
```
- TXT: UTF-8; strip BOM; CRLF/LF; trim; skip empty and `#` lines; lowercase; dedupe (count duplicates); error for words longer than 64 chars or containing whitespace/control chars.
- CSV: optional header row (`from,to` / `word,lang,count` detected and skipped); quoted fields allowed; `lang` must be `en`/`ru`; `count` u32; bad rows go to `errors`, valid rows still import.
- Writers produce the canonical form: TXT sorted, one per line, trailing newline; CSV with header, sorted by key. Round-trip: `write(read(write(x))) == write(x)`.

```rust
// store.rs
pub struct Store { dir: PathBuf }
pub struct Data { pub settings: Settings, pub exceptions: Vec<String>, pub autoreplace: Vec<(String, String)>, pub learned: Vec<(String, Lang, u32)>, pub app_prior: Vec<(String, u32, u32)> /* app,en,ru */ }
impl Store {
    pub fn new(dir: PathBuf) -> Store;
    pub fn default_dir() -> PathBuf;  // $HOME/Library/Application Support/TABswitcher
    pub fn load(&self) -> std::io::Result<Data>; // missing dir/files → defaults; first run writes exceptions.txt from assets/defaults/*.txt (include_str!)
    pub fn save(&self, d: &Data) -> std::io::Result<()>; // atomic per file
}
```
- Files: `settings.toml`, `exceptions.txt`, `autoreplace.csv`, `learned.csv`, `app_prior.csv` (`app,en,ru`).
- A corrupt file is renamed to `<name>.corrupt-<unix ts>` and defaults are used (never lose the user's data silently, never crash).
- `settings.toml` with unknown/missing keys loads via `#[serde(default)]`; `version` kept for future migrations.
- Tests: io unit tests for every rule above, a test that loads the real `assets/defaults/*.txt` and reports 0 errors, store round-trip in a temp dir (`std::env::temp_dir()` + unique name; no new dev-dependency), corrupt-file test.
- Commit `feat(core): import/export formats and persistent store`.

### Task 7: core::learn — self-learning user data

File: `crates/core/src/learn.rs`.

```rust
pub struct UserData { exceptions: HashSet<String>, autoreplace: HashMap<String, String>, learned: HashMap<(String, Lang), u32>, pending: HashMap<(String, Lang), u32>, app_prior: HashMap<String, (u32, u32)>, learning: bool, dirty: bool }
impl UserData {
    pub fn from_data(d: &store::Data) -> UserData;
    pub fn write_into(&self, d: &mut store::Data);   // for Store::save
    pub fn take_dirty(&mut self) -> bool;
    // CRUD used by UI via FFI:
    pub fn add_exception / remove_exception / set_autoreplace / remove_autoreplace / forget_learned(word, lang) / clear_learned
}
impl Evidence for UserData {} ; impl LearnSink for UserData {}
```
Rules:
- `undo(typed, lang)`: `learned[(typed, lang)] += LEARNED_K / 2` (two undos ⇒ valid ⇒ never switched again).
- `manual(word, lang)`: `learned[(word, lang)] += LEARNED_K / 2`.
- `accepted(word, lang, app)`: increments `app_prior[app]` for `lang`; if the word is NOT in the built-in dictionary, increments `pending[(word, lang)]`; once pending ≥ `LEARNED_K` it moves to `learned` (persisted). Pending is memory-only. Privacy filter for anything persisted: 2..=24 chars, letters of that language only (no digits, no symbols).
- `learning == false` → all sink methods are no-ops.
- `app_prior(app, lang)` = (count_lang + 1) / (total + 2).
- Saturating arithmetic; `learned` capped at 50 000 entries (drop lowest counts).
- Tests for each rule, plus integration with `Engine`: two undos of `ssh` typed in EN → third time `ssh` is kept.
- Commit `feat(core): self-learning user data`.

### Task 8: crates/mac — macOS input layer

Files: `crates/mac/src/{lib.rs,tap.rs,inject.rs,input_source.rs,hotkey.rs,selection.rs,permissions.rs,service.rs}`, `crates/mac/examples/tap.rs`. Deps: `core-foundation`, `core-graphics` (event tap + event creation), `objc2`, `objc2-foundation`, `objc2-app-kit` (NSWorkspace frontmost app, NSPasteboard), raw `extern "C"` for Carbon/HIToolbox (`TISCopyCurrentKeyboardInputSource`, `TISCreateInputSourceList`, `TISSelectInputSource`, `TISGetInputSourceProperty`, `kTISPropertyUnicodeKeyLayoutData`, `kTISPropertyInputSourceLanguages`, `UCKeyTranslate`, `LMGetKbdType`, `IsSecureEventInputEnabled`), ApplicationServices (`AXIsProcessTrustedWithOptions`, `AXUIElementCreateSystemWide`, `kAXFocusedUIElementAttribute`, `kAXSelectedTextAttribute`), `IOHIDRequestAccess`/`IOHIDCheckAccess` (Input Monitoring).

- `input_source`: find installed EN (ABC/US/any `en` language) and RU sources; current source → `Lang`; select by `Lang`; build `KeyMap` via `UCKeyTranslate` for keycodes 0..=50 with and without shift (dead-key state ignored).
- `tap`: active `CGEventTap` at `kCGSessionEventTap`, head insert, mask keyDown + flagsChanged + mouse down events, on a dedicated thread with its own CFRunLoop. Callback: ignore events whose `EVENT_SOURCE_USER_DATA` == `0x54414253` ("TABS"); if `IsSecureEventInputEnabled()` → pass through and `on_reset`; detect hotkeys (`hotkey.rs` parses `"double:shift"` = two shift press/release within 300 ms with no other key, and `"<mods>+<keycode>"` where mods ∈ cmd, ctrl, opt, shift) and swallow them; otherwise call `Engine::on_key` under a `Mutex` held only for the call; for `Action::Replace` swallow the event, then perform the action on a separate worker thread via a channel (so the callback returns immediately), reposting the original key (copied event, tagged) if `repost`. Re-enable tap on timeout/user-input disable. Mouse down → `on_reset`. Frontmost bundle id cached and refreshed on `NSWorkspaceDidActivateApplicationNotification` (or polled cheaply per word boundary) — never per keystroke via ObjC allocation.
- `inject`: backspaces (keycode 51) × n, unicode text via `CGEventKeyboardSetUnicodeString` in chunks of ≤ 20 UTF-16 units, all tagged; optional `key_delay_us` sleep between events.
- `selection`: read selected text via AX; if unavailable, clipboard fallback (save pasteboard items, send ⌘C, read, later restore); write back by typing replacement (selection is replaced by typing). Used for convert/transliterate/toggle-case hotkeys with `core::text`.
- `permissions`: `has_accessibility()`, `has_input_monitoring()`, `request_*()`; `service.rs` exposes `Service { start(store_dir) -> Result, stop(), engine handle }` used by FFI in Task 9: loads `Store`, builds `UserData` + `Engine`, starts tap, saves dirty user data every 30 s and on `stop()`.
- Tests: unit tests for `hotkey` parsing/state machine; `KeyMap` built from the live system in an `#[ignore]` test. `examples/tap.rs` runs the service in the foreground printing actions (manual smoke; document in README).
- Commit `feat(mac): event tap, input sources, injection and selection`.

### Task 9: FFI with UniFFI + build script

Files: `crates/mac/src/ffi.rs`, `crates/mac/uniffi-bindgen.rs` (bin), `scripts/build.sh`. Deps: `uniffi` (proc-macro mode, `cli` feature for the bindgen bin). `crates/mac` crate-type `["staticlib", "lib"]`.

Exported API (`#[uniffi::export]`):
```
object Core {
  constructor new()                              // default store dir
  start() throws CoreError; stop(); is_running() -> bool
  settings() -> FfiSettings; set_settings(FfiSettings) throws CoreError
  has_accessibility() -> bool; has_input_monitoring() -> bool; request_permissions()
  exceptions() -> [string]; add_exception(string); remove_exception(string)
  autoreplace() -> [Pair]; set_autoreplace(from, to); remove_autoreplace(from)
  learned() -> [Learned]; forget_learned(word, lang); clear_learned()
  import_file(kind: DataKind, path, mode: ImportMode) throws CoreError -> ImportReport
  export_file(kind: DataKind, path) throws CoreError
  set_listener(listener: Box<dyn CoreListener>)
}
callback interface CoreListener { on_switch(from: string, to: string, lang: FfiLang); on_layout(lang: FfiLang); on_paused(paused: bool) }
enum DataKind { Exceptions, Autoreplace, Learned }
```
- `FfiSettings`, `Pair`, `Learned`, `ImportReport`, `FfiLang`, `ImportMode` are `uniffi::Record`/`uniffi::Enum` mirrors of core types (convert with `From`).
- `scripts/build.sh`: `cargo build --release -p tabswitcher-mac --target aarch64-apple-darwin`, then `cargo run -p tabswitcher-mac --bin uniffi-bindgen -- generate --library target/aarch64-apple-darwin/release/libtabswitcher.dylib --language swift --out-dir app/Generated` (build cdylib for bindgen if required), copy `libtabswitcher.a` to `app/Generated/`. Fail fast (`set -euo pipefail`).
- Test: Rust unit test that `Core` import/export round-trips through a temp dir. Script runs clean.
- Commit `feat(mac): UniFFI bindings and build script`.

### Task 10: SwiftUI app

Files: `app/project.yml` (XcodeGen), `app/TABswitcher/{TABswitcherApp.swift, AppModel.swift, MenuBarView.swift, OnboardingView.swift, Settings/*.swift, HUD.swift, Info.plist, TABswitcher.entitlements, Assets.xcassets}`.

- App: `LSUIElement = YES`, bundle id `io.github.tabswitcher.TABswitcher`, deployment target macOS 14, arm64 only, hardened runtime, no sandbox (event taps need it off). Links `Generated/libtabswitcher.a`, includes `Generated/*.swift` + modulemap/header. `preBuildScripts` runs `../scripts/build.sh`.
- `MenuBarExtra` (`.menuBarExtraStyle(.window)`): toggle on/off, current layout badge (EN/RU), last 5 switches (memory only), Settings…, Quit. Icon reflects state (active / paused / no permissions).
- Onboarding window when permissions missing: two steps (Input Monitoring, Accessibility), each with a button that opens the exact System Settings pane (`x-apple.systempreferences:com.apple.preference.security?Privacy_ListenEvent` / `?Privacy_Accessibility`) and live status polling every 1 s while the window is open.
- `Settings` scene with tabs: Основные (toggles from `Settings`, autostart via `SMAppService.mainApp`), Хоткеи (recorder fields producing the `"<mods>+<keycode>"`/`"double:shift"` format), Исключения (searchable list, add/remove), Автозамена (table from→to), Обучение (learned list with forget, clear-all with confirmation, learning toggle), Приложения (excluded apps picker from running apps), Импорт и экспорт (per DataKind: Import (merge/replace) via `fileImporter`, Export via `fileExporter`; shows `ImportReport` incl. first 20 errors with line numbers), О программе (version, MIT, data attribution CC BY-SA).
- HUD: small non-activating panel near the menu bar for 0.8 s on switch, respects Reduce Motion; off by default if `sound`… (no: HUD has its own toggle in Основные; default on).
- UI language Russian; follow skill `impeccable` before writing views (native controls, system font, SF Symbols, contrast ≥ 4.5:1, Reduce Motion).
- Acceptance: `xcodegen generate && xcodebuild -project app/TABswitcher.xcodeproj -scheme TABswitcher -configuration Debug build` succeeds; app launches, menu bar item appears (manual).
- Commit `feat(app): SwiftUI menu bar app, onboarding and settings`.

### Task 11: Performance verification

- Add `os_signpost`-free timing: in `crates/mac` behind `cfg(feature = "perf")`, measure callback duration, keep a 1024-sample ring buffer, print p50/p99 on `stop()`.
- Measure with Release builds: idle memory as `phys_footprint` (`footprint -p <pid>`; `ps -o rss` reported for reference) after 1 min idle against the ≤ 30 MB target, CPU idle (`ps -o %cpu` over 60 s), and callback-logic p99 over ~2 000 keys with an in-process benchmark (`cargo test --release -p tabswitcher-mac bench -- --ignored --nocapture`). No synthetic typing into other apps: the real-tap p99 comes from the `perf` ring buffer during a human typing session.
- Write `docs/perf.md` with the numbers vs Global Constraints; fix any violation (e.g. lazy-load detector, avoid allocations in the callback).
- Commit `perf: measure and document resource usage`.

### Task 12: Release pipeline

Files: `.github/workflows/release.yml`, `scripts/dmg.sh`, `packaging/homebrew/tab-switcher.rb`, Sparkle integration in app (`SPUStandardUpdaterController`, `SUFeedURL` = `https://<owner>.github.io/tab-switcher/appcast.xml` as a build setting placeholder `APPCAST_URL`), `docs/RELEASING.md`.

- On tag `v*`: build Release on `macos-15`, sign with Developer ID if secrets `DEVELOPER_ID_P12`, `DEVELOPER_ID_PASSWORD`, `NOTARY_*` exist (else ad-hoc `codesign -s -`), notarize + staple when signed, `scripts/dmg.sh` builds DMG with `hdiutil` (app + /Applications symlink), upload to GitHub Release, generate appcast with Sparkle `generate_appcast` using `SPARKLE_ED_PRIVATE_KEY` secret, push to `gh-pages`.
- Homebrew cask template pointing at the release DMG URL with `sha256` placeholder updated by the workflow.
- README: install via DMG / brew; for unsigned builds: right-click → Open.
- Commit `ci: release pipeline, DMG, Sparkle and Homebrew cask`.

### Task 13: Landing site

Files: `site/index.html`, `site/style.css`, `site/privacy.html`, assets. Static, no build step, no trackers, no external fonts at runtime (self-host or system). Russian copy, honest (no fake metrics/testimonials). Sections: what it does, key differences (learning, import/export, Apple Silicon, open source), install (DMG + `brew install --cask`), privacy, FAQ, footer with GitHub/License/Privacy. Follow skills `impeccable` and `web-release-checklist` (meta, OG, sitemap, robots, llms.txt). Deployed by `release.yml` alongside appcast (`site/` → gh-pages root).
- Commit `feat(site): landing page`.
