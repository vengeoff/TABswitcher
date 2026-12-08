# TABswitcher — аналог Punto Switcher для macOS (Apple Silicon), Rust + SwiftUI

## Context

Punto Switcher на Mac давно не развивается: нет импорта/экспорта словарей, слабое автоопределение, нет обучения на действиях пользователя. Цель — бесплатное open-source приложение (GitHub + свой сайт), которое:
- автоматически исправляет текст, набранный не в той раскладке (RU ↔ EN), и переключает раскладку;
- учится на отменах и ручных конвертациях пользователя, всё локально;
- импортирует и экспортирует словари в простых TXT/CSV;
- работает в фоне почти бесплатно по памяти и CPU (ядро на Rust), выглядит нативно (SwiftUI, macOS 26 Liquid Glass).

Папка `/Users/venge/Documents/TABswitcher` пустая, кроме двух списков слов-исключений (`gemini-code-*.txt`: EN- и RU-аббревиатуры/сленг, по слову на строку). Они станут дефолтными исключениями и фикстурами для тестов импорта. Не git-репозиторий. Тулчейн есть: rustc 1.96 (Homebrew), Xcode, arm64, macOS 26.7.

Решения пользователя: Rust-ядро + SwiftUI-оболочка; первая версия RU ↔ EN; импорт/экспорт TXT/CSV; распространение бесплатно через GitHub Releases и свой сайт.

## Архитектура

```
TABswitcher/
  Cargo.toml                 # workspace
  crates/core/               # чистая логика, без macOS-зависимостей, 100% unit-тестируемая
    layout.rs  detect.rs  engine.rs  learn.rs  store.rs  io.rs
  crates/mac/                # CGEventTap, TIS, инжект событий, UniFFI-экспорт → staticlib
  tools/build-models/        # генерация словарей и n-грамм из частотных списков
  assets/models/             # ru.fst en.fst ru.tri en.tri (генерируются, коммитятся)
  assets/defaults/           # exceptions-en.txt exceptions-ru.txt (из gemini-файлов)
  app/                       # SwiftUI, project.yml (XcodeGen)
  scripts/build.sh dmg.sh
  site/                      # статичный лендинг для GitHub Pages
  .github/workflows/ci.yml release.yml
```

Поток событий: CGEventTap (активный, отдельный поток с CFRunLoop) → `core::Engine::on_key(keycode, mods, app_id)` → `Action` (`None | Replace{backspaces, text, switch_to} | AutoReplace{…}`) → mac-слой глушит граничную клавишу, шлёт backspace'ы, печатает текст через `CGEventKeyboardSetUnicodeString`, переключает раскладку `TISSelectInputSource`, затем повторяет граничную клавишу. Синтетические события помечаются магическим значением в `kCGEventSourceUserData` и игнорируются тапом.

Ключевые решения:
- Таблица keycode → символ строится в рантайме через `UCKeyTranslate` для реально установленных раскладок (US/ABC, Russian, Russian-PC). Ядро получает её как данные. Так корректно работают любые варианты раскладок и ISO/ANSI клавиатуры.
- Детектор: словарь (`fst`, mmap, top ~200k словоформ на язык) + триграммная модель (log-prob) + запрещённые паттерны (`ъ`/`ь`/`ы` в начале слова, невозможные EN-кластеры) + пользовательские данные. Решение по запасу (margin) между «как набрано» и «в другой раскладке»; при сомнении не переключать (ложное переключение хуже пропуска).
- Раннее переключение посреди слова (после 3–4 символов при очень высокой уверенности) — то, чего нет у Punto. За настройкой, по умолчанию включено.
- Хранилище без БД: `settings.toml`, `exceptions.txt`, `autoreplace.csv`, `learned.csv` в `~/Library/Application Support/TABswitcher/`. Формат хранения = формат импорта/экспорта, файлы читаются руками. Запись атомарная (temp + rename), обучение сбрасывается на диск с debounce 30 с и при выходе.
- FFI через `uniffi` (proc-macro): объект `Engine` + callback-интерфейс для событий в Swift (HUD/вспышка иконки при переключении).
- Только `aarch64-apple-darwin`, минимум macOS 14.

