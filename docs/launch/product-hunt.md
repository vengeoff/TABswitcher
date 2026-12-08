# Product Hunt

Launch only with a signed, notarized build: PH visitors will not right-click > Open. Check PH's current posting guidelines (maker comment, thumbnail and gallery sizes) before scheduling. Do not ask for upvotes in public channels; PH penalizes it.

## Name

Tab Switcher

## Tagline (max 60 characters)

Fixes text typed in the wrong keyboard layout on your Mac

(57 characters.) Alternatives:

- Open-source keyboard layout auto-switcher for macOS (51)
- Auto-fix ghbdtn to привет. Free and open source (47)

## Topics

Mac, Open Source, Productivity, Developer Tools (check what is available).

## Pricing

Free. Open source.

## Description (max ~260 characters, check the current limit)

Tab Switcher notices when you type a word in the wrong layout (Russian/English), retypes it and switches the layout. It learns from your undos on your Mac, imports and exports dictionaries as TXT/CSV, and has no telemetry. Free, MIT, Apple Silicon.

## First comment (maker)

Hi, I'm the maker.

If you write in Russian and English, you type whole words in the wrong layout every day: `ghbdtn` instead of `привет`. Tab Switcher fixes the word after you press space, and switches the layout for you. It is a free, open-source alternative to Punto Switcher for macOS.

What I focused on:

1. Not breaking correct text. A wrong fix is worse than a missed one, so it only switches when it is confident. On my test set of about 3,100 words it made no false switches and caught about 98% of the words it should fix.
2. Learning from you, on your Mac. Undo a fix for the same word twice and it leaves that word alone for good. Fix a missed word by hand twice and it starts fixing it itself. You can see, export and delete everything it learned.
3. Plain files. Exceptions, autoreplace and learned words import and export as TXT/CSV.
4. Staying out of the way. It lives in the menu bar, uses 0% CPU when idle and about 28 MB of memory (my Activity Monitor estimate).

Also: double Shift to undo, hotkeys for selected text, transliteration, case toggle, pause, per-app exclusions, automatic pause in password fields.

Limitations: macOS 14+, Apple Silicon only, Russian and English only for now. Windows and more languages are planned.

It needs Input Monitoring and Accessibility, because it has to see keystrokes and retype words. Keystrokes are never logged or sent anywhere; the code is open so you can check.

I'd love feedback, especially words it gets wrong.

## Gallery shot list

Size: check PH's current recommended gallery size (it has been 1270×760). Use real screenshots, no fake UI, no mock reviews.

1. Hero: the before/after. `ghbdtn vbh` typed in a text field, then `привет мир` with the layout indicator switched. Caption: "Type in the wrong layout. It fixes the word after space."
2. Video or GIF (30–45 s, from `demo-script.md`).
3. Double Shift undo: word fixed, double Shift, word restored. Caption: "Wrong fix? Double Shift puts it back."
4. Settings, Learning tab with a few neutral learned words (`kubectl`, a made-up name). Caption: "Learns from your undos. On your Mac, visible, deletable."
5. Settings, Import and export tab with a sample import report. Caption: "Dictionaries in plain TXT and CSV."
6. Settings, Hotkeys tab (`site/assets/hotkeys.webp` exists). Caption: "Selected text, transliteration, case, pause."
7. Menu bar menu in normal working state with recent fixes. Caption: "Lives in the menu bar."

Thumbnail: the app icon (`site/assets/icon.svg`), 240×240.
