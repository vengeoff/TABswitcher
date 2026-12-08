# Reddit

Before posting, read the current sidebar rules of each sub. r/macapps has specific requirements for developer posts (flair, disclosure that you are the developer, pricing stated up front, limits on how often you can post about your own app). Rules change; follow what the sub says on the day, not this file.

General norms that apply everywhere on Reddit:

- Say you are the developer in the first line.
- Post once per sub. Do not cross-post the same text to many subs on the same day.
- Stay in the thread for the first few hours and answer every question, including critical ones.
- Do not ask friends to upvote. Reddit detects vote rings and removes posts.
- A recent account with only self-promotion posts gets filtered. Post from an account with some normal history.

---

## r/macapps

Flair: whatever the sub uses for developer / free app posts at the time.

**Title**

Tab Switcher: free, open-source auto-fix for text typed in the wrong keyboard layout (RU/EN, Apple Silicon)

**Body**

I'm the developer. Tab Switcher is a menu-bar app that notices when you typed a word in the wrong keyboard layout, retypes it and switches the layout. If you write in Russian and English, you know `ghbdtn` instead of `привет`. It's an alternative to Punto Switcher, which hasn't been actively developed on the Mac for a long time.

Price: free. MIT license, no ads, no subscription, no telemetry.

What it does:

- Fixes the word after space, punctuation or Enter, in both directions (`ghbdtn` becomes `привет`, `руддщ` becomes `hello`). When it is confident, it fixes mid-word.
- Double Shift: undo a wrong fix, or convert a word it missed.
- Hotkeys for selected text: fix layout (⌥⇧Space), transliterate (⌃⌥T), toggle case (⌃⌥C), pause (⌃⌥P). All rebindable.
- Fixes two leading capitals (`HEllo` style), text autoreplace, exception list, per-app exclusions, pauses itself in password fields.
- Learns on device: undo a fix for the same word twice and it is never switched again; convert a missed word by hand twice and it is switched from then on. It also learns which language you usually use in each app. Learned words can be viewed, exported and deleted, and learning can be turned off.
- Exceptions, autoreplace and learned words import/export as plain TXT/CSV.

Under the hood: Rust core, native SwiftUI menu-bar app. The detector errs on the side of not switching. On a test set of about 3,100 words it had no false switches and caught about 98% of the words that should be switched; rare words outside the dictionary are the weak spot. Idle CPU is 0%, memory is about 28 MB (my estimate of what Activity Monitor shows).

Limitations, up front:

- macOS 14+ and Apple Silicon only. No Intel build.
- Russian and English only in this version. Windows and more languages are planned, not started.
- Needs Input Monitoring and Accessibility permissions. Any layout switcher on macOS needs both: one to see keystrokes, the other to erase and retype the word. Keystrokes are not logged or sent anywhere; the only network access is the optional Sparkle update check in release builds.
- [If not notarized] The build is not notarized yet, so the first launch needs right-click > Open.

Site: https://vengeoff.github.io/tab-switcher/
Source: https://github.com/vengeoff/tab-switcher
Homebrew (after the tap is created): `brew install --cask vengeoff/tap/tab-switcher`

If it gets a word wrong for you, I'd like to hear which word and in which app.

---

## r/rust (short, technical)

Check whether r/rust wants this as a standalone post or in its weekly "what are you working on" thread at the time you post. Keep the focus on Rust; the app itself is secondary.

**Title**

Keyboard-layout auto-switcher for macOS with a platform-free Rust core: fst dictionaries, trigram model, eval harness

**Body**

I built Tab Switcher, an open-source (MIT) tool that fixes text typed in the wrong keyboard layout (Russian/English) on macOS. The UI is SwiftUI; everything else is Rust. A few things that might interest this sub:

- `crates/core` has no macOS dependencies. It takes a keycode, modifiers and the frontmost app id, and returns an action (nothing / replace N chars with text and switch layout / autoreplace). Keystroke sequences are unit-tested without an OS.
- Detection: per-language `fst` sets of about 200k word forms plus a trigram log-prob model in `fst` as well, forbidden-pattern rules, and user data. It switches only when the margin between "as typed" and "in the other layout" is large enough.
- `tests/eval.rs` runs a generated corpus (3,178 rows, 3,106 scored) sliced into dictionary words, held-out rare words (ranks 200k to 300k), hand-written cases and default exceptions. It fails below 99.5% precision or 95% recall. Current: precision 100%, recall 98.0% overall; the held-out slice is about 93%. Average decision time in that test is 1.5 µs per word.
- `crates/mac` uses `core-graphics`, `core-foundation` and `objc2` for the CGEventTap, input-source switching (TIS, main thread only: concurrent calls crash) and event injection. Injected events go through the tap proxy so they are ordered before keystrokes already queued, and are tagged via `kCGEventSourceUserData` so the tap skips them.
- Swift bindings are generated with `uniffi` (proc-macro) from a staticlib.
- In-process benchmark of the callback logic (no OS calls): p99 about 5 µs over 2,004 keystrokes on an M1 Pro. The real-tap measurement is behind a `perf` feature; methodology in `docs/perf.md`.

Repo: https://github.com/vengeoff/tab-switcher

Feedback on the detector design and the eval setup is very welcome.

---

## Other subs: fit assessment

- **r/russian**: not a fit. It is a sub for people learning Russian; a layout tool for bilingual typists is off-topic there and would read as spam. Skip.
- **r/MacOS**: possible, but check its self-promotion rule first; many large Apple subs restrict or ban developer self-promotion. If allowed, reuse the r/macapps text, shortened.
- **r/apple**: skip; it generally does not allow app self-promotion.
- **r/opensource**: acceptable for a short post focused on the license and the on-device learning; check the rules.
- **r/SideProject**: acceptable, and tolerant of self-promotion; low reach for a niche Mac tool.
- Russian-speaking Reddit communities are small; Habr and Telegram cover that audience better.
