<!-- SPDX-License-Identifier: CC-BY-4.0 -->
<!-- Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio) -->
# OSATURA

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · **Български** · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

**Languages:** [English](https://github.com/chiuta/osatura/blob/main/README.md) · [Română](https://github.com/chiuta/osatura/blob/main/README.ro.md) · [Français](https://github.com/chiuta/osatura/blob/main/README.fr.md) · [Italiano](https://github.com/chiuta/osatura/blob/main/README.it.md) · [Español](https://github.com/chiuta/osatura/blob/main/README.es.md) · [Português](https://github.com/chiuta/osatura/blob/main/README.pt.md) · [Deutsch](https://github.com/chiuta/osatura/blob/main/README.de.md) · [Magyar](https://github.com/chiuta/osatura/blob/main/README.hu.md)

**Двигател за 2D векторен ригинг и анимация на Rust: кости, IK, скининг, деформатори, среда за изпълнение на автомати със състояния, инструменти за командния ред, студио в браузъра и вграждаеми библиотеки, всичко в едно работно пространство.**

![Персонаж в страничен изглед с глава, ухо, опашка, торс, ръце с пръсти, крака и стъпала, който върви на място по земя, която се плъзга назад; истинският изход на osatura export върху вградения демонстрационен проект](docs/img/walk.gif)

*Какво създава: вграденият вървящ човек, експортиран с `osatura demo-person` и `osatura export` (целият проект е един JSON файл). Опитайте за две минути: [docs/GETTING_STARTED.md](docs/GETTING_STARTED.md).*

**[Политика за подписване на кода](CODE_SIGNING_POLICY.md)** · [Поверителност](PRIVACY.md) · [Изтегляне](#download)

## Резюме и философия

OSATURA ви позволява да изградите персонаж или сцена от векторни форми и изображения, да ги оборудвате с кости и ограничения (ригинг), да ги анимирате с ключове, клипове и физика и да ги изпратите като GIF, видео, Lottie, glTF, самостоятелен HTML плейър или интерактивна среда за изпълнение. Състои се от малки детерминистични части: един и същ проект и едно и също начално число (seed) дават едни и същи пиксели, всеки инструмент чете и пише документиран JSON проект, а всяка команда работи от терминал, така че анимацията може да се скриптира, преглежда, сравнява и тества като изходен код.

Принципи, които оформят проекта:

* **Независима имплементация.** Написана по публични спецификации, статии и учебникарска математика. Списъците с функции на конкурентите са използвани само за *обхват*; не е копиран чужд изходен код, а проектът нито чете, нито пише някакъв собствен (проприетарен) формат. Това не е строг процес на „чиста стая“ (clean-room) (вижте [CLEANROOM.md](CLEANROOM.md), включително разкриването на проучването) и не е свързан с Moho или друг търговски продукт, не е произлязъл от него и не е съвместим с него. Кодът е написан до голяма степен с AI модел.
* **Честен статус.** Всяка функция е описана заедно с това, което *не* прави ([docs/LIMITATIONS.md](docs/LIMITATIONS.md), [ROADMAP.md](ROADMAP.md) раздел 9).
* **Безопасно по подразбиране.** Без паники при вход, проверки за крайни стойности, ограничения на ресурсите, атомарни записи, пътища до ресурси, ограничени до папката на проекта ([docs/SECURITY.md](docs/SECURITY.md)).
* **Първо отворени формати.** OpenRaster, OCA, SVG, Lottie, glTF, APNG, WebM, EXR; по дизайн без собствени файлови формати.
* **Малък отпечатък на зависимостите** с лицензна политика, проверявана от тестове и `cargo deny`.

## Статус

*Име: проектът се казваше ARMATURA до 24 окт 2026 г. и беше преименуван на OSATURA след търсене за търговски марки ([docs/LIMITATIONS.md](docs/LIMITATIONS.md) L-78). Хранилището и адресът на сайта също бяха преименувани (старите връзки към хранилището пренасочват).*

> **Алфа. Последно публикувано предварително издание: `v0.1.0-alpha.5`.** Изпълнимите файлове за Windows x86-64, macOS arm64 и Linux x86-64 и модулът WebAssembly се изграждат от GitHub Actions и се прикачват към *чернова* на предварително издание на <https://github.com/chiuta/osatura/releases> (черновата е видима само за собственика, докато не бъде публикувана на ръка). Всички crate-ове все още са във версия `0.1.0`; „v0.5 / v0.6 / v0.7“ са *нива на функции* в историята, а не номера на издания ([CHANGELOG.md](CHANGELOG.md)).
>
> | Проверено | Непроверено |
> |---|---|
> | **Локално (Linux x86-64, 24 окт 2026 г.):** преминават 1343 теста на `cargo test --workspace --exclude osatura-gpu --exclude osatura-gui` плюс 19 doc-теста (GPU crate-ът изисква адаптер, а crate-ът на прозореца изисква десктоп; преди това броят, включително GPU crate-а, беше 1368). **В GitHub Actions (24 окт 2026 г., toolchain 1.97.0):** наборът от тестове и `clippy -D warnings` преминават на Linux, macOS (arm64) и Windows; `cargo deny` и `reuse lint` преминават; модулът WebAssembly се изгражда за `wasm32-unknown-unknown`, а тестът на обвивката преминава срещу истинския модул под Node 20; изпълнимите файлове на изданието преминават бърз тест (smoke test: `--version`, `demo`, `check`, `render`), а `osatura-studio --selftest` работи на Windows и macOS. Пет бързи теста на студиото в headless Chromium преминават локално (CI не ги изпълнява); CLI, фасадата на Rust и C ABI (също под ASan/UBSan) бяха изпълнени с примерите от документацията | **Никой човек не е използвал изпълнимите файлове на истински десктоп с Windows или macOS**: стартерът с двойно щракване за Windows и прозоречното приложение `osatura-studio` (WebView2 / WKWebView) са само компилирани и самотествани в CI; изпълнимите файлове **не са подписани с код** (SmartScreen „Unknown publisher“, macOS Gatekeeper); изпълнимият файл за Linux е изграден само на Ubuntu runner; **модулът WebAssembly е стартиран само в headless Chromium** (Firefox и Safari не са опитвани; около 73 ms на кадър 640x480 без GPU); студиото никога не е използвано от човек в производство, нито в браузър, различен от Chromium; никога не са използвани истински GPU (само софтуерен адаптер), уеб камера, фотография или файл със заснемане на движение; няма одит на сигурността, преглед от юрист или патентно търсене |
>
> Прочетете [docs/LIMITATIONS.md](docs/LIMITATIONS.md) (78 номерирани ограничения със степен на сериозност и заобиколно решение), преди да разчитате на каквото и да е.

## Демо на живо и примери за анимация

* **Демо на живо (в браузъра, хоствано): планирано.** Днес няма хоствано демо и уеб адрес, към който да се посочи. Дотогава можете да изпробвате студиото локално (`osatura studio demo.json --port 8080`, вижте Бърз старт) или, когато има издание, с архива `osatura-web.tar.gz`; демонстрационната страница на WebAssembly досега е зареждана само в headless Chromium без файла `.wasm` ([docs/WASM.md](docs/WASM.md)), затова не очаквайте проверено изобразяване в браузъра.
* **Примери за анимация, които съществуват в това хранилище** (проверени в списъка с файлове, не са изобразени отново при този преглед):
  * [`docs/img/walk.gif`](docs/img/walk.gif): вграденият вървящ човек, истински изход на `osatura export` (изображението в горната част на тази страница); [`docs/img/walk-cycle.png`](docs/img/walk-cycle.png): същият цикъл като лист.
  * [`docs/examples/pip.svg`](docs/examples/pip.svg) и [`docs/examples/pip-rig.rhai`](docs/examples/pip-rig.rhai): рисунка и скрипт, който я оборудва с кости и ѝ дава цикъл на ходене, използвани стъпка по стъпка в [docs/TUTORIAL_SVG.md](docs/TUTORIAL_SVG.md) (резултат: [`docs/img/tutorial-svg-walk.png`](docs/img/tutorial-svg-walk.png)).
  * `osatura demo` (демо на риг, 48 кадъра) и `osatura demo-fx` (течност, булеви операции, частици) генерират проектни файлове, които можете сами да изобразите и експортирате.
  * Още анимирани примери: още не са добавени (планирано).

## Зрялост: откъде да започнете

OSATURA има много повече функции, отколкото един човек може да валидира. Тази таблица показва къде авторът влага усилия първо. **Това е намерение, не гаранция за качество: никой аниматор освен автора все още не е използвал нищо от нея** ([docs/LIMITATIONS.md](docs/LIMITATIONS.md)).

| Ниво | Какво | Какво означава |
|---|---|---|
| Ядро | Формат на проекта, кости, IK, скининг, ключове и изглаждане (easing), изобразяване, експорт в GIF, PNG, SVG, Lottie и HTML, командният ред `osatura`, основите на студиото | Поправя се първо, покрито с най-много тестове, започнете оттук ([урок](docs/TUTORIAL_SVG.md)) |
| Поддържано | Деформатори, физика, автомати със състояния, внос от SVG и OpenRaster, C библиотеката, модулът WebAssembly | Работи в тестове; по-малко очи са го видели |
| Експериментално | Пренасочване на мокап (retargeting), синхронизация на устните и реч, откриване на лица, жив вход, съвместна работа, контрол на версиите, експорт с целеви размер, ниво на детайлност, GPU изобразяване | Очаквайте груби ръбове и промени; още не градете върху него |

## Изтегляне

Предварително изградените архиви, след като собственикът публикува черновата на изданието, са на [страницата с издания](https://github.com/chiuta/osatura/releases) на проекта. **[Политика за подписване на кода](CODE_SIGNING_POLICY.md)** · [Поверителност](PRIVACY.md) (програмите не изпращат нищо по мрежата, освен ако не го поискате) · [Деинсталиране](docs/UNINSTALL.md) · [Проверка на изтеглен файл](docs/VERIFY_DOWNLOADS.md)

| Архив | Съдържание |
|---|---|
| `osatura-windows-x86_64.zip` | `osatura.exe` (команден ред + сървър на студиото), `osatura-studio.exe` (прозоречно приложение), C библиотека и заглавен файл, лицензи, известия на трети страни |
| `osatura-macos-arm64.tar.gz` | `osatura`, `osatura-studio` (само Apple-silicon), C библиотека и заглавен файл, лицензи, известия |
| `osatura-linux-x86_64.tar.gz` | `osatura`, C библиотека и заглавен файл, лицензи, известия (без прозоречно приложение: използвайте `osatura studio` и браузър); изисква glibc 2.35+ (Ubuntu 22.04+, Debian 12+, Fedora 36+) |
| `osatura-linux-x86_64-musl.tar.gz` | статичен `osatura` (musl libc, не са нужни системни библиотеки) за по-стари дистрибуции като RHEL/Rocky/Alma 8 и 9, Debian 10 и 11, Ubuntu 20.04; без C библиотека; около 5-50 % по-бавен от glibc изграждането. **Не е в alpha.4**: започва със следващото издание |
| `osatura-web.tar.gz` | `osatura_wasm.wasm`, `osatura.js`, демо `index.html` (стартирано само в headless Chromium, вижте [docs/WASM.md](docs/WASM.md)) |
| `SHA256SUMS.txt` | проверявайте всяко изтегляне спрямо него |
| `*.sigstore.json` | Sigstore подпис на всеки файл ([docs/VERIFY_DOWNLOADS.md](docs/VERIFY_DOWNLOADS.md)) |

* **Windows:** щракнете двукратно върху `osatura.exe`, за да създадете `Documents\OSATURA\first-rig.json` (демото с вървящия човек: глава с ухо, ръце с пръсти, стъпала с пръсти на краката) и да отворите студиото в браузъра, или щракнете двукратно върху `osatura-studio.exe` за собствен прозорец. И двете програми още не са подписани с Authenticode ([Политика за подписване на кода](CODE_SIGNING_POLICY.md)): в SmartScreen изберете *More info*, после *Run anyway*. Нищо не се инсталира: за да премахнете OSATURA, изтрийте папката и файловете, изброени в [docs/UNINSTALL.md](docs/UNINSTALL.md). Вижте [docs/GETTING_STARTED.md](docs/GETTING_STARTED.md).
* **macOS:** одобрете програмата в *System Settings > Privacy & Security* първия път.
* **Изходен код:** всеки архив назовава къмита, от който е изграден; частите под AGPL се предоставят с предложението за изходен код (`osatura --version`, `/source`).

## Функции по области

Подробности и точни опции: [docs/CLI_REFERENCE.md](docs/CLI_REFERENCE.md); кое е частично или липсва: [docs/LIMITATIONS.md](docs/LIMITATIONS.md).

* **Модел на чертане.** Векторни пътища, запълвания, щрихи (прекъснати, с променлива ширина), линейни и радиални градиенти, маски, режими на смесване, ефекти по слой (размазване, сянка, оцветяване, запълване), слоеве с изображения с деформация на мрежа, течни метабол-обекти (metaballs), полигонни булеви операции, детерминистични частици, мултипланова камера със запазени кадри, дълбочина на рязкост.
* **Ригинг.** Кости с права кинематика; двукостни, меки, разтягащи се и FABRIK IK; лимити, ограничения, пружини; скининг с инструменти за тегла; деформатори на решетка, гръбнак, морф, олюляване и клетка; трасиране на мрежа от алфа канала; опорни точки на деформация и лепило; драйвери (плъзгачи, джойстици, смяна на изглед); набори от скинове; авто-риг от имената на слоевете; изрязване на очите; контейнери за оформление и области за превъртане.
* **Анимация.** Ключове с Безие/стъпаловидно/пружинно/отскачащо изглаждане, изрази и управлявани канали, превключващи слоеве, дублиращи записи (takes) и многопластов стек от клипове, превръщане в цикъл и на място, заключване на стъпалото, магнити, следване на път, генератори на покой и припокриване, физика на верига/коса/плат, синхронизация на устните от аудио или транскрипт, движение на главата, съобразено с речта, пренасочване на BVH, жив вход (MIDI, мишка, геймпад, ориентири от уеб камера, които вие подавате), аудио записи с подрязване, заглъхване и смесване.
* **Среда за изпълнение.** Автомати със състояния с 1-D дървета за смесване, свързване на данни, физика на превъртане, ниво на детайлност с граница на грешката, пясъчник за скриптове Rhai, агентен (MCP) сървър върху операции с кръпки.
* **Изход.** SVG, PNG, PNG последователности и спрайт листове, GIF, APNG, MP4/WebM (през ffmpeg), самостоятелен HTML плейър, Lottie и dotLottie, двоичен glTF 2.0, OpenEXR/16-битов PNG, OCA; експорт с целеви размер (`export-fit`). Внос: SVG, OpenRaster, Lottie, BVH, PNG/GIF/APNG последователности.
* **Инструменти за качество.** `check`, `lint`, семантичен `diff`, фъзинг на пози с топлинни карти, анимационен CI с перцептивно сравнение и златни кадри ([docs/CI.md](docs/CI.md)), контрол на версиите със семантично сливане (`vcs`), проверки за безопасност при примигване и движение.
* **Студио.** Редактор в браузъра, обслужван от CLI: гизмота върху платното, времева линия, dope sheet и редактор на графики, насложения, палитра с команди и бързи клавиши, отмяна/повторение, редактиране от много потребители в реално време с по избор токен и постоянен лог ([docs/STUDIO.md](docs/STUDIO.md)).
* **Библиотеки.** Стабилна фасада на Rust ([docs/API.md](docs/API.md)), C ABI ([docs/C_ABI.md](docs/C_ABI.md)), модул WebAssembly и JavaScript обвивка (изградени и тествани под Node в CI, стартирани само в headless Chromium; [docs/WASM.md](docs/WASM.md)), по избор wgpu рендерер.

## Бърз старт

Изисквания: скорошен стабилен toolchain на Rust (или предварително изграден архив от раздела [Изтегляне](#download): пропуснете реда `cargo build` и използвайте разархивирания `osatura`). `ffmpeg` е нужен само за експорт в MP4/WebM и за аудио mp3/ogg; никога не се включва в пакета. Всяка команда по-долу е изпълнена за този README (debug изграждане, Linux). Release изгражданията (`cargo build --release`) са много по-бързи при изобразяване и се използват по същия начин с `target/release`.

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

`voice.wav` е всеки моно или стерео WAV файл, който предоставите. Студиото слуша само на `127.0.0.1` и отказва заявки за други имена на хостове; за да го споделите, първо прочетете [docs/SECURITY.md](docs/SECURITY.md).

Използване на библиотеките:

```sh
cargo build -p osatura-capi                      # target/debug/libosatura_capi.so and .a
gcc -std=c99 -o smoke osatura-capi/tests/smoke.c -Ltarget/debug -losatura_capi
LD_LIBRARY_PATH=target/debug ./smoke demo.json    # abi 1, 48 frames, 320x240, rc=0, checksum=...
```

Фасадата на Rust е `osatura_core::prelude` ([docs/API.md](docs/API.md)); още примери на C и Python има в [docs/C_ABI.md](docs/C_ABI.md).

Тестове (около 14 минути в debug изграждане на споделена машина; вижте [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md)):

```sh
cargo test --workspace
cargo test --doc -p osatura-core
cargo test -p osatura-cli --test spdx_audit
```

## Структура на хранилището

| Път | Съдържание | Лиценз |
|---|---|---|
| `osatura-core/` | двигател, формати, инструменти, стабилна фасада `api` | MPL-2.0 |
| `osatura-cli/` | изпълнимият файл `osatura`, студио и сървър за съвместна работа, end-to-end и бързи тестове | AGPL-3.0-or-later |
| `osatura-gui/` | `osatura-studio`, студиото в собствен прозорец (Windows и macOS; заглушка на Linux) | AGPL-3.0-or-later |
| `osatura-capi/` | C ABI (`osatura.h`, споделена и статична библиотека) | MPL-2.0 |
| `osatura-wasm/` | WebAssembly ABI, JavaScript обвивка, демо страница (изгражда се в CI) | MPL-2.0 |
| `osatura-gpu/` | по избор wgpu рендерер (не е член по подразбиране) | MPL-2.0 |
| `docs/` | документация (CC-BY-4.0) и генерирани файлове на трети страни | CC-BY-4.0 |
| `.github/workflows/` | CI (`ci.yml`) и изграждане на издания (`release.yml`) | MPL-2.0 |
| `scripts/` | `e2e.sh`, `licence-audit.sh` | MPL-2.0 |
| `LICENSES/`, `REUSE.toml`, `deny.toml` | текстове на лицензи, метаданни за лицензи, политика за зависимости | - |
| `ROADMAP.md`, `FEATURES.md`, `CLEANROOM.md`, `LICENSING.md`, `TRADEMARK.md`, `CONTRIBUTING.md`, `CHANGELOG.md` | проектни документи | CC-BY-4.0 |

## Карта на документацията

Започнете от [docs/INDEX.md](docs/INDEX.md) (всички документи, аудитории, пътища за четене).

| Страница | За |
|---|---|
| [docs/GETTING_STARTED.md](docs/GETTING_STARTED.md) | първи проект, изобразяване, експорт |
| [docs/CLI_REFERENCE.md](docs/CLI_REFERENCE.md) | всяка команда и опция |
| [docs/STUDIO.md](docs/STUDIO.md) | редакторът в браузъра |
| [docs/RIGGING_GUIDE.md](docs/RIGGING_GUIDE.md) | изграждане на ригове |
| [docs/ANIMATION_GUIDE.md](docs/ANIMATION_GUIDE.md) | анимиране, клипове, физика, аудио |
| [docs/PROJECT_FORMAT.md](docs/PROJECT_FORMAT.md) | JSON форматът на проекта |
| [docs/EXPORT_FORMATS.md](docs/EXPORT_FORMATS.md) | какво носи и какво отхвърля всеки формат |
| [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) | дизайн и модули |
| [docs/GLOSSARY.md](docs/GLOSSARY.md) | термини |
| [docs/FAQ.md](docs/FAQ.md) | чести въпроси |
| [docs/API.md](docs/API.md) | фасада на Rust 1.4 |
| [docs/C_ABI.md](docs/C_ABI.md) | C интерфейс |
| [docs/WASM.md](docs/WASM.md) | WebAssembly (изгражда се в CI, стартира се само в headless Chromium) |
| [docs/CI.md](docs/CI.md) | анимационен CI |
| [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md) | изграждане, тестване, конвенции, издание |
| [docs/SECURITY.md](docs/SECURITY.md) | модел на заплахите и заздравяване |
| [CODE_SIGNING_POLICY.md](CODE_SIGNING_POLICY.md) · [PRIVACY.md](PRIVACY.md) · [docs/UNINSTALL.md](docs/UNINSTALL.md) | политика за подписване на кода, поверителност, деинсталиране |
| [docs/LIMITATIONS.md](docs/LIMITATIONS.md) | известни ограничения |
| [docs/PATENT_NOTES.md](docs/PATENT_NOTES.md), [docs/THIRD_PARTY.md](docs/THIRD_PARTY.md), [docs/THIRD_PARTY_NOTICES.md](docs/THIRD_PARTY_NOTICES.md) | патенти, лицензи на зависимостите |
| [CHANGELOG.md](CHANGELOG.md), [ROADMAP.md](ROADMAP.md), [FEATURES.md](FEATURES.md) | история, план и подробен статус, матрица на функциите |
| [CLEANROOM.md](CLEANROOM.md), [LICENSING.md](LICENSING.md), [TRADEMARK.md](TRADEMARK.md), [CONTRIBUTING.md](CONTRIBUTING.md) | произход, лицензи, политика за името, правила за принос |

## Обобщение на лицензите

* **MPL-2.0** за библиотеките `osatura-core`, `osatura-capi`, `osatura-wasm`, `osatura-gpu` и за `scripts/`: можете да ги свързвате в собствена програма, отворена или затворена; промените в тези файлове трябва да се публикуват под MPL.
* **AGPL-3.0-or-later** за `osatura-cli` (командният ред и студиото) и `osatura-gui` (прозорецът около него). Ако го промените и позволите на други да взаимодействат с него по мрежа, раздел 13 изисква да им предложите своя изходен код: `osatura studio --source-url URL` публикува къде се намира; `/source` и `osatura --version` носят предложението.
* **CC-BY-4.0** за документацията и синтетичните ресурси (включително включения синтетичен модел за откриване на лица).
* **Вашите проекти и изобразявания остават ваши.**
* Името и логото не са обхванати от тези лицензи ([TRADEMARK.md](TRADEMARK.md)). Патентният статус не е оценяван ([docs/PATENT_NOTES.md](docs/PATENT_NOTES.md)). Търговски или двоен лиценз за внесен код не е възможен без лицензно споразумение с приносителите, а такова няма.
* Crate-ове на трети страни: 363 в инвентара от 24 окт 2026 г. (всички платформи и цели заедно, което включва crate-овете на прозоречното приложение само за Windows / macOS / Linux; даден изпълним файл съдържа подмножество), всички пермисивни, освен шест crate-а със слаб copyleft MPL-2.0: `smartstring` зад опционалната функция `scripting` и пет (`cssparser`, `cssparser-macros`, `dtoa-short`, `selectors`, `option-ext`), които може да включи само прозоречното приложение `osatura-gui` ([docs/THIRD_PARTY.md](docs/THIRD_PARTY.md)). ffmpeg никога не се включва в пакета.

Вижте [COPYRIGHT](COPYRIGHT), [LICENSES/](LICENSES/) и [LICENSING.md](LICENSING.md). Нищо от това не е правен съвет; прегледът от юрист все още предстои.

## Принос

Приносите са добре дошли под лиценза на частта, която променят. Прочетете [CONTRIBUTING.md](CONTRIBUTING.md) (всеки къмит изисква ред `Signed-off-by`, DCO 1.1), [CLEANROOM.md](CLEANROOM.md) (имплементирайте само от публични източници; не копирайте от собствен или несъвместимо лицензиран код) и [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md) (конвенции, контролен списък за нов модул, тестове). Добри първи приноси: поправка от [docs/LIMITATIONS.md](docs/LIMITATIONS.md), реално изпълнение на контролния списък за WebAssembly, тест на изпълнимите файлове за Windows / macOS на истински десктоп, бенчмарк на истински GPU.

Проблеми със сигурността: не отваряйте публичен issue; следвайте [docs/SECURITY.md](docs/SECURITY.md) раздел 10.

## Поддръжка

OSATURA се разработва от Alexandru-Ionuț Chiuță (Alexio). Ако ви е полезна, можете да подкрепите работата:

* Buy Me a Coffee: <https://buymeacoffee.com/echo.of.the.strings>
* Patreon: <https://patreon.com/c/alexio_tf>

Контакт с поддържащия (отпечатва се и от `osatura --version`): alexio@trom.tf.

## Благодарности

* На авторите на публичните статии и учебници, които алгоритмите следват, посочени по модули в [CLEANROOM.md](CLEANROOM.md) (математика на Безие и сплайни, обратна кинематика, линейно смесен скининг, координати на средната стойност, напасване на криви и други).
* На отворените спецификации, които OSATURA чете и пише: SVG, OpenRaster, OCA, Lottie/dotLottie, glTF, APNG, WebM, OpenEXR, BVH, PNG, GIF.
* На crate-овете на Rust, върху които е изградена, изброени с техните лицензи в [docs/THIRD_PARTY.md](docs/THIRD_PARTY.md), най-вече `tiny-skia`, `serde`, `png`, `zip`, `rhai` и `wgpu`.
* На всички, които подкрепят проекта чрез връзките по-горе.
