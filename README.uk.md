<!-- SPDX-License-Identifier: CC-BY-4.0 -->
<!-- Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio) -->
# OSATURA

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · **Українська** · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

**Languages:** [English](https://github.com/chiuta/osatura/blob/main/README.md) · [Română](https://github.com/chiuta/osatura/blob/main/README.ro.md) · [Français](https://github.com/chiuta/osatura/blob/main/README.fr.md) · [Italiano](https://github.com/chiuta/osatura/blob/main/README.it.md) · [Español](https://github.com/chiuta/osatura/blob/main/README.es.md) · [Português](https://github.com/chiuta/osatura/blob/main/README.pt.md) · [Deutsch](https://github.com/chiuta/osatura/blob/main/README.de.md) · [Magyar](https://github.com/chiuta/osatura/blob/main/README.hu.md)

**Рушій 2D-векторного ригінгу та анімації на Rust: кістки, IK, скінінг, деформатори, виконавче середовище скінченних автоматів, набір інструментів командного рядка, студія в браузері та вбудовувані бібліотеки в одному робочому просторі.**

![Персонаж у профіль із головою, вухом, хвостом, тулубом, руками з пальцями, ногами та стопами, що йде на місці по землі, яка прокручується повз; справжній результат osatura export на вбудованому демонстраційному проєкті](docs/img/walk.gif)

*Що він створює: вбудована ходяча людина, експортована за допомогою `osatura demo-person` та `osatura export` (увесь проєкт — один JSON-файл). Спробуйте за дві хвилини: [docs/GETTING_STARTED.md](docs/GETTING_STARTED.md).*

**[Політика підпису коду](CODE_SIGNING_POLICY.md)** · [Конфіденційність](PRIVACY.md) · [Завантаження](#download)

## Підсумок і філософія

OSATURA дає змогу створити персонажа або сцену з векторних форм і зображень, спорядити їх кістками та обмеженнями, анімувати ключами, кліпами та фізикою й вивести як GIF, відео, Lottie, glTF, самодостатній HTML-програвач або інтерактивне виконавче середовище. Він складається з невеликих детермінованих частин: той самий проєкт і те саме зерно дають ті самі пікселі, кожен інструмент читає й записує задокументований JSON-проєкт, а кожна команда працює з терміналу, тож анімацію можна писати скриптами, рецензувати, порівнювати та тестувати як вихідний код.

Принципи, що формують проєкт:

* **Незалежна реалізація.** Написана на основі публічних специфікацій, статей і підручникової математики. Переліки можливостей конкурентів вивчалися лише для визначення *обсягу*; жодного стороннього вихідного коду не копіювалося, а проєкт не читає й не записує жодного пропрієтарного формату. Це не суворий процес «чистої кімнати» (clean-room; див. [CLEANROOM.md](CLEANROOM.md), включно з розкриттям досліджень), і проєкт не пов'язаний із Moho чи будь-яким іншим комерційним продуктом, не походить від нього й не сумісний із ним. Код здебільшого написано за допомогою моделі ШІ.
* **Чесний стан.** Кожну можливість описано разом із тим, чого вона *не* робить ([docs/LIMITATIONS.md](docs/LIMITATIONS.md), [ROADMAP.md](ROADMAP.md) розділ 9).
* **Безпека за замовчуванням.** Жодних панік на вхідних даних, перевірки скінченності значень, обмеження ресурсів, атомарні записи, шляхи до ресурсів обмежені папкою проєкту ([docs/SECURITY.md](docs/SECURITY.md)).
* **Спершу відкриті формати.** OpenRaster, OCA, SVG, Lottie, glTF, APNG, WebM, EXR; жодних пропрієтарних файлових форматів за задумом.
* **Мінімум залежностей** із політикою ліцензій, яку перевіряють тести та `cargo deny`.

## Стан

*Назва: проєкт називався ARMATURA до 24 жовт. 2026 р. і був перейменований на OSATURA після пошуку торговельних марок ([docs/LIMITATIONS.md](docs/LIMITATIONS.md) L-78). Репозиторій і адресу сайту також перейменовано (старі посилання на репозиторій перенаправляються).*

> **Альфа. Остання опублікована попередня версія: `v0.1.0-alpha.5`.** Виконувані файли для Windows x86-64, macOS arm64 і Linux x86-64 та модуль WebAssembly збирає GitHub Actions і прикріплює до *чернетки* попереднього випуску на <https://github.com/chiuta/osatura/releases> (чернетку бачить лише власник, доки не опублікує її вручну). Усі крейти досі мають версію `0.1.0`; «v0.5 / v0.6 / v0.7» — це *рівні можливостей* в історії, а не номери випусків ([CHANGELOG.md](CHANGELOG.md)).
>
> | Перевірено | Не перевірено |
> |---|---|
> | **Локально (Linux x86-64, 24 жовт. 2026 р.):** 1343 тести `cargo test --workspace --exclude osatura-gpu --exclude osatura-gui` плюс 19 doc-тестів проходять (крейту GPU потрібен адаптер, а віконному крейту — робочий стіл; до цього кількість разом із крейтом GPU становила 1368). **На GitHub Actions (24 жовт. 2026 р., інструментарій 1.97.0):** набір тестів і `clippy -D warnings` проходять на Linux, macOS (arm64) і Windows; `cargo deny` і `reuse lint` проходять; модуль WebAssembly збирається для `wasm32-unknown-unknown`, а тест обгортки проходить на справжньому модулі під Node 20; випускні двійкові файли проходять димовий тест (`--version`, `demo`, `check`, `render`), а `osatura-studio --selftest` виконується на Windows і macOS. П'ять димових тестів студії в headless Chromium проходять локально (CI їх не запускає); CLI, фасад Rust і C ABI (також під ASan/UBSan) запускалися з прикладами з документації | **Жодна людина не користувалася виконуваними файлами на справжньому робочому столі Windows чи macOS**: подвійне клацання запуску у Windows і віконний застосунок `osatura-studio` (WebView2 / WKWebView) лише скомпільовано та самотестовано в CI; двійкові файли **не підписані кодом** (SmartScreen «Невідомий видавець», macOS Gatekeeper); двійковий файл для Linux зібрано лише на раннері Ubuntu; **модуль WebAssembly запускався лише в headless Chromium** (Firefox і Safari не пробували; близько 73 мс на кадр 640x480 без GPU); студією жодна людина не користувалася у виробництві, як і в браузері, відмінному від Chromium; жодного разу не використано справжній GPU (лише програмний адаптер), вебкамеру, фотографію чи файл захоплення руху; жодного аудиту безпеки, юридичної перевірки чи патентного пошуку |
>
> Прочитайте [docs/LIMITATIONS.md](docs/LIMITATIONS.md) (78 пронумерованих обмежень із серйозністю та обхідним шляхом), перш ніж на щось покладатися.

## Жива демонстрація та приклади анімації

* **Жива демонстрація (в браузері, на хостингу): планується.** Сьогодні хостингової демонстрації немає, і немає вебадреси, на яку можна послатися. Доти студію можна спробувати локально (`osatura studio demo.json --port 8080`, див. Швидкий старт) або, коли з'явиться випуск, з архівом `osatura-web.tar.gz`; демонстраційну сторінку WebAssembly дотепер завантажували лише в headless Chromium без файлу `.wasm` ([docs/WASM.md](docs/WASM.md)), тож не очікуйте перевіреного відтворення в браузері.
* **Приклади анімації, що існують у цьому репозиторії** (перевірено за переліком файлів, у цьому огляді не відтворювалися наново):
  * [`docs/img/walk.gif`](docs/img/walk.gif): вбудована ходяча людина, справжній результат `osatura export` (зображення на початку цієї сторінки); [`docs/img/walk-cycle.png`](docs/img/walk-cycle.png): той самий цикл у вигляді аркуша.
  * [`docs/examples/pip.svg`](docs/examples/pip.svg) і [`docs/examples/pip-rig.rhai`](docs/examples/pip-rig.rhai): малюнок і скрипт, який його споряджує та дає йому цикл ходьби, використані крок за кроком у [docs/TUTORIAL_SVG.md](docs/TUTORIAL_SVG.md) (результат: [`docs/img/tutorial-svg-walk.png`](docs/img/tutorial-svg-walk.png)).
  * `osatura demo` (демонстрація ригу, 48 кадрів) і `osatura demo-fx` (рідина, булеві операції, частинки) створюють файли проєктів, які ви можете відтворити та експортувати самі.
  * Інші анімовані приклади: ще не додано (планується).

## Зрілість: з чого почати

OSATURA має набагато більше можливостей, ніж одна людина здатна перевірити. Ця таблиця показує, куди автор спрямовує зусилля насамперед. **Це намір, а не гарантія якості: жоден аніматор, крім автора, ще нічим із цього не користувався** ([docs/LIMITATIONS.md](docs/LIMITATIONS.md)).

| Рівень | Що | Що це означає |
|---|---|---|
| Основа | Формат проєкту, кістки, IK, скінінг, ключі та пом'якшення, рендеринг, експорт у GIF, PNG, SVG, Lottie і HTML, командний рядок `osatura`, основи студії | Виправляється першою, покрита найбільшою кількістю тестів, почніть звідси ([посібник](docs/TUTORIAL_SVG.md)) |
| Підтримується | Деформатори, фізика, скінченні автомати, імпорт SVG і OpenRaster, бібліотека C, модуль WebAssembly | Працює в тестах; менше уваги |
| Експериментально | Ретаргетинг мокапу, синхронізація губ і мовлення, виявлення облич, живий ввід, співпраця, контроль версій, експорт із цільовим розміром, рівень деталізації, GPU-рендеринг | Очікуйте шорсткостей і змін; поки що не будуйте на цьому |

## Завантаження

Готові архіви, щойно власник опублікує чернетку випуску, розміщені на [сторінці випусків](https://github.com/chiuta/osatura/releases) проєкту. **[Політика підпису коду](CODE_SIGNING_POLICY.md)** · [Конфіденційність](PRIVACY.md) (програми нічого не надсилають мережею, доки ви їх про це не попросите) · [Видалення](docs/UNINSTALL.md) · [Перевірка завантаження](docs/VERIFY_DOWNLOADS.md)

| Архів | Вміст |
|---|---|
| `osatura-windows-x86_64.zip` | `osatura.exe` (командний рядок + сервер студії), `osatura-studio.exe` (віконний застосунок), бібліотека C і заголовок, ліцензії, сповіщення сторонніх |
| `osatura-macos-arm64.tar.gz` | `osatura`, `osatura-studio` (лише Apple silicon), бібліотека C і заголовок, ліцензії, сповіщення |
| `osatura-linux-x86_64.tar.gz` | `osatura`, бібліотека C і заголовок, ліцензії, сповіщення (без віконного застосунку: користуйтеся `osatura studio` і браузером); потрібна glibc 2.35+ (Ubuntu 22.04+, Debian 12+, Fedora 36+) |
| `osatura-linux-x86_64-musl.tar.gz` | статичний `osatura` (musl libc, системні бібліотеки не потрібні) для старіших дистрибутивів, як-от RHEL/Rocky/Alma 8 і 9, Debian 10 і 11, Ubuntu 20.04; без бібліотеки C; приблизно на 5–50 % повільніший за збірку glibc. **Немає в alpha.4**: з'явиться з наступним випуском |
| `osatura-web.tar.gz` | `osatura_wasm.wasm`, `osatura.js`, демонстраційний `index.html` (запускалися лише в headless Chromium, див. [docs/WASM.md](docs/WASM.md)) |
| `SHA256SUMS.txt` | звіряйте з ним кожне завантаження |
| `*.sigstore.json` | підпис Sigstore кожного файлу ([docs/VERIFY_DOWNLOADS.md](docs/VERIFY_DOWNLOADS.md)) |

* **Windows:** двічі клацніть `osatura.exe`, щоб створити `Documents\OSATURA\first-rig.json` (демонстрація ходячої людини: голова з вухом, руки з пальцями, стопи з пальцями ніг) і відкрити студію у браузері, або двічі клацніть `osatura-studio.exe`, щоб отримати власне вікно. Обидві програми поки не підписані Authenticode ([Політика підпису коду](CODE_SIGNING_POLICY.md)): у SmartScreen оберіть *Детальніше*, потім *Усе одно виконати*. Нічого не встановлюється: щоб видалити OSATURA, видаліть папку та файли, перелічені в [docs/UNINSTALL.md](docs/UNINSTALL.md). Див. [docs/GETTING_STARTED.md](docs/GETTING_STARTED.md).
* **macOS:** під час першого запуску схваліть програму в *Системні налаштування > Конфіденційність і безпека*.
* **Вихідний код:** кожен архів називає коміт, з якого його зібрано; частини під AGPL надаються разом із пропозицією вихідного коду (`osatura --version`, `/source`).

## Можливості за напрямами

Подробиці та точні параметри: [docs/CLI_REFERENCE.md](docs/CLI_REFERENCE.md); що часткове чи відсутнє: [docs/LIMITATIONS.md](docs/LIMITATIONS.md).

* **Модель малювання.** Векторні контури, заливки, обведення (штрихові, зі змінною шириною), лінійні та радіальні градієнти, маски, режими змішування, ефекти для кожного шару (розмиття, тінь, відтінок, заливка), шари зображень із сітковою деформацією, рідинні метаболи, булеві операції над багатокутниками, детерміновані частинки, мультипланова камера зі збереженими кадрами, глибина різкості.
* **Ригінг.** Кістки з прямою кінематикою; двокісткова, м'яка, розтяжна та FABRIK IK; обмеження, зв'язки, пружини; скінінг з інструментами ваг; деформатори lattice, spine, morph, wobble і cage; трасування сітки за альфа-каналом; опорні точки деформації та клей; драйвери (повзунки, джойстики, перемикання виду); набори скінів; авторигінг за назвами шарів; обрізання очей; контейнери розмітки та області прокрутки.
* **Анімація.** Ключі з пом'якшенням Безьє/ступінчастим/пружинним/відскоком, вирази та керовані канали, перемикані шари, дублі та багатошаровий стек кліпів, перетворення в цикл і на місці, фіксація стопи, магніти, рух по контуру, генератори спокою та перекриття, фізика ланцюгів/волосся/тканини, синхронізація губ за звуком або транскриптом, рух голови з урахуванням мовлення, ретаргетинг BVH, живий ввід (MIDI, миша, геймпад, орієнтири вебкамери, які ви надаєте), аудіодоріжки з обрізанням, згасанням і мікшуванням.
* **Виконавче середовище.** Скінченні автомати з одновимірними деревами змішування, зв'язування даних, фізика прокрутки, рівень деталізації з межею похибки, пісочниця скриптів Rhai, сервер агента (MCP) поверх операцій-латок.
* **Вивід.** SVG, PNG, послідовності PNG і спрайт-аркуші, GIF, APNG, MP4/WebM (через ffmpeg), самодостатній HTML-програвач, Lottie і dotLottie, двійковий glTF 2.0, OpenEXR/16-бітний PNG, OCA; експорт із цільовим розміром (`export-fit`). Імпорт: SVG, OpenRaster, Lottie, BVH, послідовності PNG/GIF/APNG.
* **Інструменти якості.** `check`, `lint`, семантичний `diff`, фазинг поз із тепловими картами, CI анімації з перцептивним порівнянням і еталонними кадрами ([docs/CI.md](docs/CI.md)), контроль версій із семантичним злиттям (`vcs`), перевірки безпеки щодо блимання та руху.
* **Студія.** Редактор у браузері, який надає CLI: гізмо на полотні, часова шкала, dope sheet і редактор графіків, накладки, палітра команд і гарячі клавіші, скасування/повтор, багатокористувацьке редагування в реальному часі з необов'язковим токеном і постійним журналом ([docs/STUDIO.md](docs/STUDIO.md)).
* **Бібліотеки.** Стабільний фасад Rust ([docs/API.md](docs/API.md)), C ABI ([docs/C_ABI.md](docs/C_ABI.md)), модуль WebAssembly і обгортка JavaScript (збираються й тестуються під Node у CI, запускалися лише в headless Chromium; [docs/WASM.md](docs/WASM.md)), необов'язковий рендерер wgpu.

## Швидкий старт

Вимоги: свіжий стабільний інструментарій Rust (або готовий архів з розділу [Завантаження](#download): пропустіть рядок `cargo build` і користуйтеся розпакованим `osatura`). `ffmpeg` потрібен лише для експорту MP4/WebM і для аудіо mp3/ogg; його ніколи не постачають у складі. Кожну команду нижче було запущено для цього README (налагоджувальна збірка, Linux). Випускні збірки (`cargo build --release`) значно швидші для рендерингу й використовуються так само з `target/release`.

```sh
cargo build -p osatura-cli                       # builds target/debug/osatura
export PATH="$PWD/target/debug:$PATH"             # so that `osatura` is found

osatura --version                                # version, licence, source offer, support links
osatura demo demo.json                           # write the built-in rig demo (640x480, 48 frames)
osatura check demo.json                          # validate: ok: 'OSATURA demo' 640x480 @ 24 fps, 48 frames, 6 bones...
osatura lint demo.json                           # static rig/animation checks: 0 finding(s), 0 error(s)
osatura render demo.json 12 frame12.png --bones  # one frame, with the skeleton overlay
osatura render demo.json 12 frame12.svg          # the same frame as vector output
osatura frames demo.json frames_out --png        # every frame as a PNG
osatura export demo.json demo.gif                # also .html (player), .json (Lottie), .lottie, .mp4 (ffmpeg)
osatura demo-fx fx.json                          # second demo: liquid, booleans, particles
osatura lipsync demo.json voice.wav mouth out.json   # mouth shapes from a WAV file (switch layer "mouth")
osatura studio demo.json --port 8080             # browser editor at http://127.0.0.1:8080
osatura ci init demo.json && osatura ci run     # animation CI: goldens + checks (about 40 s in a debug build)
```

`voice.wav` — це будь-який моно- або стереофайл WAV, який ви надаєте. Студія слухає лише `127.0.0.1` і відхиляє запити для інших імен хостів; щоб поділитися нею, спершу прочитайте [docs/SECURITY.md](docs/SECURITY.md).

Користування бібліотеками:

```sh
cargo build -p osatura-capi                      # target/debug/libosatura_capi.so and .a
gcc -std=c99 -o smoke osatura-capi/tests/smoke.c -Ltarget/debug -losatura_capi
LD_LIBRARY_PATH=target/debug ./smoke demo.json    # abi 1, 48 frames, 320x240, rc=0, checksum=...
```

Фасад Rust — це `osatura_core::prelude` ([docs/API.md](docs/API.md)); більше прикладів C і Python — у [docs/C_ABI.md](docs/C_ABI.md).

Тести (близько 14 хвилин у налагоджувальній збірці на спільній машині; див. [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md)):

```sh
cargo test --workspace
cargo test --doc -p osatura-core
cargo test -p osatura-cli --test spdx_audit
```

## Структура репозиторію

| Шлях | Вміст | Ліцензія |
|---|---|---|
| `osatura-core/` | рушій, формати, інструменти, стабільний фасад `api` | MPL-2.0 |
| `osatura-cli/` | двійковий файл `osatura`, сервер студії та співпраці, наскрізні та димові тести | AGPL-3.0-or-later |
| `osatura-gui/` | `osatura-studio`, студія у власному вікні (Windows і macOS; заглушка на Linux) | AGPL-3.0-or-later |
| `osatura-capi/` | C ABI (`osatura.h`, спільна та статична бібліотека) | MPL-2.0 |
| `osatura-wasm/` | ABI WebAssembly, обгортка JavaScript, демонстраційна сторінка (збирається в CI) | MPL-2.0 |
| `osatura-gpu/` | необов'язковий рендерер wgpu (не є учасником за замовчуванням) | MPL-2.0 |
| `docs/` | документація (CC-BY-4.0) і згенеровані файли сторонніх | CC-BY-4.0 |
| `.github/workflows/` | CI (`ci.yml`) і випускні збірки (`release.yml`) | MPL-2.0 |
| `scripts/` | `e2e.sh`, `licence-audit.sh` | MPL-2.0 |
| `LICENSES/`, `REUSE.toml`, `deny.toml` | тексти ліцензій, метадані ліцензій, політика залежностей | - |
| `ROADMAP.md`, `FEATURES.md`, `CLEANROOM.md`, `LICENSING.md`, `TRADEMARK.md`, `CONTRIBUTING.md`, `CHANGELOG.md` | документи проєкту | CC-BY-4.0 |

## Карта документації

Починайте з [docs/INDEX.md](docs/INDEX.md) (усі документи, аудиторії, маршрути читання).

| Сторінка | Для кого / чого |
|---|---|
| [docs/GETTING_STARTED.md](docs/GETTING_STARTED.md) | перший проєкт, рендеринг, експорт |
| [docs/CLI_REFERENCE.md](docs/CLI_REFERENCE.md) | кожна команда та параметр |
| [docs/STUDIO.md](docs/STUDIO.md) | редактор у браузері |
| [docs/RIGGING_GUIDE.md](docs/RIGGING_GUIDE.md) | створення ригів |
| [docs/ANIMATION_GUIDE.md](docs/ANIMATION_GUIDE.md) | анімація, кліпи, фізика, аудіо |
| [docs/PROJECT_FORMAT.md](docs/PROJECT_FORMAT.md) | формат проєкту JSON |
| [docs/EXPORT_FORMATS.md](docs/EXPORT_FORMATS.md) | що кожен формат зберігає та втрачає |
| [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) | проєктування та модулі |
| [docs/GLOSSARY.md](docs/GLOSSARY.md) | терміни |
| [docs/FAQ.md](docs/FAQ.md) | поширені запитання |
| [docs/API.md](docs/API.md) | фасад Rust 1.4 |
| [docs/C_ABI.md](docs/C_ABI.md) | інтерфейс C |
| [docs/WASM.md](docs/WASM.md) | WebAssembly (збирається в CI, запускався лише в headless Chromium) |
| [docs/CI.md](docs/CI.md) | CI анімації |
| [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md) | збірка, тестування, угоди, випуск |
| [docs/SECURITY.md](docs/SECURITY.md) | модель загроз і зміцнення захисту |
| [CODE_SIGNING_POLICY.md](CODE_SIGNING_POLICY.md) · [PRIVACY.md](PRIVACY.md) · [docs/UNINSTALL.md](docs/UNINSTALL.md) | політика підпису коду, конфіденційність, видалення |
| [docs/LIMITATIONS.md](docs/LIMITATIONS.md) | відомі обмеження |
| [docs/PATENT_NOTES.md](docs/PATENT_NOTES.md), [docs/THIRD_PARTY.md](docs/THIRD_PARTY.md), [docs/THIRD_PARTY_NOTICES.md](docs/THIRD_PARTY_NOTICES.md) | патенти, ліцензії залежностей |
| [CHANGELOG.md](CHANGELOG.md), [ROADMAP.md](ROADMAP.md), [FEATURES.md](FEATURES.md) | історія, план і докладний стан, матриця можливостей |
| [CLEANROOM.md](CLEANROOM.md), [LICENSING.md](LICENSING.md), [TRADEMARK.md](TRADEMARK.md), [CONTRIBUTING.md](CONTRIBUTING.md) | походження, ліцензії, політика щодо назви, правила внесків |

## Підсумок щодо ліцензій

* **MPL-2.0** для бібліотек `osatura-core`, `osatura-capi`, `osatura-wasm`, `osatura-gpu` і для `scripts/`: ви можете скомпонувати їх у власну програму, відкриту чи закриту; зміни в цих файлах слід публікувати за MPL.
* **AGPL-3.0-or-later** для `osatura-cli` (командний рядок і студія) та `osatura-gui` (вікно навколо неї). Якщо ви змінюєте її й дозволяєте іншим взаємодіяти з нею через мережу, розділ 13 вимагає запропонувати їм ваш вихідний код: `osatura studio --source-url URL` публікує, де він розміщений; `/source` і `osatura --version` містять пропозицію.
* **CC-BY-4.0** для документації та синтетичних ресурсів (включно із синтетичною моделлю виявлення облич).
* **Ваші проєкти та рендери залишаються вашими.**
* Назва й логотип не охоплені цими ліцензіями ([TRADEMARK.md](TRADEMARK.md)). Патентний статус не оцінювався ([docs/PATENT_NOTES.md](docs/PATENT_NOTES.md)). Комерційна чи подвійна ліцензія на внесений код неможлива без ліцензійної угоди учасника, а такої угоди немає.
* Сторонні крейти: 363 в інвентарі від 24 жовт. 2026 р. (усі платформи та цілі разом, що включає крейти віконного застосунку лише для Windows / macOS / Linux; конкретний двійковий файл містить підмножину), усі пермісивні, крім шести крейтів зі слабким копілефтом MPL-2.0: `smartstring` за необов'язковою функцією `scripting` і п'яти (`cssparser`, `cssparser-macros`, `dtoa-short`, `selectors`, `option-ext`), які може підтягнути лише віконний застосунок `osatura-gui` ([docs/THIRD_PARTY.md](docs/THIRD_PARTY.md)). ffmpeg ніколи не постачається у складі.

Див. [COPYRIGHT](COPYRIGHT), [LICENSES/](LICENSES/) і [LICENSING.md](LICENSING.md). Ніщо з цього не є юридичною порадою; юридична перевірка досі не проведена.

## Внески

Внески вітаються за ліцензією тієї частини, яку вони змінюють. Прочитайте [CONTRIBUTING.md](CONTRIBUTING.md) (кожен коміт потребує рядка `Signed-off-by`, DCO 1.1), [CLEANROOM.md](CLEANROOM.md) (реалізуйте лише з публічних джерел; не копіюйте з пропрієтарного чи несумісно ліцензованого коду) і [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md) (угоди, контрольний список для нового модуля, тести). Добрі перші внески: виправлення з [docs/LIMITATIONS.md](docs/LIMITATIONS.md), справжній прогін контрольного списку WebAssembly, тест виконуваних файлів Windows / macOS на справжньому робочому столі, бенчмарк на справжньому GPU.

Питання безпеки: не відкривайте публічну проблему; дотримуйтеся [docs/SECURITY.md](docs/SECURITY.md) розділу 10.

## Підтримка

OSATURA розробляє Александру-Іонуц Кіуце (Alexio). Якщо вона вам корисна, ви можете підтримати роботу:

* Buy Me a Coffee: <https://buymeacoffee.com/echo.of.the.strings>
* Patreon: <https://patreon.com/c/alexio_tf>

Контакт супровідника (його також виводить `osatura --version`): alexio@trom.tf.

## Подяки

* Авторам публічних статей і підручників, яким слідують алгоритми, названим по модулях у [CLEANROOM.md](CLEANROOM.md) (математика кривих Безьє та сплайнів, обернена кінематика, лінійно-змішаний скінінг, координати середнього значення, апроксимація кривих та інше).
* Відкритим специфікаціям, які OSATURA читає й записує: SVG, OpenRaster, OCA, Lottie/dotLottie, glTF, APNG, WebM, OpenEXR, BVH, PNG, GIF.
* Крейтам Rust, на яких він збудований, переліченим разом із ліцензіями в [docs/THIRD_PARTY.md](docs/THIRD_PARTY.md), зокрема `tiny-skia`, `serde`, `png`, `zip`, `rhai` і `wgpu`.
* Усім, хто підтримує проєкт через наведені вище посилання.
