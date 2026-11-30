<!-- SPDX-License-Identifier: CC-BY-4.0 -->
<!-- Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio) -->
# OSATURA

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · **Српски** · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

**Languages:** [English](https://github.com/chiuta/osatura/blob/main/README.md) · [Română](https://github.com/chiuta/osatura/blob/main/README.ro.md) · [Français](https://github.com/chiuta/osatura/blob/main/README.fr.md) · [Italiano](https://github.com/chiuta/osatura/blob/main/README.it.md) · [Español](https://github.com/chiuta/osatura/blob/main/README.es.md) · [Português](https://github.com/chiuta/osatura/blob/main/README.pt.md) · [Deutsch](https://github.com/chiuta/osatura/blob/main/README.de.md) · [Magyar](https://github.com/chiuta/osatura/blob/main/README.hu.md)

**Погон за 2D векторски ригинг и анимацију у језику Rust: кости, IK, скининг, деформатори, извршно окружење машине стања, алатке за командну линију, студио у прегледачу и библиотеке за уградњу, све у једном радном простору.**

![Лик у бочном погледу са главом, ухом, репом, трупом, рукама са прстима, ногама и стопалима, који хода у месту по тлу које клизи уназад; стварни излаз команде osatura export на уграђеном демонстрационом пројекту](docs/img/walk.gif)

*Шта прави: уграђена особа која хода, извезена помоћу `osatura demo-person` и `osatura export` (цео пројекат је једна JSON датотека). Испробајте за два минута: [docs/GETTING_STARTED.md](docs/GETTING_STARTED.md).*

**[Политика потписивања кода](CODE_SIGNING_POLICY.md)** · [Приватност](PRIVACY.md) · [Преузимање](#download)

## Сажетак и филозофија

OSATURA вам омогућава да направите лик или сцену од векторских облика и слика, да их ригујете костима и ограничењима, анимирате кључевима, клиповима и физиком, и извезете као GIF, видео, Lottie, glTF, самосталан HTML репродуктор или интерактивно извршно окружење. Састоји се од малих, детерминистичких делова: исти пројекат и исто семе дају исте пикселе, сваки алат чита и пише документован JSON пројекат, а свака команда ради из терминала, па се анимација може скриптовати, прегледати, упоређивати и тестирати као изворни код.

Принципи који обликују пројекат:

* **Независна имплементација.** Написан на основу јавних спецификација, радова и уџбеничке математике. Спискови функција конкуренције коришћени су само за *обим*; ниједан туђ изворни код није копиран, а пројекат не чита нити пише ниједан власнички формат. То није стриктан поступак „чисте собе“ (clean-room) (види [CLEANROOM.md](CLEANROOM.md), укључујући његово обелодањивање истраживања) и није повезан са, изведен из нити компатибилан са Moho-ом или било којим другим комерцијалним производом. Код је углавном написан уз помоћ AI модела.
* **Искрен статус.** Свака функција је описана заједно са оним што *не* ради ([docs/LIMITATIONS.md](docs/LIMITATIONS.md), [ROADMAP.md](ROADMAP.md) одељак 9).
* **Безбедно по подразумеваној вредности.** Без паника на улазу, провере коначних вредности, ограничења ресурса, атомски упис, путање до средстава ограничене на фасциклу пројекта ([docs/SECURITY.md](docs/SECURITY.md)).
* **Прво отворени формати.** OpenRaster, OCA, SVG, Lottie, glTF, APNG, WebM, EXR; по дизајну без власничких формата датотека.
* **Мали отисак зависности** са политиком лиценци коју проверавају тестови и `cargo deny`.

## Статус

*Назив: пројекат се звао ARMATURA до 24. окт 2026. и преименован је у OSATURA након претраге заштићених знакова ([docs/LIMITATIONS.md](docs/LIMITATIONS.md) L-78). Репозиторијум и адреса сајта су такође преименовани (старе везе ка репозиторијуму се преусмеравају).*

> **Алфа. Последње објављено претходно издање: `v0.1.0-alpha.5`.** Извршне датотеке за Windows x86-64, macOS arm64 и Linux x86-64 и WebAssembly модул гради GitHub Actions и прилаже *нацрту* претходног издања на <https://github.com/chiuta/osatura/releases> (нацрт је видљив само власнику док га ручно не објави). Сви crate-ови су и даље верзије `0.1.0`; „v0.5 / v0.6 / v0.7“ су *нивои функција* у историји, а не бројеви издања ([CHANGELOG.md](CHANGELOG.md)).
>
> | Проверено | Није проверено |
> |---|---|
> | **Локално (Linux x86-64, 24. окт 2026):** 1343 теста команде `cargo test --workspace --exclude osatura-gpu --exclude osatura-gui` плус 19 doc-тестова пролази (GPU crate захтева адаптер, а crate прозора радну површину; пре овога је број са GPU crate-ом био 1368). **На GitHub Actions (24. окт 2026, toolchain 1.97.0):** скуп тестова и `clippy -D warnings` пролазе на Linux-у, macOS-у (arm64) и Windows-у; `cargo deny` и `reuse lint` пролазе; WebAssembly модул се гради за `wasm32-unknown-unknown`, а тест омотача пролази над стварним модулом под Node 20; извршне датотеке издања пролазе димни тест (`--version`, `demo`, `check`, `render`), а `osatura-studio --selftest` ради на Windows-у и macOS-у. Пет димних тестова студија у headless Chromium-у пролази локално (CI их не покреће); CLI, Rust фасада и C ABI (такође под ASan/UBSan) покренути су са примерима из документације | **Ниједна особа није користила извршне датотеке на стварној радној површини Windows-а или macOS-а**: покретач двоструким кликом за Windows и прозорска апликација `osatura-studio` (WebView2 / WKWebView) само су компајлирани и самотестирани у CI-ју; извршне датотеке **нису потписане кодом** (SmartScreen „Unknown publisher“, macOS Gatekeeper); Linux извршна датотека изграђена је само на Ubuntu извршиоцу (runner); **WebAssembly модул је покретан само у headless Chromium-у** (Firefox и Safari нису испробани; око 73 ms по кадру 640x480 без GPU-а); студио никада није користила особа у продукцији, нити у прегледачу који није Chromium; никада није коришћен прави GPU (само софтверски адаптер), веб-камера, фотографија или датотека снимања покрета; без безбедносне ревизије, прегледа од стране правника или претраге патената |
>
> Прочитајте [docs/LIMITATIONS.md](docs/LIMITATIONS.md) (78 нумерисаних ограничења са озбиљношћу и заобилазним решењем) пре него што се ослоните на било шта.

## Демо уживо и примери анимације

* **Демо уживо (у прегледачу, хостован): планиран.** Данас не постоји хостовани демо нити веб-адреса на коју би се упутило. До тада студио можете испробати локално (`osatura studio demo.json --port 8080`, види Брзи почетак) или, када издање постоји, помоћу архиве `osatura-web.tar.gz`; WebAssembly демо страница је до сада учитана само у headless Chromium-у без датотеке `.wasm` ([docs/WASM.md](docs/WASM.md)), зато не очекујте проверен приказ у прегледачу.
* **Примери анимације који постоје у овом репозиторијуму** (проверени у списку датотека, нису поново рендеровани у овом прегледу):
  * [`docs/img/walk.gif`](docs/img/walk.gif): уграђена особа која хода, стваран излаз команде `osatura export` (слика на врху ове странице); [`docs/img/walk-cycle.png`](docs/img/walk-cycle.png): исти циклус као табла.
  * [`docs/examples/pip.svg`](docs/examples/pip.svg) и [`docs/examples/pip-rig.rhai`](docs/examples/pip-rig.rhai): цртеж и скрипта која га ригује и даје му циклус ходања, коришћени корак по корак у [docs/TUTORIAL_SVG.md](docs/TUTORIAL_SVG.md) (резултат: [`docs/img/tutorial-svg-walk.png`](docs/img/tutorial-svg-walk.png)).
  * `osatura demo` (демо рига, 48 кадрова) и `osatura demo-fx` (течност, булове операције, честице) стварају пројектне датотеке које можете сами рендеровати и извозити.
  * Још примера анимације: још нису додати (планирано).

## Зрелост: одакле почети

OSATURA има далеко више функција него што једна особа може да потврди. Ова табела показује где аутор прво улаже напор. **То је намера, а не гаранција квалитета: ниједан аниматор осим аутора до сада није користио ништа од тога** ([docs/LIMITATIONS.md](docs/LIMITATIONS.md)).

| Ниво | Шта | Шта значи |
|---|---|---|
| Језгро | Формат пројекта, кости, IK, скининг, кључеви и ублажавање, рендеровање, извоз у GIF, PNG, SVG, Lottie и HTML, командна линија `osatura`, основе студија | Поправља се прво, покривено највише тестова, почните овде ([туторијал](docs/TUTORIAL_SVG.md)) |
| Подржано | Деформатори, физика, машине стања, увоз SVG-а и OpenRaster-а, C библиотека, WebAssembly модул | Ради у тестовима; мање очију га је видело |
| Експериментално | Ретаргетирање снимања покрета, синхронизација усана и говор, детекција лица, улаз уживо, сарадња, контрола верзија, извоз циљане величине, ниво детаља, GPU рендеровање | Очекујте оштре ивице и промене; још не градите на томе |

## Преузимање

Унапред изграђене архиве, када власник објави нацрт издања, налазе се на [страници издања](https://github.com/chiuta/osatura/releases) пројекта. **[Политика потписивања кода](CODE_SIGNING_POLICY.md)** · [Приватност](PRIVACY.md) (програми не шаљу ништа преко мреже осим ако то не затражите) · [Деинсталација](docs/UNINSTALL.md) · [Провера преузимања](docs/VERIFY_DOWNLOADS.md)

| Архива | Садржај |
|---|---|
| `osatura-windows-x86_64.zip` | `osatura.exe` (командна линија + сервер студија), `osatura-studio.exe` (прозорска апликација), C библиотека и заглавље, лиценце, обавештења трећих страна |
| `osatura-macos-arm64.tar.gz` | `osatura`, `osatura-studio` (само Apple-silicon), C библиотека и заглавље, лиценце, обавештења |
| `osatura-linux-x86_64.tar.gz` | `osatura`, C библиотека и заглавље, лиценце, обавештења (без прозорске апликације: користите `osatura studio` и прегледач); потребан glibc 2.35+ (Ubuntu 22.04+, Debian 12+, Fedora 36+) |
| `osatura-linux-x86_64-musl.tar.gz` | статички `osatura` (musl libc, без потребе за системским библиотекама) за старије дистрибуције као што су RHEL/Rocky/Alma 8 и 9, Debian 10 и 11, Ubuntu 20.04; без C библиотеке; око 5-50 % спорији од glibc верзије. **Није у alpha.4**: почиње са следећим издањем |
| `osatura-web.tar.gz` | `osatura_wasm.wasm`, `osatura.js`, демо `index.html` (покретано само у headless Chromium-у, види [docs/WASM.md](docs/WASM.md)) |
| `SHA256SUMS.txt` | проверите свако преузимање према њему |
| `*.sigstore.json` | Sigstore потпис сваке датотеке ([docs/VERIFY_DOWNLOADS.md](docs/VERIFY_DOWNLOADS.md)) |

* **Windows:** двапут кликните `osatura.exe` да створите `Documents\OSATURA\first-rig.json` (демо особе која хода: глава са ухом, шаке са прстима, стопала са прстима на ногама) и отворите студио у прегледачу, или двапут кликните `osatura-studio.exe` за сопствени прозор. Оба програма још нису потписана Authenticode-ом ([Политика потписивања кода](CODE_SIGNING_POLICY.md)): у SmartScreen-у изаберите *More info*, па *Run anyway*. Ништа се не инсталира: да бисте уклонили OSATURA, обришите фасциклу и датотеке наведене у [docs/UNINSTALL.md](docs/UNINSTALL.md). Види [docs/GETTING_STARTED.md](docs/GETTING_STARTED.md).
* **macOS:** први пут одобрите програм у *System Settings > Privacy & Security*.
* **Извор:** свака архива именује комит из ког је изграђена; AGPL делови се служе са својом понудом извора (`osatura --version`, `/source`).

## Функције по областима

Детаљи и тачне опције: [docs/CLI_REFERENCE.md](docs/CLI_REFERENCE.md); шта је делимично или недостаје: [docs/LIMITATIONS.md](docs/LIMITATIONS.md).

* **Модел цртања.** Векторске путање, испуне, потези (испрекидани, променљиве ширине), линеарни и радијални градијенти, маске, режими мешања, ефекти по слоју (замућење, сенка, тонирање, испуна), слојеви слика са деформацијом мрежице, течни метабалови, полигонске булове операције, детерминистичке честице, мултипланска камера са сачуваним кадровима, дубинска оштрина.
* **Ригинг.** Кости са директном кинематиком; двокоштани, меки, растегљиви и FABRIK IK; ограничења, констрејнти, опруге; скининг са алаткама за тежине; деформатори решетке, кичме, морфа, њихања и кавеза; праћење мрежице из алфа канала; стожери деформације и лепак; драјвери (клизачи, џојстици, замена погледа); скупови скинова; ауто-риг из имена слојева; исецање очију; контејнери распореда и области померања.
* **Анимација.** Кључеви са Безијеовим/степенастим/опружним/одскочним ублажавањем, изрази и вођени канали, слојеви-прекидачи, снимци (takes) и слојевити стек клипова, претварање у петљу и у место, закључавање стопала, магнети, праћење путање, генератори мировања и преклапања, физика ланца/косе/тканине, синхронизација усана из звука или транскрипта, покрети главе свесни говора, BVH ретаргетирање, улаз уживо (MIDI, миш, џојпед, оријентири веб-камере које ви достављате), звучни записи са исецањем, утишавањем и мешањем.
* **Извршно окружење.** Машине стања са 1-D стаблима мешања, повезивање података, физика померања, ниво детаља са границом грешке, Rhai скриптно окружење у пешчанику, агентски (MCP) сервер над операцијама закрпа.
* **Излаз.** SVG, PNG, PNG секвенце и спрајт листови, GIF, APNG, MP4/WebM (преко ffmpeg-а), самосталан HTML репродуктор, Lottie и dotLottie, glTF 2.0 бинарни, OpenEXR/16-битни PNG, OCA; извоз циљане величине (`export-fit`). Увоз: SVG, OpenRaster, Lottie, BVH, PNG/GIF/APNG секвенце.
* **Алатке за квалитет.** `check`, `lint`, семантички `diff`, насумично тестирање (fuzzing) поза са топлотним мапама, анимацијски CI са перцептивним поређењем и златним кадровима ([docs/CI.md](docs/CI.md)), контрола верзија са семантичким спајањем (`vcs`), безбедносне провере треперења и кретања.
* **Студио.** Уређивач у прегледачу који служи CLI: гизмои на платну, временска линија, dope sheet и уређивач графикона, преклопи, палета команди и пречице, опозови/понови, уређивање више корисника у реалном времену са опционим токеном и трајним логом ([docs/STUDIO.md](docs/STUDIO.md)).
* **Библиотеке.** Стабилна Rust фасада ([docs/API.md](docs/API.md)), C ABI ([docs/C_ABI.md](docs/C_ABI.md)), WebAssembly модул и JavaScript омотач (грађен и тестиран под Node-ом у CI-ју, покретан само у headless Chromium-у; [docs/WASM.md](docs/WASM.md)), опциони wgpu рендерер.

## Брзи почетак

Захтеви: недавни стабилни Rust toolchain (или унапред изграђена архива из одељка [Преузимање](#download): прескочите линију `cargo build` и користите распаковани `osatura`). `ffmpeg` је потребан само за извоз MP4/WebM и за mp3/ogg звук; никада се не прилаже. Свака команда испод покренута је за овај README (debug градња, Linux). Release градње (`cargo build --release`) су знатно брже за рендеровање и користе се на исти начин са `target/release`.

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

`voice.wav` је било која моно или стерео WAV датотека коју ви доставите. Студио слуша само на `127.0.0.1` и одбија захтеве за друга имена домаћина; да бисте га делили, прво прочитајте [docs/SECURITY.md](docs/SECURITY.md).

Користите библиотеке:

```sh
cargo build -p osatura-capi                      # target/debug/libosatura_capi.so and .a
gcc -std=c99 -o smoke osatura-capi/tests/smoke.c -Ltarget/debug -losatura_capi
LD_LIBRARY_PATH=target/debug ./smoke demo.json    # abi 1, 48 frames, 320x240, rc=0, checksum=...
```

Rust фасада је `osatura_core::prelude` ([docs/API.md](docs/API.md)); више C и Python примера налази се у [docs/C_ABI.md](docs/C_ABI.md).

Тестови (око 14 минута у debug градњи на дељеној машини; види [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md)):

```sh
cargo test --workspace
cargo test --doc -p osatura-core
cargo test -p osatura-cli --test spdx_audit
```

## Структура репозиторијума

| Путања | Садржај | Лиценца |
|---|---|---|
| `osatura-core/` | погон, формати, алатке, стабилна фасада `api` | MPL-2.0 |
| `osatura-cli/` | извршна датотека `osatura`, студио и сервер за сарадњу, end-to-end и димни тестови | AGPL-3.0-or-later |
| `osatura-gui/` | `osatura-studio`, студио у изворном прозору (Windows и macOS; заглушка на Linux-у) | AGPL-3.0-or-later |
| `osatura-capi/` | C ABI (`osatura.h`, дељена и статичка библиотека) | MPL-2.0 |
| `osatura-wasm/` | WebAssembly ABI, JavaScript омотач, демо страница (гради се у CI-ју) | MPL-2.0 |
| `osatura-gpu/` | опциони wgpu рендерер (није подразумевани члан) | MPL-2.0 |
| `docs/` | документација (CC-BY-4.0) и генерисане датотеке трећих страна | CC-BY-4.0 |
| `.github/workflows/` | CI (`ci.yml`) и градње издања (`release.yml`) | MPL-2.0 |
| `scripts/` | `e2e.sh`, `licence-audit.sh` | MPL-2.0 |
| `LICENSES/`, `REUSE.toml`, `deny.toml` | текстови лиценци, метаподаци лиценци, политика зависности | - |
| `ROADMAP.md`, `FEATURES.md`, `CLEANROOM.md`, `LICENSING.md`, `TRADEMARK.md`, `CONTRIBUTING.md`, `CHANGELOG.md` | документи пројекта | CC-BY-4.0 |

## Мапа документације

Почните од [docs/INDEX.md](docs/INDEX.md) (сви документи, публика, путање читања).

| Страница | За |
|---|---|
| [docs/GETTING_STARTED.md](docs/GETTING_STARTED.md) | први пројекат, рендеровање, извоз |
| [docs/CLI_REFERENCE.md](docs/CLI_REFERENCE.md) | свака команда и опција |
| [docs/STUDIO.md](docs/STUDIO.md) | уређивач у прегледачу |
| [docs/RIGGING_GUIDE.md](docs/RIGGING_GUIDE.md) | прављење ригова |
| [docs/ANIMATION_GUIDE.md](docs/ANIMATION_GUIDE.md) | анимирање, клипови, физика, звук |
| [docs/PROJECT_FORMAT.md](docs/PROJECT_FORMAT.md) | JSON формат пројекта |
| [docs/EXPORT_FORMATS.md](docs/EXPORT_FORMATS.md) | шта сваки формат носи, а шта одбацује |
| [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) | дизајн и модули |
| [docs/GLOSSARY.md](docs/GLOSSARY.md) | појмови |
| [docs/FAQ.md](docs/FAQ.md) | уобичајена питања |
| [docs/API.md](docs/API.md) | Rust фасада 1.4 |
| [docs/C_ABI.md](docs/C_ABI.md) | C интерфејс |
| [docs/WASM.md](docs/WASM.md) | WebAssembly (гради се у CI-ју, покреће само у headless Chromium-у) |
| [docs/CI.md](docs/CI.md) | анимацијски CI |
| [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md) | градња, тестирање, конвенције, издање |
| [docs/SECURITY.md](docs/SECURITY.md) | модел претњи и ојачавање |
| [CODE_SIGNING_POLICY.md](CODE_SIGNING_POLICY.md) · [PRIVACY.md](PRIVACY.md) · [docs/UNINSTALL.md](docs/UNINSTALL.md) | политика потписивања кода, приватност, деинсталација |
| [docs/LIMITATIONS.md](docs/LIMITATIONS.md) | позната ограничења |
| [docs/PATENT_NOTES.md](docs/PATENT_NOTES.md), [docs/THIRD_PARTY.md](docs/THIRD_PARTY.md), [docs/THIRD_PARTY_NOTICES.md](docs/THIRD_PARTY_NOTICES.md) | патенти, лиценце зависности |
| [CHANGELOG.md](CHANGELOG.md), [ROADMAP.md](ROADMAP.md), [FEATURES.md](FEATURES.md) | историја, план и детаљан статус, матрица функција |
| [CLEANROOM.md](CLEANROOM.md), [LICENSING.md](LICENSING.md), [TRADEMARK.md](TRADEMARK.md), [CONTRIBUTING.md](CONTRIBUTING.md) | порекло, лиценце, политика назива, правила доприноса |

## Резиме лиценци

* **MPL-2.0** за библиотеке `osatura-core`, `osatura-capi`, `osatura-wasm`, `osatura-gpu` и за `scripts/`: можете их повезати у свој програм, отворен или затворен; измене тих датотека морају бити објављене под MPL-ом.
* **AGPL-3.0-or-later** за `osatura-cli` (командна линија и студио) и `osatura-gui` (прозор око њега). Ако га измените и омогућите другима да комуницирају са њим преко мреже, одељак 13 захтева да им понудите свој извор: `osatura studio --source-url URL` објављује где се налази; `/source` и `osatura --version` носе понуду.
* **CC-BY-4.0** за документацију и синтетичка средства (укључујући синтетички модел детектора лица).
* **Ваши пројекти и рендеровања остају ваши.**
* Назив и логотип нису обухваћени овим лиценцама ([TRADEMARK.md](TRADEMARK.md)). Статус патената није процењен ([docs/PATENT_NOTES.md](docs/PATENT_NOTES.md)). Комерцијална или дуална лиценца за допринети код није могућа без уговора о лиценци сарадника, а такав уговор не постоји.
* Crate-ови трећих страна: 363 у инвентару од 24. окт 2026. (све платформе и циљеви заједно, што укључује crate-ове прозорске апликације само за Windows / macOS / Linux; појединачна извршна датотека садржи подскуп), сви пермисивни осим шест crate-ова са слабим копилефтом MPL-2.0: `smartstring` иза опционе функције `scripting`, и пет (`cssparser`, `cssparser-macros`, `dtoa-short`, `selectors`, `option-ext`) које може да повуче само прозорска апликација `osatura-gui` ([docs/THIRD_PARTY.md](docs/THIRD_PARTY.md)). ffmpeg се никада не прилаже.

Види [COPYRIGHT](COPYRIGHT), [LICENSES/](LICENSES/) и [LICENSING.md](LICENSING.md). Ништа од овога није правни савет; преглед од стране правника још је на чекању.

## Допринос

Доприноси су добродошли под лиценцом дела који мењају. Прочитајте [CONTRIBUTING.md](CONTRIBUTING.md) (сваки комит захтева линију `Signed-off-by`, DCO 1.1), [CLEANROOM.md](CLEANROOM.md) (имплементирајте само из јавних извора; не копирајте из власничког или некомпатибилно лиценцираног кода) и [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md) (конвенције, контролна листа за нови модул, тестови). Добри први доприноси: исправка из [docs/LIMITATIONS.md](docs/LIMITATIONS.md), стварно извођење контролне листе за WebAssembly, тест извршних датотека за Windows / macOS на стварној радној површини, мерење на правом GPU-у.

Безбедносни проблеми: не отварајте јавну пријаву; следите [docs/SECURITY.md](docs/SECURITY.md) одељак 10.

## Подршка

OSATURA развија Alexandru-Ionuț Chiuță (Alexio). Ако вам је користан, можете подржати рад:

* Buy Me a Coffee: <https://buymeacoffee.com/echo.of.the.strings>
* Patreon: <https://patreon.com/c/alexio_tf>

Контакт одржаваоца (исписује га и `osatura --version`): alexio@trom.tf.

## Захвалнице

* Ауторима јавних радова и уџбеника које алгоритми прате, наведеним по модулима у [CLEANROOM.md](CLEANROOM.md) (Безијеова и сплајн математика, инверзна кинематика, линеарни скининг мешањем, координате средње вредности, прилагођавање кривих и друго).
* Отвореним спецификацијама које OSATURA чита и пише: SVG, OpenRaster, OCA, Lottie/dotLottie, glTF, APNG, WebM, OpenEXR, BVH, PNG, GIF.
* Rust crate-овима на којима је изграђен, наведеним са њиховим лиценцама у [docs/THIRD_PARTY.md](docs/THIRD_PARTY.md), нарочито `tiny-skia`, `serde`, `png`, `zip`, `rhai` и `wgpu`.
* Свима који подржавају пројекат путем горњих веза.
