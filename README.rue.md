<!-- SPDX-License-Identifier: CC-BY-4.0 -->
<!-- Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio) -->
# OSATURA

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · **Русиньскый язык** · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

**Languages:** [English](https://github.com/chiuta/osatura/blob/main/README.md) · [Română](https://github.com/chiuta/osatura/blob/main/README.ro.md) · [Français](https://github.com/chiuta/osatura/blob/main/README.fr.md) · [Italiano](https://github.com/chiuta/osatura/blob/main/README.it.md) · [Español](https://github.com/chiuta/osatura/blob/main/README.es.md) · [Português](https://github.com/chiuta/osatura/blob/main/README.pt.md) · [Deutsch](https://github.com/chiuta/osatura/blob/main/README.de.md) · [Magyar](https://github.com/chiuta/osatura/blob/main/README.hu.md)

**Мотор за 2D векторске ригованя и анімацію у Rust-у: кошти, IK, скининґ, деформатори, рунтайм зо автоматом станох, алатка за командни редок, студіо у преглядачу и вбудоватлї библіотеки, вшитко у єдным workspace-у.**

![Постава зоза боку зо головом, ухом, коньским хвостом, трупом, рукамі зо пальцамі, ногами и стопами, котра ходзі на місци по подлозі, цо ся преміщує попри ню; прави вывод команды osatura export на вбудованым демо-проєкту](docs/img/walk.gif)

*Цо ся з тым направі: вбудована ходзача особа, експортована зо `osatura demo-person` и `osatura export` (цалый проєкт є єден JSON файл). Спробуйце то за дві мінути: [docs/GETTING_STARTED.md](docs/GETTING_STARTED.md).*

**[Політика подписованя кода](CODE_SIGNING_POLICY.md)** · [Приватносц](PRIVACY.md) · [Здобуванє](#download)

## Резюме и філозофія

OSATURA вам дозволює збудовац постаў або сцену зоз векторских облїкох и образох, ригованє зо коштями и обмеженями, анімованє зо ключами, кліпами и фізиком, и вывод яко GIF, відео, Lottie, glTF, самодостатній HTML плеєр або інтерактивни рунтайм. Состоі ся зо малих, детермінистичных части: сам проєкт и сам seed даваю сами пікселї, кажда алатка чита и пише документованый JSON проєкт, и кажда команда роби з терміналу, так же анімацію мож скриптовац, ревідовац, порівновац и тестовац яко жрідлови код.

Принціпы, котры формую проєкт:

* **Незалежна імплементація.** Написана на основі явных специфікацій, статтьох и учебникових математикох. Списки функцій конкурентох ся консултовали за *обсяг*; ніякі туджі жрідлови код ся не копіровал, и проєкт ани не чита ани не пише ніякы пропріетарны формат. То не є стрікт clean-room процес (видзце [CLEANROOM.md](CLEANROOM.md), включно зо звітом о дослідзованю) и не є повязане зо, походжене з або компатибилне з Moho або з ніякым иншым комерцийным продуктом. Код ся вельо написал зоз помочу AI моделу.
* **Чесны статус.** Кажда функція є описана заєдно зо тым, цо *не* роби ([docs/LIMITATIONS.md](docs/LIMITATIONS.md), [ROADMAP.md](ROADMAP.md) секція 9).
* **Безпечне по дефолту.** Ніякы паніки на вступ, провірки конечных вартосцох, ліміты ресурсох, атомарне записованє, шлякы к асетам обмеджены на фасціклу проєкту ([docs/SECURITY.md](docs/SECURITY.md)).
* **Отвореня формати найпред.** OpenRaster, OCA, SVG, Lottie, glTF, APNG, WebM, EXR; ніякы пропріетарны файлови формати по дизайну.
* **Мала залежносц од други пакетох** зо політиком ліценцій, котру провяряю тести и `cargo deny`.

## Статус

*Назва: проєкт ся волал ARMATURA до 24. октобра 2026 и бул преименованый на OSATURA по пошуку торґового знака ([docs/LIMITATIONS.md](docs/LIMITATIONS.md) L-78). Репозиторій и адреса сайту тіж были преименованы (стары лінкы на репозиторій преправляю).*

> **Альфа. Остатня публикована пред-верзія: `v0.1.0-alpha.5`.** Виконліви файлы за Windows x86-64, macOS arm64 и Linux x86-64 и модул WebAssembly ся будую зоз GitHub Actions и придаваю ся ку *чорновей* пред-верзії на <https://github.com/chiuta/osatura/releases> (чорнова верзія є видна лем власнікови, докім ю не публикує руком). Вшитки crate-ы ищі суть верзії `0.1.0`; „v0.5 / v0.6 / v0.7“ суть *рівні функцій* у історії, а не числа верзій ([CHANGELOG.md](CHANGELOG.md)).
>
> | Провірене | Не провірене |
> |---|---|
> | **Локално (Linux x86-64, 24. октобер 2026):** 1343 тестох з `cargo test --workspace --exclude osatura-gpu --exclude osatura-gui` плюс 19 doc-тестох преходзі (GPU crate потребує адаптер, а window crate десктоп; пред тым число зоз GPU crate-ом було 1368). **На GitHub Actions (24. октобер 2026, toolchain 1.97.0):** сюіта тестох и `clippy -D warnings` преходзя на Linux-у, macOS-у (arm64) и Windows-у; `cargo deny` и `reuse lint` преходзя; модул WebAssembly ся будує за `wasm32-unknown-unknown` и тест обгортки преходзі проти правого модулу під Node 20; виконліви файлы з релізу преходзя smoke-тест (`--version`, `demo`, `check`, `render`) и `osatura-studio --selftest` ся виконує на Windows-у и macOS-у. Пят smoke-тестох студія у headless Chromium-у преходзя локално (CI їх не виконує); CLI, Rust facade и C ABI (тіж під ASan/UBSan) ся виконали зоз приміромі зоз докуменації | **Ніякы чловек не хаснує виконліви файлы на правым Windows або macOS десктопу**: лаунчер на двойкліку за Windows и віконна апліка `osatura-studio` (WebView2 / WKWebView) ся лем компілували и самотестовали у CI; бінарні файлы **не суть подписаны кодом** (SmartScreen „Unknown publisher“, macOS Gatekeeper); Linux бінарка ся будувала лем на Ubuntu runner-у; **модул WebAssembly ся виконал лем у headless Chromium-у** (Firefox и Safari ся не пробовали; коло 73 мс на кадер 640x480 без GPU); студіо ніґда не хасновал чловек у продукції, ани у преглядачу окрем Chromium-у; ніґда ся не хаснувал правы GPU (лем софтверовый адаптер), вебкамера, фотографія або файл motion-capture; ніякы безпечносны аудит, ревізія правніка або пошук патентох |
>
> Прочітайце [docs/LIMITATIONS.md](docs/LIMITATIONS.md) (78 нумерованых лімітох зо сериозносцу и обходом), перше як на чімси будзеце залежац.

## Жива демонстрація и приміры анімації

* **Жива демонстрація (у преглядачу, хостована): планована.** Днес нєт хостованой демонстрації и нєт веб-адресы, на котру бы ся дало указац. Дотля можеце студіо пробовац локално (`osatura studio demo.json --port 8080`, видзце Скоре почінанє) або, кеды буде реліз, зоз архівом `osatura-web.tar.gz`; демо-сторінка WebAssembly ся доразз лем завантажела у headless Chromium-у без файла `.wasm` ([docs/WASM.md](docs/WASM.md)), так же не чекайце провірене рендерованє у преглядачу.
* **Приміры анімації, котры у тым репозиторію існуя** (провірене у списку файлох, не знова рендероване у тій ревізії):
  * [`docs/img/walk.gif`](docs/img/walk.gif): вбудована ходзача особа, правы вывод команды `osatura export` (образ на початку тей сторінкы); [`docs/img/walk-cycle.png`](docs/img/walk-cycle.png): тот самы цикл яко лист.
  * [`docs/examples/pip.svg`](docs/examples/pip.svg) и [`docs/examples/pip-rig.rhai`](docs/examples/pip-rig.rhai): рисунок и скрипт, цо го ригує и дає му цикл хоженя, хасновані крок по кроку у [docs/TUTORIAL_SVG.md](docs/TUTORIAL_SVG.md) (результат: [`docs/img/tutorial-svg-walk.png`](docs/img/tutorial-svg-walk.png)).
  * `osatura demo` (демо ригу, 48 кадрох) и `osatura demo-fx` (течносц, булови операції, часточкы) ґенерую файлы проєктох, котры можеце сами рендеровац и експортовац.
  * Далшы анімовані приміры: ищі не додани (планованы).

## Зрілосц: де почац

OSATURA має далеко вецей функцій, як їх може провіріц єдна особа. Тота таблица гоўрі, де автор найпред вкладе напор. **То є намера, не гарантія якосци: окрем автора ніякый аніматор ищі нич з того не хасновал** ([docs/LIMITATIONS.md](docs/LIMITATIONS.md)).

| Рівень | Цо | Цо то значи |
|---|---|---|
| Основа | Формат проєкту, кошти, IK, скининґ, ключы и easing, рендеровані, експорт до GIF, PNG, SVG, Lottie и HTML, командна лініа `osatura`, основы студія | Оправлене перше, покрите найвецей тестами, почніце туто ([tutorial](docs/TUTORIAL_SVG.md)) |
| Підперте | Деформатори, фізика, автомати станох, імпорт SVG и OpenRaster, C библіотека, модул WebAssembly | Роби у тестах; менє очи на тым |
| Експериментално | Ретаргетинґ mocap-у, lip-sync и мова, детекція лїца, живи вступ, співпраца, контроль верзій, експорт на мету веліконсци, рівень детайлох, GPU рендеровані | Чекайце острі краї и зміны; ищі на тым не будуйце |

## Здобуванє

Приготовлены архівы, кеды власнік публикує чорновый реліз, суть на [сторінцы Releases](https://github.com/chiuta/osatura/releases) проєкту. **[Політика подписованя кода](CODE_SIGNING_POLICY.md)** · [Приватносц](PRIVACY.md) (програмы нич не шлю по мережі, пока им нияк не накажеце) · [Одінсталованє](docs/UNINSTALL.md) · [Провірка здобытого](docs/VERIFY_DOWNLOADS.md)

| Архів | Зміст |
|---|---|
| `osatura-windows-x86_64.zip` | `osatura.exe` (командна лініа + сервер студія), `osatura-studio.exe` (віконна апліка), C библіотека и заголовок, ліценції, туджі отміткы |
| `osatura-macos-arm64.tar.gz` | `osatura`, `osatura-studio` (лем Apple-silicon), C библіотека и заголовок, ліценції, отміткы |
| `osatura-linux-x86_64.tar.gz` | `osatura`, C библіотека и заголовок, ліценції, отміткы (бец віконной аплікі: хасновайце `osatura studio` и преглядач); потребує glibc 2.35+ (Ubuntu 22.04+, Debian 12+, Fedora 36+) |
| `osatura-linux-x86_64-musl.tar.gz` | статічна `osatura` (musl libc, не потребує сістемны библіотекы) за старшы дистрибуції як RHEL/Rocky/Alma 8 и 9, Debian 10 и 11, Ubuntu 20.04; бец C библіотекы; коло 5-50 % помалша як білд зоз glibc. **Не є у alpha.4**: почінать ся з идучым релізом |
| `osatura-web.tar.gz` | `osatura_wasm.wasm`, `osatura.js`, демо `index.html` (виконане лем у headless Chromium-у, видзце [docs/WASM.md](docs/WASM.md)) |
| `SHA256SUMS.txt` | з ним провірце кажде здобытя |
| `*.sigstore.json` | Sigstore подпис кажого файла ([docs/VERIFY_DOWNLOADS.md](docs/VERIFY_DOWNLOADS.md)) |

* **Windows:** двойклікніце на `osatura.exe`, жебы ся створел `Documents\OSATURA\first-rig.json` (демо ходзачой особы: голова зо ухом, руки зо пальцамі, ногы зо пальцамі на стопах) и отворело ся студіо у вашім преглядачу, або двойклікніце на `osatura-studio.exe` за властне віконце. Обидві програмы ищі не суть подписаны Authenticode ([Політика подписованя кода](CODE_SIGNING_POLICY.md)): у SmartScreen выберце *More info* потім *Run anyway*. Ніч ся не інсталує: жебы сце OSATURA вымали, вымажце фасціклу и файлы з [docs/UNINSTALL.md](docs/UNINSTALL.md). Видзце [docs/GETTING_STARTED.md](docs/GETTING_STARTED.md).
* **macOS:** першый раз одобрце програм у *System Settings > Privacy & Security*.
* **Жрідло:** кажды архів называ коміт, з котрого ся збудовал; AGPL части ся подаваю зо своєю понукнуцом жрідла (`osatura --version`, `/source`).

## Функції по областях

Подробносці и точны опції: [docs/CLI_REFERENCE.md](docs/CLI_REFERENCE.md); цо є чісточне або цо хыбує: [docs/LIMITATIONS.md](docs/LIMITATIONS.md).

* **Модел рисованя.** Векторски шляхы, выплнї, обводкы (штрихованя, змінлива ширина), лінеарны и радіалны ґрадіенты, маскы, режимы мішаня, ефекты по шарох (blur, тїнь, тон, выплн), шары образох зо mesh warp, течны metaballs, полїґонны булови операції, детермінистичны часточкы, мултіплан камера зо збереженыма кадрами, глубока ґрубосц.
* **Ригованє.** Кошти зо форвард кінематіком; двокосцова, мекка, натаговацова и FABRIK IK; ліміты, обмеженя, пруженя; скининґ зоз алаткамі за веґы; деформатори lattice, spine, morph, wobble и cage; траціруванє mesh з альфы; warp пивоты и клей; драйверы (посувникы, джойстикы, зміна погляду); скін сеты; авто-риґ зоз назв шарох; кліпованє очох; контейнеры розміщеня и области скролованя.
* **Анімація.** Ключы зо Bézier/step/spring/bounce easing, выразы и водзены каналы, прекладачи шарох, дубли и шаровый стек кліпох, перетвореня на loop и на місци, замок стопы, магнети, ходзеня по шляху, ґенераторы idle и overlap, фізика ланцуха/волося/тканины, lip-sync з авдіо або транскрипту, рух головы зависимы од мовы, BVH ретаргетинґ, живи вступ (MIDI, мышка, ґеймпад, ориентіры вебкамеры, цо їх подаце), авдіо стопы зо зрезованьом, поступным зменшованьом и мішаньом.
* **Рунтайм.** Автомати станох зо 1-D blend деревами, звязованє дат, фізика скролованя, рівень детайлох зо границу похыбкы, пісочніця на Rhai скриптованє, агентовый (MCP) сервер над операціями паточох.
* **Вывод.** SVG, PNG, PNG серії и sprite листы, GIF, APNG, MP4/WebM (через ffmpeg), самодостатній HTML плеєр, Lottie и dotLottie, glTF 2.0 бінарный, OpenEXR/16-бітный PNG, OCA; експорт на мету веліконсци (`export-fit`). Імпорт: SVG, OpenRaster, Lottie, BVH, PNG/GIF/APNG серії.
* **Алатки якосци.** `check`, `lint`, семантичны `diff`, фазинґ поз зо тепловыма мапамі, анімацийне CI зо перцептуалныма diff-ом и золотыма кадрами ([docs/CI.md](docs/CI.md)), контроль верзій зо семантичным злучованьом (`vcs`), безпечносны провіркы блискованя и руху.
* **Студіо.** Едітор у преглядачу, котрого служи CLI: ґізма на полотні, часова лінія, dope sheet и ґраф едітор, надкладкы, палета команд и скраценя, undo/redo, едітованє у правым часу вецей хасновательми зо вольным токеном и тривалым логом ([docs/STUDIO.md](docs/STUDIO.md)).
* **Библіотекы.** Стабілны Rust facade ([docs/API.md](docs/API.md)), C ABI ([docs/C_ABI.md](docs/C_ABI.md)), модул WebAssembly и JavaScript обгортка (збудована и тестована під Node-ом у CI, виконана лем у headless Chromium-у; [docs/WASM.md](docs/WASM.md)), вольный wgpu рендерер.

## Скоре почінанє

Вымоґы: недавны стабілны Rust toolchain (або приготовлены архів зоз секції [Здобуванє](#download): прескочце рядок `cargo build` и хасновайце розпаковане `osatura`). `ffmpeg` ся потребує лем за експорт MP4/WebM и за mp3/ogg авдіо; нияк ся не додава. Кажда ниже указана команда ся выконала за тот README (debug білд, Linux). Release білды (`cargo build --release`) суть далеко скорши за рендеровані и хасновать ся так само зо `target/release`.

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

`voice.wav` є хоцскельки моно або стерео WAV файл, котры подаце. Студіо слуха лем на `127.0.0.1` и одмітує запыты за други назвы хостох; жебы сце го здїлєли, перше прочітайце [docs/SECURITY.md](docs/SECURITY.md).

Хаснуйце библіотекы:

```sh
cargo build -p osatura-capi                      # target/debug/libosatura_capi.so and .a
gcc -std=c99 -o smoke osatura-capi/tests/smoke.c -Ltarget/debug -losatura_capi
LD_LIBRARY_PATH=target/debug ./smoke demo.json    # abi 1, 48 frames, 320x240, rc=0, checksum=...
```

Rust facade є `osatura_core::prelude` ([docs/API.md](docs/API.md)); вецей C и Python приміроў є у [docs/C_ABI.md](docs/C_ABI.md).

Тести (коло 14 мінутох у debug білду на здїлєным компютеру; видзце [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md)):

```sh
cargo test --workspace
cargo test --doc -p osatura-core
cargo test -p osatura-cli --test spdx_audit
```

## Структура репозиторію

| Шлях | Зміст | Ліценція |
|---|---|---|
| `osatura-core/` | мотор, формати, алатки, стабілны facade `api` | MPL-2.0 |
| `osatura-cli/` | бінарка `osatura`, сервер студія и співпраці, end-to-end и smoke тести | AGPL-3.0-or-later |
| `osatura-gui/` | `osatura-studio`, студіо у власнім віконцу (Windows и macOS; на Linux-у лем заглушка) | AGPL-3.0-or-later |
| `osatura-capi/` | C ABI (`osatura.h`, здїлєна и статічна библіотека) | MPL-2.0 |
| `osatura-wasm/` | WebAssembly ABI, JavaScript обгортка, демо сторінка (будує ся у CI) | MPL-2.0 |
| `osatura-gpu/` | вольный wgpu рендерер (не є дефолтный член) | MPL-2.0 |
| `docs/` | документація (CC-BY-4.0) и ґенерованы файлы третіх стран | CC-BY-4.0 |
| `.github/workflows/` | CI (`ci.yml`) и білды релізох (`release.yml`) | MPL-2.0 |
| `scripts/` | `e2e.sh`, `licence-audit.sh` | MPL-2.0 |
| `LICENSES/`, `REUSE.toml`, `deny.toml` | тексты ліценцій, метадата ліценцій, політика залежносцох | - |
| `ROADMAP.md`, `FEATURES.md`, `CLEANROOM.md`, `LICENSING.md`, `TRADEMARK.md`, `CONTRIBUTING.md`, `CHANGELOG.md` | документы проєкту | CC-BY-4.0 |

## Мапа документації

Почніце на [docs/INDEX.md](docs/INDEX.md) (вшитки документы, публіка, шляхы читаня).

| Сторінка | За кого |
|---|---|
| [docs/GETTING_STARTED.md](docs/GETTING_STARTED.md) | першый проєкт, рендеровані, експорт |
| [docs/CLI_REFERENCE.md](docs/CLI_REFERENCE.md) | кажда команда и опція |
| [docs/STUDIO.md](docs/STUDIO.md) | едітор у преглядачу |
| [docs/RIGGING_GUIDE.md](docs/RIGGING_GUIDE.md) | будованє ригох |
| [docs/ANIMATION_GUIDE.md](docs/ANIMATION_GUIDE.md) | анімованє, кліпы, фізика, авдіо |
| [docs/PROJECT_FORMAT.md](docs/PROJECT_FORMAT.md) | JSON формат проєкту |
| [docs/EXPORT_FORMATS.md](docs/EXPORT_FORMATS.md) | цо кажды формат несе и цо губи |
| [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) | дизайн и модулы |
| [docs/GLOSSARY.md](docs/GLOSSARY.md) | терміны |
| [docs/FAQ.md](docs/FAQ.md) | честы питаня |
| [docs/API.md](docs/API.md) | Rust facade 1.4 |
| [docs/C_ABI.md](docs/C_ABI.md) | C інтерфейс |
| [docs/WASM.md](docs/WASM.md) | WebAssembly (будує ся у CI, виконує ся лем у headless Chromium-у) |
| [docs/CI.md](docs/CI.md) | анімацийне CI |
| [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md) | білд, тест, конвенції, реліз |
| [docs/SECURITY.md](docs/SECURITY.md) | модел загрозы и закрепеня |
| [CODE_SIGNING_POLICY.md](CODE_SIGNING_POLICY.md) · [PRIVACY.md](PRIVACY.md) · [docs/UNINSTALL.md](docs/UNINSTALL.md) | політика подписованя кода, приватносц, одінсталованє |
| [docs/LIMITATIONS.md](docs/LIMITATIONS.md) | знаны ліміты |
| [docs/PATENT_NOTES.md](docs/PATENT_NOTES.md), [docs/THIRD_PARTY.md](docs/THIRD_PARTY.md), [docs/THIRD_PARTY_NOTICES.md](docs/THIRD_PARTY_NOTICES.md) | патенты, ліценції залежносцох |
| [CHANGELOG.md](CHANGELOG.md), [ROADMAP.md](ROADMAP.md), [FEATURES.md](FEATURES.md) | історія, план и подробный статус, матриця функцій |
| [CLEANROOM.md](CLEANROOM.md), [LICENSING.md](LICENSING.md), [TRADEMARK.md](TRADEMARK.md), [CONTRIBUTING.md](CONTRIBUTING.md) | походжене, ліценції, політика назвы, правила причыньованя |

## Резюме ліценцій

* **MPL-2.0** за библіотекы `osatura-core`, `osatura-capi`, `osatura-wasm`, `osatura-gpu` и за `scripts/`: можеце їх злучиц до власного програму, отвореного або заперетого; зміны тых файлох ся муся публикованы під MPL.
* **AGPL-3.0-or-later** за `osatura-cli` (командна лініа и студіо) и `osatura-gui` (віконце округ ньго). Кеды го змените и позволице другым з ним робиц через мережу, секція 13 вас обовязує понукнуц им ваше жрідло: `osatura studio --source-url URL` публикує, де то є; `/source` и `osatura --version` нося тоту понуку.
* **CC-BY-4.0** за документацію и синтетічны асеты (включно зо синтетічным моделом детектора лїца).
* **Ваши проєкты и рендеры зостаню вашы.**
* Назва и лоґо не суть покрыты тыма ліценціями ([TRADEMARK.md](TRADEMARK.md)). Патентный статус не є оцінєный ([docs/PATENT_NOTES.md](docs/PATENT_NOTES.md)). Комерцийна або дуална ліценція за принесены код не є можліва бец ліценцийной дохоцы причыньователя, а така не існує.
* Крейты третіх стран: 363 у инвентарю з 24. октобра 2026 (вшитки платформы и цілї заєдно, цо включує крейты лем за Windows / macOS / Linux віконной аплікі; одредзена бінарка містит лем єдну часц), вшитки пермісивны окрем шесцёх слабо-копілефтных MPL-2.0 крейтох: `smartstring` за вольну функцію `scripting`, и пят (`cssparser`, `cssparser-macros`, `dtoa-short`, `selectors`, `option-ext`), котры може до себе потягнуц лем віконна апліка `osatura-gui` ([docs/THIRD_PARTY.md](docs/THIRD_PARTY.md)). ffmpeg ся нияк не додава.

Видзце [COPYRIGHT](COPYRIGHT), [LICENSES/](LICENSES/) и [LICENSING.md](LICENSING.md). Ніч з того не є правна порада; ревізія правніка ищі чека.

## Причыньованє

Причыненя суть витани під ліценціу той часці, котру зміню. Прочітайце [CONTRIBUTING.md](CONTRIBUTING.md) (кажды коміт потребує рядок `Signed-off-by`, DCO 1.1), [CLEANROOM.md](CLEANROOM.md) (імплементуйце лем з явных жрідел; не копіруйце з пропріетарного або нескомпатибилно ліценцованого кода) и [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md) (конвенції, контролна ліста за нови модул, тести). Добры перши причыненя: оправа з [docs/LIMITATIONS.md](docs/LIMITATIONS.md), правы прейдзеня контролной листы WebAssembly, тест виконліви файлох за Windows / macOS на правым десктопу, правы GPU бенчмарк.

Безпечносны проблемы: не отварайце явне issue; ідце по [docs/SECURITY.md](docs/SECURITY.md) секція 10.

## Підпера

OSATURA розвива Alexandru-Ionuț Chiuță (Alexio). Кеды вам то пожиточне, можеце підперц роботу:

* Buy Me a Coffee: <https://buymeacoffee.com/echo.of.the.strings>
* Patreon: <https://patreon.com/c/alexio_tf>

Контакт на ґаздови (друкує го тіж `osatura --version`): alexio@trom.tf.

## Подяковані

* Авторам явных статтьох и учебникох, по котрых ся ідуть алґоритмы, названым по модулох у [CLEANROOM.md](CLEANROOM.md) (математика Bézier и сплайнох, інверзна кінематіка, linear-blend skinning, mean-value координаты, фітованє кривых и други).
* Отвореным специфікаціам, котры OSATURA чита и пише: SVG, OpenRaster, OCA, Lottie/dotLottie, glTF, APNG, WebM, OpenEXR, BVH, PNG, GIF.
* Rust crate-ам, на котрых ся будує, зоз ліценціами у [docs/THIRD_PARTY.md](docs/THIRD_PARTY.md), передовшытким `tiny-skia`, `serde`, `png`, `zip`, `rhai` и `wgpu`.
* Вшыткым, хто проєкт підпера через горішны лінкы.
