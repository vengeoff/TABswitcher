# Demo: video 30–45 s and README GIF

## Preparation

- Separate macOS user or a cleaned `learned.csv`: nothing personal on screen (no real names in the learned list, no chat windows, no notifications). Turn on Do Not Disturb.
- Release build (signed if available), both layouts enabled (ABC/US and Russian).
- Menu bar: hide unrelated icons (Bartender-like tools or just quit apps) so the Tab Switcher icon and the layout indicator are easy to see.
- App for typing: TextEdit with a large font (28–36 pt), light theme, window about 1280×720. A neutral text field reads better than a code editor for a general audience. For the r/rust / HN audience, a second take in Terminal is optional.
- Recording: QuickTime screen recording or ScreenFlow, 60 fps, crop to the window plus the menu bar area. Show keystrokes with a keystroke visualizer (for example KeyCastr) in the bottom corner, so viewers see that a space or double Shift was pressed.
- Type at a natural speed. Do not speed up the footage: the point is that the fix is instant.
- No music needed. If you add it, keep it quiet and royalty-free.
- Every caption in two languages if the video is shared in both RU and EN venues, or render two versions (preferred: one language per video).

## Video, 30–45 s

| # | Time | Shot | Caption RU | Caption EN |
|---|---|---|---|---|
| 1 | 0–3 s | Empty TextEdit window, EN layout in the menu bar. | Набираю по-русски, а раскладка английская | Typing Russian with the English layout on |
| 2 | 3–9 s | Type `ghbdtn` and Space: it becomes `привет`, the indicator switches to RU. Keep typing the same keys you would for `мир`: it now comes out as `мир` directly, because the layout is already right. | Исправляется после пробела, раскладка переключается | Fixed after space, layout switched |
| 3 | 9–14 s | Continue in RU layout: type `руддщ` and a space, it becomes `hello`, indicator back to EN. | В обе стороны | Works both ways |
| 4 | 14–19 s | Type `ssh` and `npm` (EN layout); nothing changes. Keystroke overlay shows the spaces. | Исключения не трогает | Leaves exceptions alone |
| 5 | 19–25 s | Type a word it fixes that you wanted as typed (pick a real one during rehearsal, for example a Latin nickname). It gets fixed; press Shift twice; the original comes back. | Ошибся? Двойной Shift вернёт как было | Wrong fix? Double Shift undoes it |
| 6 | 25–31 s | Select a sentence typed in the wrong layout, press ⌥⇧Space, it converts. | Исправляет выделенный текст: ⌥⇧Пробел | Converts selected text: ⌥⇧Space |
| 7 | 31–38 s | Open Settings > Обучение: the learned word from shot 5 is in the list (after two undos). Then Импорт и экспорт tab, click Export. | Учится на ваших отменах. Всё на вашем Mac, словари в TXT/CSV | Learns from your undos. On your Mac, dictionaries in TXT/CSV |
| 8 | 38–43 s | End card: app icon, name, site URL, "Free, open source, macOS 14+, Apple Silicon". | Бесплатно, открытый код. vengeoff.github.io/tab-switcher | Free and open source. vengeoff.github.io/tab-switcher |

Notes:

- Shot 5 requires two undos for the word to land in the learned list (shot 7). Record the second undo off camera, or cut shot 7 to a list that already contains it from rehearsal.
- If a shot needs retakes because the detector does not fix a word, use a different word rather than editing the footage. The video must show real behavior.
- Do not show numbers (precision, memory) in the video; they need their measurement conditions, which belong in text.

## README hero GIF, 6–8 s

Goal: someone scrolling the repo understands the app without reading. One idea only.

| Frame | Time | Content |
|---|---|---|
| 1 | 0–0.8 s | Empty text field, EN layout indicator visible (crop must include the menu bar indicator, or add a small "EN" badge overlay). |
| 2 | 0.8–3 s | Type `ghbdtn` letter by letter at natural speed. |
| 3 | 3–3.5 s | Space pressed (keystroke overlay shows "Space"); `ghbdtn` becomes `привет`, indicator switches to RU. |
| 4 | 3.5–5.5 s | Continue `мир` typed normally in RU layout. |
| 5 | 5.5–7.5 s | Hold on `привет мир` so the result is readable, then loop. |

Specs:

- Width 800 px (GitHub shrinks wider images in the README column anyway), 15–20 fps, under 3 MB. Convert with `ffmpeg` + `gifski` for small size and clean text.
- Also export an MP4/WebM of the same clip; GitHub README can embed an uploaded video, and the site can use `<video autoplay muted loop playsinline>` with the GIF as fallback.
- Alt text: "Typing ghbdtn in the English layout; after Space it becomes привет and the layout switches to Russian."
- Respect reduced motion on the site: show a static frame when `prefers-reduced-motion` is set.
