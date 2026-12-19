<!-- SPDX-License-Identifier: CC-BY-4.0 -->
<!-- Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio) -->
# OSATURA

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · **Македонски** · [Esperanto](README.eo.md) · [Latina](README.la.md)

**Languages:** [English](https://github.com/chiuta/osatura/blob/main/README.md) · [Română](https://github.com/chiuta/osatura/blob/main/README.ro.md) · [Français](https://github.com/chiuta/osatura/blob/main/README.fr.md) · [Italiano](https://github.com/chiuta/osatura/blob/main/README.it.md) · [Español](https://github.com/chiuta/osatura/blob/main/README.es.md) · [Português](https://github.com/chiuta/osatura/blob/main/README.pt.md) · [Deutsch](https://github.com/chiuta/osatura/blob/main/README.de.md) · [Magyar](https://github.com/chiuta/osatura/blob/main/README.hu.md)

**Машина за 2D векторско ригирање и анимација во Rust: коски, IK, скининг, деформатори, извршна околина со машина на состојби, алатки за командна линија, студио во прелистувач и вградливи библиотеки, сето во еден workspace.**

![Лик од страна со глава, уво, опашка, труп, раце со прсти, нозе и стапала што оди во место по подлога што поминува покрај него; вистинскиот излез на osatura export врз вградениот демо-проект](docs/img/walk.gif)

*Што создава: вградената личност што оди, извезена со `osatura demo-person` и `osatura export` (целиот проект е една JSON датотека). Пробајте за две минути: [docs/GETTING_STARTED.md](docs/GETTING_STARTED.md).*

**[Политика за потпишување на кодот](CODE_SIGNING_POLICY.md)** · [Приватност](PRIVACY.md) · [Преземање](#download)

## Резиме и филозофија

OSATURA ви овозможува да изградите лик или сцена од векторски форми и слики, да ги ригирате со коски и ограничувања, да ги анимирате со клучеви, клипови и физика и да ги испратите како GIF, видео, Lottie, glTF, самостоен HTML плеер или интерактивна извршна околина. Составена е од мали, детерминистички делови: истиот проект и истиот seed даваат исти пиксели, секоја алатка чита и пишува документиран JSON проект, и секоја команда работи од терминал, па анимацијата може да се скриптира, прегледува, споредува (diff) и тестира како изворен код.

Принципи што го обликуваат проектот:

* **Независна имплементација.** Напишана според јавни спецификации, трудови и математика од учебници. Списоците со функции на конкурентите беа консултирани за *обемот*; не е копиран туѓ изворен код, а проектот не чита ниту пишува ниеден сопственички формат. Тоа не е строг clean-room процес (видете [CLEANROOM.md](CLEANROOM.md), вклучувајќи го откривањето на истражувањето) и не е поврзан со, изведен од или компатибилен со Moho или кој било друг комерцијален производ. Кодот е во голема мера напишан со AI модел.
* **Искрен статус.** Секоја функција е опишана заедно со тоа што *не* го прави ([docs/LIMITATIONS.md](docs/LIMITATIONS.md), [ROADMAP.md](ROADMAP.md) дел 9).
* **Безбедно по default.** Без panic при влез, проверки на конечни вредности, ограничувања на ресурси, атомски запишувања, патеки до асети ограничени на папката на проектот ([docs/SECURITY.md](docs/SECURITY.md)).
* **Најпрво отворени формати.** OpenRaster, OCA, SVG, Lottie, glTF, APNG, WebM, EXR; без сопственички формати на датотеки по дизајн.
* **Мал број зависности** со политика за лиценци што ја проверуваат тестовите и `cargo deny`.

## Статус

*Име: проектот се викаше ARMATURA до 24 окт 2026 и беше преименуван во OSATURA по пребарување на трговска марка ([docs/LIMITATIONS.md](docs/LIMITATIONS.md) L-78). Преименувани беа и репозиториумот и адресата на сајтот (старите врски до репозиториумот се пренасочуваат).*

> **Алфа. Последно објавено пред-издание: `v0.1.0-alpha.5`.** Извршните датотеки за Windows x86-64, macOS arm64 и Linux x86-64 и WebAssembly модулот се градат од GitHub Actions и се прикачуваат на *нацрт* пред-издание на <https://github.com/chiuta/osatura/releases> (нацртот е видлив само за сопственикот додека не се објави рачно). Сите crate-ови сѐ уште се верзија `0.1.0`; „v0.5 / v0.6 / v0.7“ се *нивоа на функции* во историјата, а не броеви на изданија ([CHANGELOG.md](CHANGELOG.md)).
>
> | Потврдено | Непотврдено |
> |---|---|
> | **Локално (Linux x86-64, 24 окт 2026):** поминуваат 1343 тестови од `cargo test --workspace --exclude osatura-gpu --exclude osatura-gui` плус 19 doc-тестови (GPU crate-от бара адаптер, а crate-от за прозорец бара десктоп; пред ова бројот со GPU crate-от беше 1368). **На GitHub Actions (24 окт 2026, toolchain 1.97.0):** збирот тестови и `clippy -D warnings` поминуваат на Linux, macOS (arm64) и Windows; `cargo deny` и `reuse lint` поминуваат; WebAssembly модулот се гради за `wasm32-unknown-unknown` и тестот на обвивката поминува против вистинскиот модул под Node 20; извршните датотеки од изданието поминуваат smoke-тест (`--version`, `demo`, `check`, `render`), а `osatura-studio --selftest` работи на Windows и macOS. Пет smoke-тестови на студиото во headless Chromium поминуваат локално (CI не ги извршува); CLI, Rust facade и C ABI (и под ASan/UBSan) беа извршени со примерите од документацијата | **Ниеден човек не ги користел извршните датотеки на вистински Windows или macOS десктоп**: стартерот со двоен клик за Windows и прозорската апликација `osatura-studio` (WebView2 / WKWebView) само беа компајлирани и самотестирани во CI; бинарните датотеки **не се потпишани со код** (SmartScreen „Unknown publisher“, macOS Gatekeeper); Linux бинарната датотека е изградена само на Ubuntu runner; **WebAssembly модулот е извршен само во headless Chromium** (Firefox и Safari не се пробани; околу 73 ms по кадар 640x480 без GPU); студиото никогаш не го користел човек во продукција, ниту во прелистувач различен од Chromium; никогаш не е користен вистински GPU (само софтверски адаптер), веб-камера, фотографија или motion-capture датотека; нема безбедносна ревизија, преглед од адвокат ниту пребарување на патенти |
>
> Прочитајте го [docs/LIMITATIONS.md](docs/LIMITATIONS.md) (78 нумерирани ограничувања со сериозност и заобиколно решение) пред да зависите од нешто.

## Демо во живо и примери за анимација

* **Демо во живо (во прелистувач, хостирано): планирано.** Денес нема хостирано демо и нема веб-адреса на која да се упати. Дотогаш можете да го пробате студиото локално (`osatura studio demo.json --port 8080`, видете Брз почеток) или, кога ќе има издание, со архивата `osatura-web.tar.gz`; WebAssembly демо-страницата досега е вчитана само во headless Chromium без датотеката `.wasm` ([docs/WASM.md](docs/WASM.md)), па не очекувајте потврдено рендерирање во прелистувач.
* **Примери за анимација што постојат во овој репозиториум** (проверени во списокот на датотеки, не повторно рендерирани во овој преглед):
  * [`docs/img/walk.gif`](docs/img/walk.gif): вградената личност што оди, вистински излез на `osatura export` (сликата на врвот на оваа страница); [`docs/img/walk-cycle.png`](docs/img/walk-cycle.png): истиот циклус како лист.
  * [`docs/examples/pip.svg`](docs/examples/pip.svg) и [`docs/examples/pip-rig.rhai`](docs/examples/pip-rig.rhai): цртеж и скрипта што го ригира и му дава циклус на одење, користени чекор по чекор во [docs/TUTORIAL_SVG.md](docs/TUTORIAL_SVG.md) (резултат: [`docs/img/tutorial-svg-walk.png`](docs/img/tutorial-svg-walk.png)).
  * `osatura demo` (демо на риг, 48 кадри) и `osatura demo-fx` (течност, булови операции, честички) создаваат датотеки на проекти што можете сами да ги рендерирате и извезете.
  * Повеќе анимирани примери: сѐ уште не се додадени (планирано).

## Зрелост: од каде да почнете

OSATURA има многу повеќе функции отколку што може да потврди едно лице. Оваа табела кажува каде авторот прво го вложува трудот. **Тоа е намера, а не гаранција за квалитет: никој аниматор освен авторот сѐ уште не користел ништо од тоа** ([docs/LIMITATIONS.md](docs/LIMITATIONS.md)).

| Ниво | Што | Што значи |
|---|---|---|
| Јадро | Формат на проект, коски, IK, скининг, клучеви и easing, рендерирање, извоз во GIF, PNG, SVG, Lottie и HTML, командната линија `osatura`, основите на студиото | Се поправа прво, покриено со најмногу тестови, почнете оттука ([tutorial](docs/TUTORIAL_SVG.md)) |
| Поддржано | Деформатори, физика, машини на состојби, увоз на SVG и OpenRaster, C библиотеката, WebAssembly модулот | Работи во тестови; помалку очи врз него |
| Експериментално | Mocap retargeting, lip-sync и говор, откривање лице, влез во живо, соработка, контрола на верзии, извоз со целна големина, ниво на детали, GPU рендерирање | Очекувајте груби рабови и промени; не градете сѐ уште врз тоа |

## Преземање

Готовите архиви, откако сопственикот ќе го објави нацрт-изданието, се на [страницата Releases](https://github.com/chiuta/osatura/releases) на проектот. **[Политика за потпишување на кодот](CODE_SIGNING_POLICY.md)** · [Приватност](PRIVACY.md) (програмите не испраќаат ништо преку мрежата освен ако не го побарате тоа) · [Деинсталирање](docs/UNINSTALL.md) · [Проверка на преземање](docs/VERIFY_DOWNLOADS.md)

| Архива | Содржина |
|---|---|
| `osatura-windows-x86_64.zip` | `osatura.exe` (командна линија + сервер на студиото), `osatura-studio.exe` (прозорска апликација), C библиотека и заглавие, лиценци, известувања за трети страни |
| `osatura-macos-arm64.tar.gz` | `osatura`, `osatura-studio` (само Apple-silicon), C библиотека и заглавие, лиценци, известувања |
| `osatura-linux-x86_64.tar.gz` | `osatura`, C библиотека и заглавие, лиценци, известувања (без прозорска апликација: користете `osatura studio` и прелистувач); бара glibc 2.35+ (Ubuntu 22.04+, Debian 12+, Fedora 36+) |
| `osatura-linux-x86_64-musl.tar.gz` | статичен `osatura` (musl libc, не требаат системски библиотеки) за постари дистрибуции како RHEL/Rocky/Alma 8 и 9, Debian 10 и 11, Ubuntu 20.04; без C библиотека; околу 5-50 % побавен од glibc верзијата. **Не е во alpha.4**: започнува со следното издание |
| `osatura-web.tar.gz` | `osatura_wasm.wasm`, `osatura.js`, демо `index.html` (извршено само во headless Chromium, видете [docs/WASM.md](docs/WASM.md)) |
| `SHA256SUMS.txt` | проверете го секое преземање според него |
| `*.sigstore.json` | Sigstore потпис на секоја датотека ([docs/VERIFY_DOWNLOADS.md](docs/VERIFY_DOWNLOADS.md)) |

* **Windows:** кликнете двапати на `osatura.exe` за да се создаде `Documents\OSATURA\first-rig.json` (демото со личност што оди: глава со уво, раце со прсти, нозе со прсти) и да се отвори студиото во вашиот прелистувач, или кликнете двапати на `osatura-studio.exe` за сопствен прозорец. Двете програми сѐ уште не се потпишани со Authenticode ([Политика за потпишување на кодот](CODE_SIGNING_POLICY.md)): во SmartScreen изберете *More info*, потоа *Run anyway*. Ништо не се инсталира: за да го отстраните OSATURA, избришете ја папката и датотеките наведени во [docs/UNINSTALL.md](docs/UNINSTALL.md). Видете [docs/GETTING_STARTED.md](docs/GETTING_STARTED.md).
* **macOS:** одобрете ја програмата во *System Settings > Privacy & Security* првиот пат.
* **Извор:** секоја архива го именува commit-от од кој е изградена; AGPL деловите се служат со својата понуда за извор (`osatura --version`, `/source`).

## Функции по области

Детали и точни опции: [docs/CLI_REFERENCE.md](docs/CLI_REFERENCE.md); што е делумно или недостасува: [docs/LIMITATIONS.md](docs/LIMITATIONS.md).

* **Модел на цртање.** Векторски патеки, пополнувања, контури (испрекинати линии, променлива ширина), линеарни и радијални градиенти, маски, режими на мешање, ефекти по слој (blur, сенка, нијанса, пополнување), слоеви со слики со mesh warp, течни metaballs, полигонски булови операции, детерминистички честички, мултиплан камера со зачувани кадри, длабочинска острина.
* **Ригирање.** Коски со директна кинематика; IK со две коски, мек, со истегнување и FABRIK; ограничувања, рестрикции, пружини; скининг со алатки за тежини; деформатори lattice, spine, morph, wobble и cage; mesh траса од алфа; warp пивоти и лепак; драјвери (лизгачи, џојстици, замена на поглед); сетови на кожи; авто-риг од имињата на слоевите; клипинг на очи; контејнери за распоред и региони за скролирање.
* **Анимација.** Клучеви со Bézier/чекор/пружина/отскокнување easing, изрази и водени канали, слоеви за префрлување, снимки (takes) и слоевит стек на клипови, претворање во loop и во место, заклучување на стапало, магнети, следење патека, idle и overlap генератори, физика на синџир/коса/ткаенина, lip-sync од аудио или транскрипт, движење на главата свесно за говорот, BVH retargeting, влез во живо (MIDI, глушец, gamepad, референтни точки од веб-камера што ги давате вие), аудио траки со сечење, избледување и мешање.
* **Извршна околина.** Машини на состојби со 1-D blend дрва, поврзување на податоци, физика на скролирање, ниво на детали со граница на грешка, Rhai sandbox за скриптирање, агентски (MCP) сервер врз patch операции.
* **Излез.** SVG, PNG, PNG секвенци и sprite sheets, GIF, APNG, MP4/WebM (преку ffmpeg), самостоен HTML плеер, Lottie и dotLottie, glTF 2.0 бинарен, OpenEXR/16-битен PNG, OCA; извоз со целна големина (`export-fit`). Увоз: SVG, OpenRaster, Lottie, BVH, PNG/GIF/APNG секвенци.
* **Алатки за квалитет.** `check`, `lint`, семантички `diff`, fuzzing на пози со топлински мапи, анимациски CI со перцептивен diff и златни кадри ([docs/CI.md](docs/CI.md)), контрола на верзии со семантичко спојување (`vcs`), безбедносни проверки за треперење и движење.
* **Студио.** Уредник во прелистувач што го служи CLI: gizmo на платното, временска линија, dope sheet и уредник на графикони, преклопи, палета на команди и кратенки, undo/redo, уредување од повеќе корисници во реално време со опционален токен и постојан дневник ([docs/STUDIO.md](docs/STUDIO.md)).
* **Библиотеки.** Стабилен Rust facade ([docs/API.md](docs/API.md)), C ABI ([docs/C_ABI.md](docs/C_ABI.md)), WebAssembly модул и JavaScript обвивка (изградени и тестирани под Node во CI, извршени само во headless Chromium; [docs/WASM.md](docs/WASM.md)), опционален wgpu рендерер.

## Брз почеток

Барања: неодамнешен стабилен Rust toolchain (или готова архива од делот [Преземање](#download): прескокнете ја линијата `cargo build` и користете го распакуваниот `osatura`). `ffmpeg` е потребен само за извоз во MP4/WebM и за mp3/ogg аудио; никогаш не се вклучува. Секоја команда подолу беше извршена за овој README (debug градба, Linux). Release градбите (`cargo build --release`) се многу побрзи за рендерирање и се користат на ист начин со `target/release`.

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

`voice.wav` е која било моно или стерео WAV датотека што ја обезбедувате вие. Студиото слуша само на `127.0.0.1` и ги одбива барањата за други имиња на хостови; за да го споделите, прво прочитајте го [docs/SECURITY.md](docs/SECURITY.md).

Користете ги библиотеките:

```sh
cargo build -p osatura-capi                      # target/debug/libosatura_capi.so and .a
gcc -std=c99 -o smoke osatura-capi/tests/smoke.c -Ltarget/debug -losatura_capi
LD_LIBRARY_PATH=target/debug ./smoke demo.json    # abi 1, 48 frames, 320x240, rc=0, checksum=...
```

Rust facade е `osatura_core::prelude` ([docs/API.md](docs/API.md)); повеќе примери во C и Python има во [docs/C_ABI.md](docs/C_ABI.md).

Тестови (околу 14 минути во debug градба на споделена машина; видете [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md)):

```sh
cargo test --workspace
cargo test --doc -p osatura-core
cargo test -p osatura-cli --test spdx_audit
```

## Структура на репозиториумот

| Патека | Содржина | Лиценца |
|---|---|---|
| `osatura-core/` | машината, формати, алатки, стабилен facade `api` | MPL-2.0 |
| `osatura-cli/` | бинарната датотека `osatura`, сервер на студиото и соработката, end-to-end и smoke тестови | AGPL-3.0-or-later |
| `osatura-gui/` | `osatura-studio`, студиото во прозорец (Windows и macOS; stub на Linux) | AGPL-3.0-or-later |
| `osatura-capi/` | C ABI (`osatura.h`, динамична и статична библиотека) | MPL-2.0 |
| `osatura-wasm/` | WebAssembly ABI, JavaScript обвивка, демо страница (гради се во CI) | MPL-2.0 |
| `osatura-gpu/` | опционален wgpu рендерер (не е член по default) | MPL-2.0 |
| `docs/` | документација (CC-BY-4.0) и генерирани датотеки на трети страни | CC-BY-4.0 |
| `.github/workflows/` | CI (`ci.yml`) и градби на изданија (`release.yml`) | MPL-2.0 |
| `scripts/` | `e2e.sh`, `licence-audit.sh` | MPL-2.0 |
| `LICENSES/`, `REUSE.toml`, `deny.toml` | текстови на лиценци, метаподатоци за лиценци, политика за зависности | - |
| `ROADMAP.md`, `FEATURES.md`, `CLEANROOM.md`, `LICENSING.md`, `TRADEMARK.md`, `CONTRIBUTING.md`, `CHANGELOG.md` | документи на проектот | CC-BY-4.0 |

## Карта на документацијата

Почнете од [docs/INDEX.md](docs/INDEX.md) (сите документи, публика, патеки на читање).

| Страница | За |
|---|---|
| [docs/GETTING_STARTED.md](docs/GETTING_STARTED.md) | прв проект, рендерирање, извоз |
| [docs/CLI_REFERENCE.md](docs/CLI_REFERENCE.md) | секоја команда и опција |
| [docs/STUDIO.md](docs/STUDIO.md) | уредникот во прелистувач |
| [docs/RIGGING_GUIDE.md](docs/RIGGING_GUIDE.md) | градење ригови |
| [docs/ANIMATION_GUIDE.md](docs/ANIMATION_GUIDE.md) | анимирање, клипови, физика, аудио |
| [docs/PROJECT_FORMAT.md](docs/PROJECT_FORMAT.md) | JSON форматот на проектот |
| [docs/EXPORT_FORMATS.md](docs/EXPORT_FORMATS.md) | што носи и што губи секој формат |
| [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) | дизајн и модули |
| [docs/GLOSSARY.md](docs/GLOSSARY.md) | поими |
| [docs/FAQ.md](docs/FAQ.md) | чести прашања |
| [docs/API.md](docs/API.md) | Rust facade 1.4 |
| [docs/C_ABI.md](docs/C_ABI.md) | C интерфејс |
| [docs/WASM.md](docs/WASM.md) | WebAssembly (гради се во CI, извршено само во headless Chromium) |
| [docs/CI.md](docs/CI.md) | анимациски CI |
| [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md) | градба, тест, конвенции, издание |
| [docs/SECURITY.md](docs/SECURITY.md) | модел на закани и зајакнување |
| [CODE_SIGNING_POLICY.md](CODE_SIGNING_POLICY.md) · [PRIVACY.md](PRIVACY.md) · [docs/UNINSTALL.md](docs/UNINSTALL.md) | политика за потпишување на кодот, приватност, деинсталирање |
| [docs/LIMITATIONS.md](docs/LIMITATIONS.md) | познати ограничувања |
| [docs/PATENT_NOTES.md](docs/PATENT_NOTES.md), [docs/THIRD_PARTY.md](docs/THIRD_PARTY.md), [docs/THIRD_PARTY_NOTICES.md](docs/THIRD_PARTY_NOTICES.md) | патенти, лиценци на зависности |
| [CHANGELOG.md](CHANGELOG.md), [ROADMAP.md](ROADMAP.md), [FEATURES.md](FEATURES.md) | историја, план и детален статус, матрица на функции |
| [CLEANROOM.md](CLEANROOM.md), [LICENSING.md](LICENSING.md), [TRADEMARK.md](TRADEMARK.md), [CONTRIBUTING.md](CONTRIBUTING.md) | потекло, лиценци, политика за името, правила за придонес |

## Резиме на лиценците

* **MPL-2.0** за библиотеките `osatura-core`, `osatura-capi`, `osatura-wasm`, `osatura-gpu` и за `scripts/`: можете да ги поврзете во сопствена програма, отворена или затворена; промените на тие датотеки мора да се објават под MPL.
* **AGPL-3.0-or-later** за `osatura-cli` (командната линија и студиото) и `osatura-gui` (прозорецот околу него). Ако го изменувате и им дозволите на други да комуницираат со него преку мрежа, делот 13 бара да им го понудите вашиот извор: `osatura studio --source-url URL` објавува каде е; `/source` и `osatura --version` ја носат понудата.
* **CC-BY-4.0** за документацијата и синтетичките асети (вклучувајќи го синтетичкиот модел за откривање лице).
* **Вашите проекти и рендери остануваат ваши.**
* Името и логото не се опфатени со овие лиценци ([TRADEMARK.md](TRADEMARK.md)). Патентниот статус не е оценет ([docs/PATENT_NOTES.md](docs/PATENT_NOTES.md)). Комерцијална или двојна лиценца за придонесен код не е можна без договор за лиценца на придонесувач, а таков не постои.
* Crate-ови од трети страни: 363 во инвентарот од 24 окт 2026 (сите платформи и цели заедно, што ги вклучува crate-овите само за Windows / macOS / Linux на прозорската апликација; една бинарна датотека содржи подмножество), сите пермисивни освен шест crate-ови со слаб copyleft MPL-2.0: `smartstring` зад опционалната функција `scripting`, и пет (`cssparser`, `cssparser-macros`, `dtoa-short`, `selectors`, `option-ext`) што може да ги повлече само прозорската апликација `osatura-gui` ([docs/THIRD_PARTY.md](docs/THIRD_PARTY.md)). ffmpeg никогаш не се вклучува.

Видете [COPYRIGHT](COPYRIGHT), [LICENSES/](LICENSES/) и [LICENSING.md](LICENSING.md). Ништо од ова не е правен совет; прегледот од адвокат сѐ уште е на чекање.

## Придонес

Придонесите се добредојдени под лиценцата на делот што го менуваат. Прочитајте [CONTRIBUTING.md](CONTRIBUTING.md) (секој commit бара линија `Signed-off-by`, DCO 1.1), [CLEANROOM.md](CLEANROOM.md) (имплементирајте само од јавни извори; не копирајте од сопственички или некомпатибилно лиценциран код) и [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md) (конвенции, контролна листа за нов модул, тестови). Добри први придонеси: поправка од [docs/LIMITATIONS.md](docs/LIMITATIONS.md), вистинско извршување на контролната листа за WebAssembly, тест на извршните датотеки за Windows / macOS на вистински десктоп, benchmark на вистински GPU.

Безбедносни проблеми: не отворајте јавен issue; следете го [docs/SECURITY.md](docs/SECURITY.md) дел 10.

## Поддршка

OSATURA го развива Alexandru-Ionuț Chiuță (Alexio). Ако ви е корисна, можете да ја поддржите работата:

* Buy Me a Coffee: <https://buymeacoffee.com/echo.of.the.strings>
* Patreon: <https://patreon.com/c/alexio_tf>

Контакт на одржувачот (го печати и `osatura --version`): alexio@trom.tf.

## Благодарност

* На авторите на јавните трудови и учебници што ги следат алгоритмите, именувани по модул во [CLEANROOM.md](CLEANROOM.md) (математика на Bézier и сплајнови, инверзна кинематика, linear-blend skinning, mean-value координати, прилагодување на криви и други).
* На отворените спецификации што OSATURA ги чита и пишува: SVG, OpenRaster, OCA, Lottie/dotLottie, glTF, APNG, WebM, OpenEXR, BVH, PNG, GIF.
* На Rust crate-овите врз кои се гради, наведени со нивните лиценци во [docs/THIRD_PARTY.md](docs/THIRD_PARTY.md), особено `tiny-skia`, `serde`, `png`, `zip`, `rhai` и `wgpu`.
* На секого што го поддржува проектот преку врските погоре.
