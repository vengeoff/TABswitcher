# Prepared answers

Use as a starting point and answer the actual question in your own words. Never claim more than the repo shows. The data folder stays `~/Library/Application Support/TABswitcher/` after the rename on purpose (keeps existing data); the cask is `tab-switcher`.

---

## Это же кейлоггер. Почему я должен ему доверять? / Isn't this a keylogger?

**RU.** Программа видит нажатия клавиш, иначе она не заметит неправильную раскладку. Но нажатия не записываются ни в файлы, ни в журналы и не уходят в сеть. В памяти держатся текущее и предыдущее слово, короткий список последних исправлений для меню и, пока обучение включено, счётчики слов, которых нет в словаре. На диск попадают только ваши списки и выученные слова. Сетевых вызовов в Rust-коде нет вообще; в релизных сборках сеть использует только Sparkle для проверки обновлений, и это выключается. Сборки из исходников в сеть не ходят. Код открыт под MIT, всё это можно проверить, а если не хотите доверять бинарнику, соберите сами (инструкция в README).

Честная оговорка: если обучение включено, незнакомое словарю слово только из букв, набранное 4 раза и больше, сохраняется в `learned.csv`. Если поле ввода не помечено системой как поле пароля, туда может попасть пароль из одних букв. Список виден на вкладке «Обучение», его можно удалить, обучение выключается.

**EN.** It has to see keystrokes, otherwise it cannot notice the wrong layout. Keystrokes are not written to files or logs and are not sent anywhere. In memory it keeps the current and previous word, a short list of recent fixes for the menu, and, while learning is on, counters for words not in the dictionary. The Rust code makes no network calls at all; release builds use Sparkle only for update checks, which you can turn off, and builds from source make no network requests. The code is MIT-licensed, so you can check all of this or build it yourself.

One caveat, stated in the README: with learning on, a letters-only word not in the dictionary that you type 4 or more times is saved to `learned.csv`. If a text field is not marked as a secure password field, a letters-only password could end up there. You can view and delete the list, or turn learning off.

## Зачем два разрешения? / Why does it need these permissions?

**RU.** «Мониторинг ввода» нужен, чтобы видеть нажатия. «Универсальный доступ» нужен, чтобы стереть неправильное слово, напечатать исправленное и прочитать выделенный текст для исправления по сочетанию клавиш. Без любого из них программа не работает. Так устроен любой переключатель раскладки на macOS. Разрешения выдаются и отзываются в Системных настройках, раздел «Конфиденциальность и безопасность».

**EN.** Input Monitoring lets it see keystrokes. Accessibility lets it erase the wrong word, type the corrected one and read selected text for the hotkey conversion. It does not work without either, and any layout switcher on macOS needs the same two. Both can be revoked in System Settings > Privacy & Security.

## Почему после обновления снова просит разрешения? / Why does it ask for permissions again after an update?

**RU.** [Актуально, пока релизы без Developer ID.] macOS привязывает разрешения к подписи приложения. Неподписанная (ad hoc) сборка меняет подпись с каждой версией, и система сбрасывает разрешения. С подписанными релизами этого не будет.

**EN.** [Only while releases are not Developer ID signed.] macOS ties these permissions to the app's code signature. An ad hoc signed build changes it with every version, so macOS resets the permissions. Signed releases fix this.

## Будет ли версия для Intel? / Intel Macs?

**RU.** Сейчас нет: сборка только для Apple Silicon (M1 и новее) и macOS 14+. Intel-сборку я не проверял и не могу тестировать. Если для вас это важно, отметьтесь в issue [ссылка на issue про Intel, создайте до запуска].

**EN.** Not now: Apple Silicon and macOS 14+ only. I have not tried an Intel build and cannot test one yet. If it matters to you, add a thumbs-up on [link to the Intel issue].

## А Windows? / Windows?

**RU.** В планах на вторую волну, работа не начата. Ядро специально отделено от macOS: оно получает нажатие и возвращает действие, так что для Windows нужен новый слой ввода (низкоуровневый хук клавиатуры, инжект, переключение раскладки). Если вы писали такое под Windows и хотите помочь, напишите в issues.

**EN.** Planned for a second wave, not started. The core has no OS dependencies, so a Windows port needs a new input layer (low-level keyboard hook, injection, layout switching). If you have written that kind of code on Windows, I'd like to hear from you.

## А другие языки? Украинский? / Other languages?

**RU.** Пока только русская и английская раскладки (варианты ABC, US, «Русская», «Русская ПК» поддерживаются). Другие языки в планах. Для каждого нужны частотный словарь, триграммы, eval-срез и человек, который проверит результат. Помощь носителей очень нужна.

**EN.** Russian and English only for now. More languages are planned; each needs a frequency dictionary, a trigram model, an eval slice and a native speaker to check results. Help is welcome.