## Функции

Паритет с Punto:
- автопереключение на границе слова (пробел, пунктуация, Enter, Tab), сброс буфера на клики, стрелки, ⌘-шорткаты;
- хоткеи (настраиваемые): отмена/конвертация последнего слова, конвертация выделения, смена регистра выделения, транслит выделения, пауза;
- исправление регистра: `ПРивет` → `Привет`, случайный CapsLock `пРИВЕТ` → `Привет`;
- автозамена (сокращение → текст);
- исключения (слова, которые не трогать), чёрный список приложений;
- автопауза при Secure Input (поля паролей) и в выбранных приложениях.

Лучше Punto:
- самообучение (всё локально, видно и редактируется в UI, выключается):
  1. отмена автопереключения → слово получает штраф, после 2 отмен попадает в выученные исключения;
  2. ручная конвертация слова, которое не переключилось → пара запоминается, дальше переключается автоматически;
  3. слова, оставленные без правки и продолженные текстом, повышают пользовательскую частоту (имена, сленг, термины);
  4. априорная вероятность языка по приложению (Terminal чаще EN, Telegram чаще RU);
- раннее переключение посреди слова;
- импорт/экспорт TXT/CSV:
  - исключения: TXT, слово на строку, `#` — комментарий, UTF-8, trim, dedupe;
  - автозамены: CSV `from,to`;
  - выученное: CSV `word,lang,count`;
  - режимы импорта «объединить» и «заменить», отчёт: добавлено / дубликаты / ошибки со строкой.

Приватность: нет сети, кроме проверки обновлений (Sparkle, отключаемо). Нажатия нигде не логируются; на диск попадают только выученные слова, и только если обучение включено.

## Глобальные ограничения (для ревьюеров)

- arm64 only, macOS ≥ 14.
- Простой (окно настроек закрыто): phys_footprint («Память» в Мониторе активности) ≤ 30 МБ для приложения с ядром, CPU ≈ 0%.
- Обработка одного события в тапе: p99 ≤ 1 мс (иначе macOS отключает тап по таймауту; при `kCGEventTapDisabledByTimeout` тап переподключается).
- Детектор на эталонном корпусе: precision ≥ 99.5%, recall ≥ 95% для слов длиной ≥ 3.
- Ядро (`crates/core`) не зависит от macOS API.
- Ни одной сетевой операции в Rust-коде.
- Конвенции: conventional commits, коммиты только в рамках задач плана.

## Задачи (последовательно, subagent-driven development)

Работа в текущей папке, без git worktree (глобальное правило пользователя). Перед Task 1 — `git init` и ветка `dev`.

