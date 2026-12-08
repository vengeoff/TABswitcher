# Show HN

Read https://news.ycombinator.com/showhn.html before posting. Show HN is for things people can try; the link should go to the repo or the site, not a signup. Do not ask anyone to upvote, and do not have friends comment. Post the first comment right after submitting.

URL field: https://github.com/vengeoff/tab-switcher (HN readers prefer the repo; the README must have the GIF and a download link by then).

## Title (max 80 characters)

Show HN: Tab Switcher – fixes text typed in the wrong keyboard layout on macOS

Alternative:

Show HN: Open-source Punto Switcher alternative for macOS, Rust core and SwiftUI

## First comment

If you type in two languages with different alphabets, you have typed a whole word in the wrong layout: `ghbdtn` instead of `привет` (Russian), or the reverse. On Windows and Mac, Russian speakers have long used Punto Switcher for this, which watches what you type, retypes the word in the right layout and switches the layout. The Mac version hasn't been actively developed for a long time, so I wrote a replacement.

What it does: fixes the word after space, punctuation or Enter (or mid-word when it is confident), double Shift to undo or force a conversion, hotkeys for converting selected text, transliteration and case, autoreplace, exceptions, per-app exclusions, pause in password fields. Russian and English only for now.

Some details that might be interesting here:

- The core is Rust with no macOS dependencies. It gets keycode, modifiers and the frontmost app's bundle id, and returns an action. The macOS layer (CGEventTap, input source switching, event injection) is a separate crate; the menu-bar UI is SwiftUI via uniffi.
- The detector compares "as typed" against "in the other layout" using fst dictionaries (~200k word forms per language, from the FrequencyWords lists, CC BY-SA 4.0), a trigram model and some forbidden patterns, and only switches when the margin is large. A false switch (mangling `ssh` or a colleague's name) is much worse than a miss, so it is tuned for precision.
- There is an eval harness in the test suite: 3,106 scored words, including held-out rare words not in the dictionary. Precision is 100% and recall 98% overall; on the held-out rare words recall is about 93%, which is where it is weakest. The corpus is generated, so real-world numbers will differ.
- Injected events are posted through the tap proxy, not at the HID level, so they are ordered before keystrokes already in the queue. Otherwise fast typing interleaves the next letter with the correction.
- It learns on device: two undos of the same word and that word is never switched again; two manual conversions and it is always switched; and it keeps a per-app language prior. Learned words are a plain CSV you can view, export or delete. Exceptions and autoreplace lists import and export as TXT/CSV too.
- Numbers, all from one M1 Pro and documented in docs/perf.md: about 5 µs p99 per keystroke in an in-process benchmark that excludes OS overhead (the real-tap measurement is not in the report yet), 0% idle CPU, about 28 MB memory by Activity Monitor's footprint (estimate).

Limitations: Apple Silicon and macOS 14+ only. It needs Input Monitoring and Accessibility, as any tool of this kind does. No telemetry; the only network access is the optional Sparkle update check in release builds. [If not notarized: the build is not notarized yet.]

MIT licensed. Windows and more languages are planned but not started. I'd especially like to hear about words it gets wrong, and from anyone who has written low-level keyboard hooks on Windows.