## Чем это лучше Punto Switcher? / Why not just use Punto Switcher?

**RU.** Если Punto вас устраивает, пользуйтесь им. Отличия Tab Switcher: открытый код; обучение на ваших отменах и ручных исправлениях, которое видно и выключается; импорт и экспорт исключений, автозамен и выученных слов в TXT и CSV (в Punto Switcher для Mac этого нет); исправление посреди слова, когда раскладка явно неверная; нативное приложение для Apple Silicon. Punto Switcher является товарным знаком своего владельца, Tab Switcher с ним не связан.

**EN.** If Punto Switcher works for you, keep using it. Differences: open source; on-device learning from your undos and manual conversions, visible and switchable off; import/export of exceptions, autoreplace and learned words as TXT/CSV (the Mac version of Punto Switcher doesn't have this); mid-word fixing when the layout is clearly wrong; native Apple Silicon build. Punto Switcher is a trademark of its owner; Tab Switcher is not affiliated with it.

## Как точно он работает? Откуда 98%? / How accurate is it?

**RU.** Это результат теста на сгенерированном наборе из 3 106 слов (`cargo test --release -p tabswitcher-core --test eval`): ложных переключений ноль, нужные срабатывают в 98% случаев. Слабое место: редкие слова вне словаря, там около 93%. На живом тексте цифры будут другими. Пришлите слово, на котором он ошибся, и приложение, где это было: оно попадёт в тестовый набор.

**EN.** It is the result of the eval test on a generated set of 3,106 words: no false switches, 98% of the words that should be switched are. Rare words outside the dictionary are the weak spot, at about 93%. Real text will differ. Send me words it got wrong, and the app, and I'll add them to the test set.

## Куда попадают выученные слова? / Where do learned words go?

**RU.** В `~/Library/Application Support/TABswitcher/learned.csv` на вашем Mac, обычный CSV `word,lang,count`. Никуда не отправляются. Вкладка «Обучение»: посмотреть, удалить, выгрузить, выключить обучение.

**EN.** To `~/Library/Application Support/TABswitcher/learned.csv` on your Mac, a plain `word,lang,count` CSV. Never sent anywhere. The Learning tab lets you view, delete, export, or turn learning off.

## В каком-то приложении работает криво / It misbehaves in app X

**RU.** Спасибо, пришлите в issues: название и версию приложения, версию macOS, раскладки, слово и что произошло. Известно, что Electron- и Java-приложения иногда теряют быстрые синтетические нажатия. Пока можно добавить приложение в исключения в настройках.

**EN.** Please open an issue with the app name and version, macOS version, layouts, the word, and what happened. Electron and Java apps sometimes drop fast synthetic keystrokes. Meanwhile you can exclude the app in Settings.

## Как удалить? / How do I uninstall?

**RU.** Завершите Tab Switcher из меню в строке меню и перенесите приложение из «Программ» в Корзину. Чтобы удалить данные, сотрите `~/Library/Application Support/TABswitcher/` и уберите программу из списков «Мониторинг ввода» и «Универсальный доступ» в Системных настройках. Через Homebrew: `brew uninstall --zap --cask tab-switcher`.

**EN.** Quit it from the menu bar menu and move the app to the Trash. To remove data, delete `~/Library/Application Support/TABswitcher/` and remove the app from Input Monitoring and Accessibility in System Settings. With Homebrew: `brew uninstall --zap --cask tab-switcher`.

## Лицензия? Можно использовать в коммерческом проекте? / License?

**RU.** Код под MIT: можно использовать, менять и распространять, в том числе коммерчески, сохраняя уведомление об авторских правах. Словарные данные в `assets/models/` построены на списках FrequencyWords (Hermit Dave, OpenSubtitles) и распространяются под CC BY-SA 4.0: при распространении нужны атрибуция и та же лицензия для производных данных.

**EN.** Code is MIT. The dictionary data in `assets/models/` is derived from FrequencyWords (Hermit Dave, OpenSubtitles data) and licensed CC BY-SA 4.0, which requires attribution and share-alike for derived data.

## Почему не нотаризовано? / Why isn't it notarized?

**RU.** [Только если релиз без Developer ID.] Нотаризация требует платного аккаунта Apple Developer. Пока его нет, первый запуск через правый клик → «Открыть». Сборку можно проверить по `.sha256` из релиза или собрать из исходников.

**EN.** [Only if the release is unsigned.] Notarization needs a paid Apple Developer account. Until then, open it the first time with right-click > Open. You can verify the DMG against the `.sha256` in the release, or build from source.

## Кто вы и будете ли поддерживать? / Will this be maintained?

**RU.** [Ответьте сами, честно: сколько времени готовы уделять, как принимаете PR.]

**EN.** [Answer yourself, honestly.]
