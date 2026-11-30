<!-- SPDX-License-Identifier: CC-BY-4.0 -->
<!-- Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio) -->
# OSATURA

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · **Русский** · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

**Languages:** [English](https://github.com/chiuta/osatura/blob/main/README.md) · [Română](https://github.com/chiuta/osatura/blob/main/README.ro.md) · [Français](https://github.com/chiuta/osatura/blob/main/README.fr.md) · [Italiano](https://github.com/chiuta/osatura/blob/main/README.it.md) · [Español](https://github.com/chiuta/osatura/blob/main/README.es.md) · [Português](https://github.com/chiuta/osatura/blob/main/README.pt.md) · [Deutsch](https://github.com/chiuta/osatura/blob/main/README.de.md) · [Magyar](https://github.com/chiuta/osatura/blob/main/README.hu.md)

**Движок 2D-векторного риггинга и анимации на Rust: кости, IK, скиннинг, деформеры, среда выполнения конечных автоматов, набор инструментов командной строки, браузерная студия и встраиваемые библиотеки в одном рабочем пространстве.**

![Персонаж в профиль с головой, ухом, хвостом, туловищем, руками с пальцами, ногами и ступнями, идущий на месте по движущейся мимо земле; реальный результат osatura export на встроенном демонстрационном проекте](docs/img/walk.gif)

*Что получается: встроенный идущий человек, экспортированный командами `osatura demo-person` и `osatura export` (весь проект хранится в одном JSON-файле). Попробуйте за две минуты: [docs/GETTING_STARTED.md](docs/GETTING_STARTED.md).*

**[Политика подписи кода](CODE_SIGNING_POLICY.md)** · [Конфиденциальность](PRIVACY.md) · [Скачать](#download)

## Краткое описание и философия

OSATURA позволяет построить персонажа или сцену из векторных фигур и изображений, оснастить её костями и ограничениями, анимировать ключами, клипами и физикой и вывести в GIF, видео, Lottie, glTF, автономный HTML-проигрыватель или интерактивную среду выполнения. Он состоит из небольших детерминированных частей: один и тот же проект и одно и то же зерно (seed) дают одни и те же пиксели, каждый инструмент читает и записывает документированный JSON-проект, а каждая команда работает из терминала, поэтому анимацию можно писать скриптами, проверять, сравнивать (diff) и тестировать как исходный код.

Принципы, определяющие проект:

* **Независимая реализация.** Написан по открытым спецификациям, статьям и учебной математике. Списки возможностей конкурентов изучались только для определения *объёма*; чужой исходный код не копировался, а проект не читает и не записывает никакие проприетарные форматы. Это не строгий процесс «чистой комнаты» (clean-room) (см. [CLEANROOM.md](CLEANROOM.md), включая раскрытие сведений об исследовании), и проект не связан с Moho или любым другим коммерческим продуктом, не происходит от него и не совместим с ним. Код в значительной степени написан с помощью модели ИИ.
* **Честный статус.** Каждая возможность описана вместе с тем, чего она *не* делает ([docs/LIMITATIONS.md](docs/LIMITATIONS.md), [ROADMAP.md](ROADMAP.md) раздел 9).
* **Безопасность по умолчанию.** Никаких паник на входных данных, проверки конечности значений, ограничения ресурсов, атомарная запись, пути к ресурсам ограничены папкой проекта ([docs/SECURITY.md](docs/SECURITY.md)).
* **Сначала открытые форматы.** OpenRaster, OCA, SVG, Lottie, glTF, APNG, WebM, EXR; по замыслу никаких проприетарных форматов файлов.
* **Небольшой набор зависимостей** с политикой лицензий, проверяемой тестами и `cargo deny`.

## Статус

*Название: до 24 окт. 2026 г. проект назывался ARMATURA и был переименован в OSATURA после проверки товарных знаков ([docs/LIMITATIONS.md](docs/LIMITATIONS.md) L-78). Репозиторий и адрес сайта тоже переименованы (старые ссылки на репозиторий перенаправляются).*

> **Альфа. Последний опубликованный предварительный выпуск: `v0.1.0-alpha.5`.** Исполняемые файлы для Windows x86-64, macOS arm64 и Linux x86-64 и модуль WebAssembly собираются в GitHub Actions и прикладываются к *черновику* предварительного выпуска на <https://github.com/chiuta/osatura/releases> (черновик виден только владельцу, пока тот не опубликует его вручную). Все крейты по-прежнему имеют версию `0.1.0`; «v0.5 / v0.6 / v0.7» в истории — это *уровни возможностей*, а не номера выпусков ([CHANGELOG.md](CHANGELOG.md)).
>
> | Проверено | Не проверено |
> |---|---|
> | **Локально (Linux x86-64, 24 окт. 2026 г.):** проходят 1343 теста `cargo test --workspace --exclude osatura-gpu --exclude osatura-gui` и 19 doc-тестов (для GPU-крейта нужен адаптер, для оконного крейта — рабочий стол; до этого число тестов вместе с GPU-крейтом было 1368). **В GitHub Actions (24 окт. 2026 г., набор инструментов 1.97.0):** набор тестов и `clippy -D warnings` проходят в Linux, macOS (arm64) и Windows; проходят `cargo deny` и `reuse lint`; модуль WebAssembly собирается для `wasm32-unknown-unknown`, а тест обёртки проходит на настоящем модуле под Node 20; релизные бинарные файлы проходят дымовой тест (`--version`, `demo`, `check`, `render`), а `osatura-studio --selftest` работает в Windows и macOS. Пять дымовых тестов студии в безголовом Chromium проходят локально (CI их не запускает); CLI, фасад Rust и C ABI (в том числе под ASan/UBSan) запускались на примерах из документации | **Ни один человек не использовал исполняемые файлы на настоящем рабочем столе Windows или macOS**: запускатель Windows по двойному щелчку и оконное приложение `osatura-studio` (WebView2 / WKWebView) только компилировались и проходили самопроверку в CI; бинарные файлы **не подписаны** (SmartScreen «Неизвестный издатель», macOS Gatekeeper); бинарный файл для Linux собирался только на раннере Ubuntu; **модуль WebAssembly запускался только в безголовом Chromium** (Firefox и Safari не пробовались; около 73 мс на кадр 640x480 без GPU); студией ни один человек не пользовался в работе и ни в одном браузере, кроме Chromium; ни разу не использовались настоящий GPU (только программный адаптер), веб-камера, фотография или файл захвата движения; нет ни аудита безопасности, ни проверки юристом, ни патентного поиска |
>
> Прочитайте [docs/LIMITATIONS.md](docs/LIMITATIONS.md) (78 пронумерованных ограничений с указанием серьёзности и обходного пути), прежде чем на что-либо полагаться.

## Живая демонстрация и примеры анимации

* **Живая демонстрация (в браузере, на хостинге): запланирована.** Сегодня размещённой демонстрации и веб-адреса, на который можно указать, нет. До тех пор студию можно попробовать локально (`osatura studio demo.json --port 8080`, см. «Быстрый старт») или, когда появится выпуск, с помощью архива `osatura-web.tar.gz`; демонстрационная страница WebAssembly пока загружалась только в безголовом Chromium без файла `.wasm` ([docs/WASM.md](docs/WASM.md)), поэтому не ждите проверенной отрисовки в браузере.
* **Примеры анимации, имеющиеся в этом репозитории** (проверены по списку файлов, в ходе этой проверки заново не отрисовывались):
  * [`docs/img/walk.gif`](docs/img/walk.gif): встроенный идущий человек, реальный результат `osatura export` (изображение в начале этой страницы); [`docs/img/walk-cycle.png`](docs/img/walk-cycle.png): тот же цикл в виде листа.
  * [`docs/examples/pip.svg`](docs/examples/pip.svg) и [`docs/examples/pip-rig.rhai`](docs/examples/pip-rig.rhai): рисунок и скрипт, который оснащает его скелетом и задаёт ему цикл ходьбы; используются шаг за шагом в [docs/TUTORIAL_SVG.md](docs/TUTORIAL_SVG.md) (результат: [`docs/img/tutorial-svg-walk.png`](docs/img/tutorial-svg-walk.png)).
  * `osatura demo` (демонстрация рига, 48 кадров) и `osatura demo-fx` (жидкость, булевы операции, частицы) создают файлы проектов, которые вы можете отрисовать и экспортировать сами.
  * Другие анимированные примеры: пока не добавлены (запланированы).

## Зрелость: с чего начать

В OSATURA гораздо больше возможностей, чем один человек способен проверить. Эта таблица показывает, на что автор направляет усилия в первую очередь. **Это намерение, а не гарантия качества: никто, кроме автора, пока не пользовался ничем из этого** ([docs/LIMITATIONS.md](docs/LIMITATIONS.md)).

| Уровень | Что | Что это значит |
|---|---|---|
| Ядро | Формат проекта, кости, IK, скиннинг, ключи и сглаживание (easing), рендеринг, экспорт в GIF, PNG, SVG, Lottie и HTML, командная строка `osatura`, основы студии | Исправляется первым, покрыто наибольшим числом тестов, начинайте отсюда ([учебник](docs/TUTORIAL_SVG.md)) |
| Поддерживается | Деформеры, физика, конечные автоматы, импорт SVG и OpenRaster, библиотека на C, модуль WebAssembly | Работает в тестах; за ним следит меньше глаз |
| Экспериментально | Ретаргетинг мокапа, липсинк и речь, обнаружение лиц, живой ввод, совместная работа, контроль версий, экспорт под целевой размер, уровень детализации, рендеринг на GPU | Ожидайте шероховатостей и изменений; пока не стройте на этом |

## Скачать

Готовые архивы, после того как владелец опубликует черновик выпуска, находятся на [странице выпусков](https://github.com/chiuta/osatura/releases) проекта. **[Политика подписи кода](CODE_SIGNING_POLICY.md)** · [Конфиденциальность](PRIVACY.md) (программы ничего не отправляют по сети, пока вы сами об этом не попросите) · [Удаление](docs/UNINSTALL.md) · [Проверка загрузки](docs/VERIFY_DOWNLOADS.md)

| Архив | Содержимое |
|---|---|
| `osatura-windows-x86_64.zip` | `osatura.exe` (командная строка + сервер студии), `osatura-studio.exe` (оконное приложение), библиотека на C и заголовок, лицензии, уведомления о сторонних компонентах |
| `osatura-macos-arm64.tar.gz` | `osatura`, `osatura-studio` (только Apple silicon), библиотека на C и заголовок, лицензии, уведомления |
| `osatura-linux-x86_64.tar.gz` | `osatura`, библиотека на C и заголовок, лицензии, уведомления (оконного приложения нет: используйте `osatura studio` и браузер); требуется glibc 2.35+ (Ubuntu 22.04+, Debian 12+, Fedora 36+) |
| `osatura-linux-x86_64-musl.tar.gz` | статический `osatura` (musl libc, системные библиотеки не нужны) для более старых дистрибутивов, таких как RHEL/Rocky/Alma 8 и 9, Debian 10 и 11, Ubuntu 20.04; без библиотеки на C; примерно на 5-50 % медленнее сборки с glibc. **Отсутствует в alpha.4**: появится со следующим выпуском |
| `osatura-web.tar.gz` | `osatura_wasm.wasm`, `osatura.js`, демонстрационный `index.html` (запускался только в безголовом Chromium, см. [docs/WASM.md](docs/WASM.md)) |
| `SHA256SUMS.txt` | сверяйте с ним каждую загрузку |
| `*.sigstore.json` | подпись Sigstore для каждого файла ([docs/VERIFY_DOWNLOADS.md](docs/VERIFY_DOWNLOADS.md)) |

* **Windows:** дважды щёлкните `osatura.exe`, чтобы создать `Documents\OSATURA\first-rig.json` (демонстрация с идущим человеком: голова с ухом, кисти с пальцами, ступни с пальцами ног) и открыть студию в браузере, или дважды щёлкните `osatura-studio.exe`, чтобы получить отдельное окно. Обе программы пока не подписаны Authenticode ([Политика подписи кода](CODE_SIGNING_POLICY.md)): в SmartScreen выберите *Подробнее*, затем *Выполнить в любом случае*. Ничего не устанавливается: чтобы удалить OSATURA, удалите папку и файлы, перечисленные в [docs/UNINSTALL.md](docs/UNINSTALL.md). См. [docs/GETTING_STARTED.md](docs/GETTING_STARTED.md).
* **macOS:** при первом запуске подтвердите программу в *Системные настройки > Конфиденциальность и безопасность*.
* **Исходный код:** каждый архив указывает коммит, из которого он собран; части под AGPL поставляются вместе с предложением исходного кода (`osatura --version`, `/source`).

## Возможности по областям

Подробности и точные параметры: [docs/CLI_REFERENCE.md](docs/CLI_REFERENCE.md); что реализовано частично или отсутствует: [docs/LIMITATIONS.md](docs/LIMITATIONS.md).

* **Модель рисования.** Векторные контуры, заливки, обводки (штриховые, переменной ширины), линейные и радиальные градиенты, маски, режимы наложения, эффекты на уровне слоя (размытие, тень, тонирование, заливка), слои изображений с деформацией сетки (mesh warp), жидкие метасферы (metaballs), булевы операции над многоугольниками, детерминированные частицы, мультиплановая камера с сохранёнными планами, глубина резкости.
* **Риггинг.** Кости с прямой кинематикой; IK на двух костях, мягкая, растягивающаяся и FABRIK; пределы, ограничения, пружины; скиннинг с инструментами весов; деформеры решётка (lattice), позвоночник, морф, покачивание (wobble) и клетка (cage); трассировка сетки по альфа-каналу; точки опоры деформации и склейка; драйверы (ползунки, джойстики, смена вида); наборы скинов; авториг по именам слоёв; обрезка глаз; контейнеры раскладки и области прокрутки.
* **Анимация.** Ключи со сглаживанием Безье/ступенчатым/пружинным/отскоком, выражения и управляемые каналы, переключаемые слои, дубли (takes) и многослойный стек клипов, преобразование в цикл и «на месте», фиксация стопы, магниты, движение по траектории, генераторы покоя (idle) и перекрытия (overlap), физика цепей/волос/ткани, липсинк по аудио или стенограмме, движения головы с учётом речи, ретаргетинг BVH, живой ввод (MIDI, мышь, геймпад, ориентиры веб-камеры, которые вы предоставляете), звуковые дорожки с обрезкой, затуханием и микшированием.
* **Среда выполнения.** Конечные автоматы с одномерными деревьями смешивания, привязка данных, физика прокрутки, уровень детализации с границей ошибки, песочница сценариев Rhai, сервер агента (MCP) поверх операций-патчей.
* **Вывод.** SVG, PNG, последовательности PNG и спрайт-листы, GIF, APNG, MP4/WebM (через ffmpeg), автономный HTML-проигрыватель, Lottie и dotLottie, двоичный glTF 2.0, OpenEXR/16-битный PNG, OCA; экспорт под целевой размер (`export-fit`). Импорт: SVG, OpenRaster, Lottie, BVH, последовательности PNG/GIF/APNG.
* **Инструменты качества.** `check`, `lint`, семантический `diff`, фаззинг поз с тепловыми картами, анимационный CI с перцептивным сравнением и эталонными кадрами (golden) ([docs/CI.md](docs/CI.md)), контроль версий с семантическим слиянием (`vcs`), проверки безопасности на мигание и движение.
* **Студия.** Браузерный редактор, обслуживаемый CLI: манипуляторы (gizmo) на холсте, временная шкала, лист экспозиции (dope sheet) и редактор графиков, наложения, палитра команд и сочетания клавиш, отмена/повтор, совместное редактирование в реальном времени с необязательным токеном и постоянным журналом ([docs/STUDIO.md](docs/STUDIO.md)).
* **Библиотеки.** Стабильный фасад Rust ([docs/API.md](docs/API.md)), C ABI ([docs/C_ABI.md](docs/C_ABI.md)), модуль WebAssembly и обёртка на JavaScript (собираются и тестируются под Node в CI, запускались только в безголовом Chromium; [docs/WASM.md](docs/WASM.md)), необязательный рендерер на wgpu.

## Быстрый старт

Требования: свежий стабильный набор инструментов Rust (или готовый архив из раздела [Скачать](#download): пропустите строку `cargo build` и используйте распакованный `osatura`). `ffmpeg` нужен только для экспорта MP4/WebM и для аудио mp3/ogg; он никогда не входит в поставку. Каждая приведённая ниже команда была запущена для этого README (отладочная сборка, Linux). Релизные сборки (`cargo build --release`) гораздо быстрее при рендеринге и используются так же, но с `target/release`.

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

`voice.wav` — любой моно- или стереофайл WAV, который вы предоставляете. Студия слушает только `127.0.0.1` и отклоняет запросы с другими именами хостов; прежде чем открывать к ней доступ другим, прочитайте [docs/SECURITY.md](docs/SECURITY.md).

Использование библиотек:

```sh
cargo build -p osatura-capi                      # target/debug/libosatura_capi.so and .a
gcc -std=c99 -o smoke osatura-capi/tests/smoke.c -Ltarget/debug -losatura_capi
LD_LIBRARY_PATH=target/debug ./smoke demo.json    # abi 1, 48 frames, 320x240, rc=0, checksum=...
```

Фасад Rust — это `osatura_core::prelude` ([docs/API.md](docs/API.md)); другие примеры на C и Python есть в [docs/C_ABI.md](docs/C_ABI.md).

Тесты (около 14 минут в отладочной сборке на общей машине; см. [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md)):

```sh
cargo test --workspace
cargo test --doc -p osatura-core
cargo test -p osatura-cli --test spdx_audit
```

## Структура репозитория

| Путь | Содержимое | Лицензия |
|---|---|---|
| `osatura-core/` | движок, форматы, инструменты, стабильный фасад `api` | MPL-2.0 |
| `osatura-cli/` | бинарный файл `osatura`, сервер студии и совместной работы, сквозные и дымовые тесты | AGPL-3.0-or-later |
| `osatura-gui/` | `osatura-studio`, студия в собственном окне (Windows и macOS; заглушка в Linux) | AGPL-3.0-or-later |
| `osatura-capi/` | C ABI (`osatura.h`, динамическая и статическая библиотека) | MPL-2.0 |
| `osatura-wasm/` | ABI WebAssembly, обёртка на JavaScript, демонстрационная страница (собирается в CI) | MPL-2.0 |
| `osatura-gpu/` | необязательный рендерер на wgpu (не входит в состав по умолчанию) | MPL-2.0 |
| `docs/` | документация (CC-BY-4.0) и сгенерированные файлы о сторонних компонентах | CC-BY-4.0 |
| `.github/workflows/` | CI (`ci.yml`) и релизные сборки (`release.yml`) | MPL-2.0 |
| `scripts/` | `e2e.sh`, `licence-audit.sh` | MPL-2.0 |
| `LICENSES/`, `REUSE.toml`, `deny.toml` | тексты лицензий, метаданные лицензий, политика зависимостей | - |
| `ROADMAP.md`, `FEATURES.md`, `CLEANROOM.md`, `LICENSING.md`, `TRADEMARK.md`, `CONTRIBUTING.md`, `CHANGELOG.md` | документы проекта | CC-BY-4.0 |

## Карта документации

Начните с [docs/INDEX.md](docs/INDEX.md) (все документы, аудитории, маршруты чтения).

| Страница | Для чего |
|---|---|
| [docs/GETTING_STARTED.md](docs/GETTING_STARTED.md) | первый проект, рендеринг, экспорт |
| [docs/CLI_REFERENCE.md](docs/CLI_REFERENCE.md) | каждая команда и параметр |
| [docs/STUDIO.md](docs/STUDIO.md) | браузерный редактор |
| [docs/RIGGING_GUIDE.md](docs/RIGGING_GUIDE.md) | построение ригов |
| [docs/ANIMATION_GUIDE.md](docs/ANIMATION_GUIDE.md) | анимация, клипы, физика, звук |
| [docs/PROJECT_FORMAT.md](docs/PROJECT_FORMAT.md) | формат проекта JSON |
| [docs/EXPORT_FORMATS.md](docs/EXPORT_FORMATS.md) | что каждый формат сохраняет и теряет |
| [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) | устройство и модули |
| [docs/GLOSSARY.md](docs/GLOSSARY.md) | термины |
| [docs/FAQ.md](docs/FAQ.md) | частые вопросы |
| [docs/API.md](docs/API.md) | фасад Rust 1.4 |
| [docs/C_ABI.md](docs/C_ABI.md) | интерфейс C |
| [docs/WASM.md](docs/WASM.md) | WebAssembly (собирается в CI, запускалась только в безголовом Chromium) |
| [docs/CI.md](docs/CI.md) | анимационный CI |
| [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md) | сборка, тесты, соглашения, выпуск |
| [docs/SECURITY.md](docs/SECURITY.md) | модель угроз и укрепление |
| [CODE_SIGNING_POLICY.md](CODE_SIGNING_POLICY.md) · [PRIVACY.md](PRIVACY.md) · [docs/UNINSTALL.md](docs/UNINSTALL.md) | политика подписи кода, конфиденциальность, удаление |
| [docs/LIMITATIONS.md](docs/LIMITATIONS.md) | известные ограничения |
| [docs/PATENT_NOTES.md](docs/PATENT_NOTES.md), [docs/THIRD_PARTY.md](docs/THIRD_PARTY.md), [docs/THIRD_PARTY_NOTICES.md](docs/THIRD_PARTY_NOTICES.md) | патенты, лицензии зависимостей |
| [CHANGELOG.md](CHANGELOG.md), [ROADMAP.md](ROADMAP.md), [FEATURES.md](FEATURES.md) | история, план и подробный статус, матрица возможностей |
| [CLEANROOM.md](CLEANROOM.md), [LICENSING.md](LICENSING.md), [TRADEMARK.md](TRADEMARK.md), [CONTRIBUTING.md](CONTRIBUTING.md) | происхождение, лицензии, политика названия, правила участия |

## Краткие сведения о лицензиях

* **MPL-2.0** для библиотек `osatura-core`, `osatura-capi`, `osatura-wasm`, `osatura-gpu` и для `scripts/`: их можно подключать к собственной программе, открытой или закрытой; изменения в этих файлах необходимо публиковать под MPL.
* **AGPL-3.0-or-later** для `osatura-cli` (командная строка и студия) и `osatura-gui` (окно вокруг неё). Если вы изменяете её и позволяете другим взаимодействовать с ней по сети, раздел 13 требует предложить им ваш исходный код: `osatura studio --source-url URL` публикует, где он находится; `/source` и `osatura --version` содержат это предложение.
* **CC-BY-4.0** для документации и синтетических ресурсов (включая входящую в состав синтетическую модель обнаружения лиц).
* **Ваши проекты и результаты рендеринга остаются вашими.**
* Название и логотип не охватываются этими лицензиями ([TRADEMARK.md](TRADEMARK.md)). Патентный статус не оценивался ([docs/PATENT_NOTES.md](docs/PATENT_NOTES.md)). Коммерческая или двойная лицензия на внесённый код невозможна без лицензионного соглашения с участниками, и такого соглашения не существует.
* Сторонние крейты: 363 в описи от 24 окт. 2026 г. (все платформы и целевые архитектуры вместе, включая крейты оконного приложения только для Windows / macOS / Linux; конкретный бинарный файл содержит их подмножество), все с разрешительными лицензиями, кроме шести крейтов со слабым копилефтом MPL-2.0: `smartstring` за необязательной функцией `scripting` и пяти (`cssparser`, `cssparser-macros`, `dtoa-short`, `selectors`, `option-ext`), которые может подтянуть только оконное приложение `osatura-gui` ([docs/THIRD_PARTY.md](docs/THIRD_PARTY.md)). ffmpeg никогда не входит в поставку.

См. [COPYRIGHT](COPYRIGHT), [LICENSES/](LICENSES/) и [LICENSING.md](LICENSING.md). Ничто из этого не является юридической консультацией; проверка юристом всё ещё не проведена.

## Участие в проекте

Вклады приветствуются на условиях лицензии той части, которую они изменяют. Прочитайте [CONTRIBUTING.md](CONTRIBUTING.md) (каждый коммит должен содержать строку `Signed-off-by`, DCO 1.1), [CLEANROOM.md](CLEANROOM.md) (реализуйте только по открытым источникам; не копируйте из проприетарного кода или кода с несовместимой лицензией) и [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md) (соглашения, контрольный список для нового модуля, тесты). Хорошие первые вклады: исправление из [docs/LIMITATIONS.md](docs/LIMITATIONS.md), настоящий прогон контрольного списка WebAssembly, проверка исполняемых файлов Windows / macOS на настоящем рабочем столе, тест производительности на настоящем GPU.

Проблемы безопасности: не открывайте публичный issue; следуйте [docs/SECURITY.md](docs/SECURITY.md), раздел 10.

## Поддержка

OSATURA разрабатывает Alexandru-Ionuț Chiuță (Alexio). Если проект вам полезен, вы можете поддержать работу:

* Buy Me a Coffee: <https://buymeacoffee.com/echo.of.the.strings>
* Patreon: <https://patreon.com/c/alexio_tf>

Контакт сопровождающего (также выводится командой `osatura --version`): alexio@trom.tf.

## Благодарности

* Авторам открытых статей и учебников, по которым построены алгоритмы; они названы по модулям в [CLEANROOM.md](CLEANROOM.md) (математика кривых Безье и сплайнов, обратная кинематика, линейное смешивание при скиннинге, координаты средних значений, подгонка кривых и другое).
* Открытым спецификациям, которые OSATURA читает и записывает: SVG, OpenRaster, OCA, Lottie/dotLottie, glTF, APNG, WebM, OpenEXR, BVH, PNG, GIF.
* Крейтам Rust, на которых он построен, перечисленным вместе с лицензиями в [docs/THIRD_PARTY.md](docs/THIRD_PARTY.md), в частности `tiny-skia`, `serde`, `png`, `zip`, `rhai` и `wgpu`.
* Всем, кто поддерживает проект по ссылкам выше.
