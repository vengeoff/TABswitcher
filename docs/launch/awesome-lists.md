# Awesome lists

Before each PR, open the list's CONTRIBUTING.md (or README "Contributing" section) and check, on the day:

- minimum stars, age or activity requirements (some lists reject projects younger than a few months or below a star count);
- whether authors may add their own projects;
- the exact entry format, alphabetical order, section names, badge/icon conventions;
- whether they want one entry per PR and a specific PR title.

One list per PR, one PR per list. Do not open all PRs on the same day as the launch; wait until the README has the GIF and the first signed release exists.

Link to the repo in every entry unless the list says to link the site.

---

## jaywcjlove/awesome-mac

https://github.com/jaywcjlove/awesome-mac

Section: "Input Methods" or "Utilities" (check which exists; keyboard tools are usually under Utilities or a keyboard-related subsection). The list marks open-source apps with an icon and freeware with another; follow its legend.

Entry (adjust icons to the list's legend):

```
* [Tab Switcher](https://github.com/vengeoff/tab-switcher) - Fixes text typed in the wrong keyboard layout (Russian/English) and switches the layout, an open-source Punto Switcher alternative. [![Open-Source Software][OSS Icon]](https://github.com/vengeoff/tab-switcher) ![Freeware][Freeware Icon]
```

The list also has a Chinese README (`README-zh.md`); check whether they require adding the entry there too.

## serhii-londar/open-source-mac-os-apps

https://github.com/serhii-londar/open-source-mac-os-apps

Section: "Keyboard" or "Utilities" (check). The README is generated from `applications.json`; edit the JSON, not the README, if that is still how it works.

Entry text (short description field):

```
Fixes text typed in the wrong keyboard layout (Russian/English) and switches the layout. Punto Switcher alternative.
```

Languages: Rust, Swift. Category: keyboard / utilities. Screenshot URL: the README GIF.

## rust-unofficial/awesome-rust

https://github.com/rust-unofficial/awesome-rust

Section: "Applications" > "System tools" or "Utilities" (check). This list has had a minimum-popularity rule (stars or crates.io downloads) and CI that checks it; verify the current threshold before submitting, and wait until the repo meets it.

Entry:

```
* [vengeoff/tab-switcher](https://github.com/vengeoff/tab-switcher) - Keyboard layout auto-switcher for macOS (Russian/English): fst dictionaries and a trigram model in a platform-free Rust core
```

## Swift lists: fit assessment

- **matteocrippa/awesome-swift**: lists libraries and frameworks for Swift developers, not end-user apps. Not a fit; skip.
- **open-source-mac-os-apps** already covers Swift apps (above).
- Search GitHub for a current, maintained list of open-source SwiftUI macOS apps or menu-bar apps; if one is active (recent merges), it fits. Check activity before spending time on a PR.

## Other candidates (verify they are maintained)

- **iCHAIT/awesome-macOS**: check whether it still accepts PRs.
- Lists of menu-bar apps: several exist; pick one with merges in the last few months.

---

## PR description (reuse, adjust the section name)

Title: `Add Tab Switcher`

```
Adds Tab Switcher to <section>.

Tab Switcher is a free, open-source (MIT) menu-bar app for macOS that fixes words typed in the wrong keyboard layout (Russian/English) and switches the layout, similar to Punto Switcher. It learns from the user's undos on device and imports/exports its dictionaries as TXT/CSV.

- Repository: https://github.com/vengeoff/tab-switcher
- License: MIT (dictionary data CC BY-SA 4.0)
- Platform: macOS 14+, Apple Silicon

I am the author. I followed the contribution guidelines: <alphabetical order / format / one entry>.
```