1. Скелет: workspace, `crates/core`, `crates/mac` (пустые), `.gitignore`, CI (`cargo fmt --check`, `clippy -D warnings`, `cargo test`) на macOS arm64-раннере. Перенести `gemini-code-*.txt` в `assets/defaults/exceptions-{en,ru}.txt`.
2. `core::layout`: тип таблицы keycode ↔ символ для двух раскладок (с Shift), конвертация строки между раскладками, фикстура US + Russian и Russian-PC. Тесты: `ghbdtn` → `привет`, `руддщ` → `hello`, пунктуация и регистр.
3. `tools/build-models`: из частотных списков (hermitdave/FrequencyWords, OpenSubtitles; CC BY-SA 4.0, атрибуция в README/About) собрать `*.fst` и триграммные таблицы в `assets/models/`. Размер всех моделей ≤ 8 МБ. Скрипт регенерации воспроизводим.
4. `core::detect` + eval-харнесс: скоринг, margin, запрещённые паттерны, исключения. Эталонный корпус `tests/data/eval.tsv` (слова в правильной и неправильной раскладке, RU/EN, имена, аббревиатуры, слова из `assets/defaults`). `cargo test --release eval` проверяет пороги precision/recall из ограничений.
5. `core::engine`: машина состояний: буфер слова, границы, сброс, `Action`, отмена (повторное нажатие хоткея), исправление регистра, автозамена, раннее переключение, приоритет приложения. Тесты на последовательности нажатий.
6. `core::learn` + `core::store`: события обучения (undo, manual convert, accepted word), веса и пороги, per-app prior, атомарная запись файлов, debounce, миграция версии `settings.toml`.
7. `core::io`: импорт/экспорт TXT/CSV (крейт `csv`), режимы merge/replace, валидация (длина, недопустимые символы, BOM, CRLF), отчёт. Тест на реальных `assets/defaults/*.txt`.
8. `crates/mac`, ввод: CGEventTap (крейты `objc2`, `core-foundation`, `core-graphics`), маркировка синтетики, инжект, TIS (список и переключение раскладок), `UCKeyTranslate` → таблица для `core::layout`, `IsSecureEventInputEnabled`, frontmost app (`NSWorkspace`), конвертация выделения (AX `kAXSelectedTextAttribute`, фолбэк — буфер обмена с восстановлением содержимого). Проверка прав Input Monitoring и Accessibility. Ручной smoke-бинарь `cargo run -p mac --example tap`.
9. FFI: `uniffi`-экспорт (`Engine`, настройки, CRUD словарей, import/export, статистика, callback событий), `scripts/build.sh`: `cargo build --release` → staticlib + Swift-биндинги в `app/Generated/`.
10. SwiftUI-приложение (`app/`, XcodeGen, `LSUIElement`): `MenuBarExtra` (вкл/пауза, текущая раскладка, последние переключения), онбординг выдачи прав с deeplink в System Settings, окно настроек с вкладками «Основные / Хоткеи / Исключения / Автозамена / Обучение / Приложения / Импорт и экспорт / О программе», `fileImporter`/`fileExporter`, автозапуск через `SMAppService`, HUD при переключении. Перед кодом UI — skill `impeccable` (дизайн-ревью, контраст, reduced motion).
11. Производительность: замер RSS (`footprint`, Instruments Allocations), латентности тапа (`os_signpost`), CPU в простое; отчёт с цифрами против ограничений, исправления при превышении.
12. Дистрибуция: `release.yml` по тегу собирает `.app` → DMG, публикует в GitHub Releases, обновляет Sparkle appcast (EdDSA) на GitHub Pages, Homebrew cask в своём tap. Нотаризация включается при наличии секретов Developer ID (платный Apple Developer, $99/год); без неё в README инструкция «правый клик → Открыть».
13. Лендинг `site/` (статичный, GitHub Pages): skill `impeccable` + `web-release-checklist`, скриншоты, ссылка на DMG и brew, Privacy и License.

Каждая задача: implementer-сабагент (TDD) → task-reviewer (spec + quality) → фиксы → запись в `.superpowers/sdd/progress.md`. В конце — финальное ревью всей ветки самой сильной моделью.

## Риски

- Для активного тапа и инжекта нужны права Accessibility + Input Monitoring. Без нотаризации Gatekeeper ругается при первом запуске. Права сбрасываются при смене подписи: в dev-сборках подписывать стабильным self-signed сертификатом.
- Electron- и Java-приложения иногда теряют быстрые синтетические backspace'ы: нужна настраиваемая задержка между событиями и per-app режим «через буфер обмена».
- Лицензия частотных списков (CC BY-SA) обязывает к атрибуции; код проекта — MIT.

## Проверка (end-to-end)

1. `cargo test --workspace` и `cargo test --release eval`: все тесты зелёные, пороги precision/recall выполнены.
2. `scripts/build.sh && xcodebuild -scheme TABswitcher`: собирается `.app`.
3. Ручной сценарий в TextEdit, Safari, Telegram, Terminal, VS Code: набрать `ghbdtn vbh` → `привет мир`, раскладка RU; `руддщ` → `hello`; отменить хоткеем → вернулось и запомнилось; повторить ещё раз → больше не переключает; набрать слово из `exceptions-en.txt` (`ssh`, `npm`) → не трогает; поле пароля → пауза.
4. Импорт `assets/defaults/exceptions-ru.txt` через UI → отчёт с числами; экспорт → файл побайтно совпадает после повторного импорта (round-trip).
5. Метрики задачи 11 в пределах ограничений.
6. DMG из `release.yml` ставится на чистую macOS, онбординг прав проходит.
