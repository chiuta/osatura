<!-- SPDX-License-Identifier: CC-BY-4.0 -->
<!-- Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio) -->
# OSATURA

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · **Esperanto** · [Latina](README.la.md)

**Languages:** [English](https://github.com/chiuta/osatura/blob/main/README.md) · [Română](https://github.com/chiuta/osatura/blob/main/README.ro.md) · [Français](https://github.com/chiuta/osatura/blob/main/README.fr.md) · [Italiano](https://github.com/chiuta/osatura/blob/main/README.it.md) · [Español](https://github.com/chiuta/osatura/blob/main/README.es.md) · [Português](https://github.com/chiuta/osatura/blob/main/README.pt.md) · [Deutsch](https://github.com/chiuta/osatura/blob/main/README.de.md) · [Magyar](https://github.com/chiuta/osatura/blob/main/README.hu.md)

**Motoro por 2D-vektora skeletigo kaj animacio en Rust: ostoj, inversa kinematiko (IK), haŭtumado, deformiloj, rultempo de stata maŝino, komandlinia ilaro, retumila studio kaj enigeblaj bibliotekoj, ĉio en unu laborspaco.**

![Flanke vidata figuro kun kapo, orelo, korbo, trunko, brakoj kun fingroj, kruroj kaj piedoj, marŝanta surloke sur grundo, kiu ruliĝas preter ĝi; la reala eligo de osatura export sur la enkonstruita demonstra projekto](docs/img/walk.gif)

*Kion ĝi kreas: la enkonstruita marŝanta persono, eksportita per `osatura demo-person` kaj `osatura export` (la tuta projekto estas unu JSON-dosiero). Provu ĝin en du minutoj: [docs/GETTING_STARTED.md](docs/GETTING_STARTED.md).*

**[Politiko pri kodsubskribo](CODE_SIGNING_POLICY.md)** · [Privateco](PRIVACY.md) · [Elŝuti](#download)

## Resumo kaj filozofio

OSATURA lasas vin konstrui figuron aŭ scenon el vektoraj formoj kaj bildoj, skeletigi ĝin per ostoj kaj limigoj, animacii ĝin per ŝlosiloj, klipoj kaj fiziko, kaj eligi ĝin kiel GIF, videon, Lottie, glTF, memstaran HTML-ludilon aŭ interagan rultempon. Ĝi konsistas el malgrandaj, determinismaj pecoj: sama projekto kaj sama semo donas samajn pikselojn, ĉiu ilo legas kaj skribas dokumentitan JSON-projekton, kaj ĉiu komando funkcias el terminalo, tiel ke animacio povas esti programita, reviziata, komparata (diff) kaj testata kiel fontkodo.

Principoj, kiuj formas la projekton:

* **Sendependa realigo.** Skribita laŭ publikaj specifoj, artikoloj kaj lernolibra matematiko. Funkciaj listoj de konkurantoj estis konsultitaj pri la *amplekso*; neniu fontkodo de triaj partioj estis kopiita, kaj la projekto nek legas nek skribas ian proprietan formaton. Ĝi ne estas strikta "clean-room" procezo (vidu [CLEANROOM.md](CLEANROOM.md), inkluzive de ĝia malkaŝo pri esplorado) kaj ĝi ne estas ligita kun, derivita de aŭ kongrua kun Moho aŭ ia alia komerca produkto. La kodo estis plejparte verkita per artefarita inteligenteco.
* **Honesta stato.** Ĉiu funkcio estas priskribita kune kun tio, kion ĝi *ne* faras ([docs/LIMITATIONS.md](docs/LIMITATIONS.md), [ROADMAP.md](ROADMAP.md) sekcio 9).
* **Sekura laŭ defaŭlto.** Neniuj panikoj pro enigo, kontroloj de finiaj valoroj, rimedaj limoj, atomaj skribadoj, rimedaj vojoj limigitaj al la projekta dosierujo ([docs/SECURITY.md](docs/SECURITY.md)).
* **Malfermaj formatoj unue.** OpenRaster, OCA, SVG, Lottie, glTF, APNG, WebM, EXR; neniuj proprietaj dosierformatoj laŭ dezajno.
* **Malgranda dependeca spuro** kun licenca politiko kontrolata per testoj kaj `cargo deny`.

## Stato

*Nomo: la projekto nomiĝis ARMATURA ĝis la 24-a de oktobro 2026 kaj estis renomita OSATURA post serĉo de varmarkoj ([docs/LIMITATIONS.md](docs/LIMITATIONS.md) L-78). La deponejo kaj la retejo-adreso ankaŭ estis renomitaj (malnovaj ligiloj al la deponejo plusendas).*

> **Alfa. Plej nova publikigita antaŭeldono: `v0.1.0-alpha.5`.** La plenumeblaj dosieroj por Windows x86-64, macOS arm64 kaj Linux x86-64 kaj la WebAssembly-modulo estas konstruitaj de GitHub Actions kaj almetitaj al *malneta* antaŭeldono ĉe <https://github.com/chiuta/osatura/releases> (malneto estas videbla nur al la posedanto ĝis ĝi estas mane publikigita). Ĉiuj kestoj (crates) ankoraŭ havas version `0.1.0`; "v0.5 / v0.6 / v0.7" estas *funkciaj niveloj* en la historio, ne eldononumeroj ([CHANGELOG.md](CHANGELOG.md)).
>
> | Kontrolita | Ne kontrolita |
> |---|---|
> | **Loke (Linux x86-64, 24 okt 2026):** 1343 testoj de `cargo test --workspace --exclude osatura-gpu --exclude osatura-gui` plus 19 dok-testoj sukcesas (la GPU-kesto bezonas adaptilon kaj la fenestra kesto labortablon; antaŭ tio la nombro inkluzive de la GPU-kesto estis 1368). **Ĉe GitHub Actions (24 okt 2026, ilaro 1.97.0):** la testaro kaj `clippy -D warnings` sukcesas sur Linux, macOS (arm64) kaj Windows; `cargo deny` kaj `reuse lint` sukcesas; la WebAssembly-modulo konstruiĝas por `wasm32-unknown-unknown` kaj la testo de la ĉirkaŭaĵo sukcesas kontraŭ la reala modulo sub Node 20; la eldonaj binaroj trapasas fumtestojn (`--version`, `demo`, `check`, `render`) kaj `osatura-studio --selftest` funkcias sur Windows kaj macOS. Kvin fumtestoj de la studio per senkapa Chromium sukcesas loke (CI ne rulas ilin); la CLI, la Rust-fasado kaj la C ABI (ankaŭ sub ASan/UBSan) estis rulitaj kun la ekzemploj en la dokumentaro | **Neniu persono uzis la plenumeblajn dosierojn sur reala Windows- aŭ macOS-labortablo**: la Windows-lanĉilo per duobla alklako kaj la fenestra aplikaĵo `osatura-studio` (WebView2 / WKWebView) estis nur kompilitaj kaj mem-testitaj en CI; la binaroj **ne estas kodsubskribitaj** (SmartScreen "Nekonata eldonanto", macOS Gatekeeper); la Linux-binaro estis konstruita nur sur Ubuntu-kuranto; **la WebAssembly-modulo estis rulita nur en senkapa Chromium** (Firefox kaj Safari ne estis provitaj; ĉirkaŭ 73 ms por 640x480-kadro sen GPU); la studio neniam estis uzata de persono en produktado, nek en retumilo alia ol Chromium; neniu reala GPU (nur programara adaptilo), retkamerao, fotaĵo aŭ moviĝkaptada dosiero iam estis uzita; neniu sekureca revizio, jura revizio aŭ patenta serĉo |
>
> Legu [docs/LIMITATIONS.md](docs/LIMITATIONS.md) (78 numeritaj limoj kun severeco kaj solvo) antaŭ ol vi dependu de io ajn.

## Viva demonstraĵo kaj animaciaj ekzemploj

* **Viva demonstraĵo (en la retumilo, gastigita): planita.** Hodiaŭ ne ekzistas gastigita demonstraĵo kaj neniu reta adreso, al kiu montri. Ĝis tiam vi povas provi la studion loke (`osatura studio demo.json --port 8080`, vidu Rapidan komencon) aŭ, kiam eldono ekzistos, per la arĥivo `osatura-web.tar.gz`; la WebAssembly-demonstra paĝo ĝis nun estis ŝargita nur en senkapa Chromium sen la dosiero `.wasm` ([docs/WASM.md](docs/WASM.md)), do ne atendu kontrolitan bildigon en la retumilo.
* **Animaciaj ekzemploj, kiuj ekzistas en ĉi tiu deponejo** (kontrolitaj en la dosierlisto, ne re-bildigitaj en ĉi tiu revizio):
  * [`docs/img/walk.gif`](docs/img/walk.gif): la enkonstruita marŝanta persono, reala eligo de `osatura export` (la bildo supre en ĉi tiu paĝo); [`docs/img/walk-cycle.png`](docs/img/walk-cycle.png): la sama ciklo kiel folio.
  * [`docs/examples/pip.svg`](docs/examples/pip.svg) kaj [`docs/examples/pip-rig.rhai`](docs/examples/pip-rig.rhai): desegnaĵo kaj la skripto, kiu skeletigas ĝin kaj donas al ĝi marŝan ciklon, uzataj paŝo post paŝo en [docs/TUTORIAL_SVG.md](docs/TUTORIAL_SVG.md) (rezulto: [`docs/img/tutorial-svg-walk.png`](docs/img/tutorial-svg-walk.png)).
  * `osatura demo` (skeleta demonstraĵo, 48 kadroj) kaj `osatura demo-fx` (likvo, buleaj operacioj, partikloj) generas projektajn dosierojn, kiujn vi mem povas bildigi kaj eksporti.
  * Pliaj animaciaj ekzemploj: ankoraŭ ne aldonitaj (planitaj).

## Matureco: kie komenci

OSATURA havas multe pli da funkcioj ol unu persono povas validigi. Ĉi tiu tabelo diras, kie la aŭtoro unue metas la penon. **Ĝi estas intenco, ne garantio de kvalito: neniu animaciisto krom la aŭtoro ankoraŭ uzis ion el ĝi** ([docs/LIMITATIONS.md](docs/LIMITATIONS.md)).

| Nivelo | Kio | Kion ĝi signifas |
|---|---|---|
| Kerna | Projekta formato, ostoj, IK, haŭtumado, ŝlosiloj kaj moligo (easing), bildigo, eksporto al GIF, PNG, SVG, Lottie kaj HTML, la komandlinio `osatura`, la bazaĵoj de la studio | Riparata unue, kovrita de la plej multaj testoj, komencu ĉi tie ([lernilo](docs/TUTORIAL_SVG.md)) |
| Subtenata | Deformiloj, fiziko, statmaŝinoj, importo de SVG kaj OpenRaster, la C-biblioteko, la WebAssembly-modulo | Funkcias en testoj; malpli da okuloj sur ĝi |
| Eksperimenta | Retargeto de moviĝkaptado, lipsinkronigo kaj parolo, vizaĝdetekto, viva enigo, kunlaboro, versikontrolo, grandec-celita eksporto, nivelo de detalo, GPU-bildigo | Atendu malglatajn randojn kaj ŝanĝojn; ankoraŭ ne konstruu sur ĝi |

## Elŝuti

Prefabrikitaj arĥivoj, post kiam la posedanto publikigis la malnetan eldonon, troviĝas ĉe la [Eldona paĝo](https://github.com/chiuta/osatura/releases) de la projekto. **[Politiko pri kodsubskribo](CODE_SIGNING_POLICY.md)** · [Privateco](PRIVACY.md) (la programoj sendas nenion tra la reto krom se vi petas tion) · [Malinstali](docs/UNINSTALL.md) · [Kontroli elŝuton](docs/VERIFY_DOWNLOADS.md)

| Arĥivo | Enhavo |
|---|---|
| `osatura-windows-x86_64.zip` | `osatura.exe` (komandlinio + studia servilo), `osatura-studio.exe` (fenestra aplikaĵo), C-biblioteko kaj kapdosiero, licencoj, avizoj pri triaj partioj |
| `osatura-macos-arm64.tar.gz` | `osatura`, `osatura-studio` (nur Apple-silicio), C-biblioteko kaj kapdosiero, licencoj, avizoj |
| `osatura-linux-x86_64.tar.gz` | `osatura`, C-biblioteko kaj kapdosiero, licencoj, avizoj (neniu fenestra aplikaĵo: uzu `osatura studio` kaj retumilon); bezonas glibc 2.35+ (Ubuntu 22.04+, Debian 12+, Fedora 36+) |
| `osatura-linux-x86_64-musl.tar.gz` | statika `osatura` (musl libc, neniuj sistemaj bibliotekoj necesaj) por pli malnovaj distribuoj kiel RHEL/Rocky/Alma 8 kaj 9, Debian 10 kaj 11, Ubuntu 20.04; neniu C-biblioteko; ĉirkaŭ 5-50 % pli malrapida ol la glibc-konstruo. **Ne en alpha.4**: ĝi komenciĝas kun la venonta eldono |
| `osatura-web.tar.gz` | `osatura_wasm.wasm`, `osatura.js`, demonstra `index.html` (rulita nur en senkapa Chromium, vidu [docs/WASM.md](docs/WASM.md)) |
| `SHA256SUMS.txt` | kontrolu ĉiun elŝuton kontraŭ ĝi |
| `*.sigstore.json` | Sigstore-subskribo de ĉiu dosiero ([docs/VERIFY_DOWNLOADS.md](docs/VERIFY_DOWNLOADS.md)) |

* **Windows:** duoble alklaku `osatura.exe` por krei `Documents\OSATURA\first-rig.json` (la demonstraĵo de la marŝanta persono: kapo kun orelo, manoj kun fingroj, piedoj kun piedfingroj) kaj malfermi la studion en via retumilo, aŭ duoble alklaku `osatura-studio.exe` por propra fenestro. Ambaŭ programoj ankoraŭ ne estas subskribitaj per Authenticode ([Politiko pri kodsubskribo](CODE_SIGNING_POLICY.md)): elektu *More info* kaj poste *Run anyway* en SmartScreen. Nenio estas instalata: por forigi OSATURA forigu la dosierujon kaj la dosierojn en [docs/UNINSTALL.md](docs/UNINSTALL.md). Vidu [docs/GETTING_STARTED.md](docs/GETTING_STARTED.md).
* **macOS:** aprobu la programon en *System Settings > Privacy & Security* la unuan fojon.
* **Fonto:** ĉiu arĥivo nomas la enmetaĵon (commit), el kiu ĝi estis konstruita; la AGPL-partoj estas servataj kun sia oferto de fontkodo (`osatura --version`, `/source`).

## Funkcioj laŭ areo

Detaloj kaj precizaj opcioj: [docs/CLI_REFERENCE.md](docs/CLI_REFERENCE.md); kio estas parta aŭ mankas: [docs/LIMITATIONS.md](docs/LIMITATIONS.md).

* **Desegna modelo.** Vektoraj vojoj, plenigoj, konturoj (streketoj, varia larĝo), linearaj kaj radialaj gradientoj, maskoj, miksaj reĝimoj, efektoj po tavolo (malklarigo, ombro, nuancigo, plenigo), bildaj tavoloj kun maŝa deformo, likvaj metaboloj, plurlateraj buleaj operacioj, determinismaj partikloj, plurplana kamerao kun konservitaj pozicioj, profundo de fokuso.
* **Skeletigo.** Ostoj kun rekta kinematiko; du-osta, mola, streĉa kaj FABRIK IK; limoj, restriktoj, risortoj; haŭtumado kun pezaj iloj; kradaj, spinaj, metamorfozaj, ondaj kaj kaĝaj deformiloj; maŝa spurado el alfa; deformaj pivotoj kaj gluo; stiriloj (ŝovoj, stirstangoj, vidŝanĝo); haŭtaroj; aŭtomata skeletigo el tavolnomoj; okula tondado; aranĝaj ujoj kaj rulumaj regionoj.
* **Animacio.** Ŝlosiloj kun Bézier/ŝtupa/risorta/resalta moligo, esprimoj kaj stirataj kanaloj, ŝaltaj tavoloj, filmpecoj (takes) kaj tavoligita klipa stako, konverto al ciklo kaj surloka, piedŝlosado, magnetoj, sekvado de vojo, generiloj de senmoveco kaj interkovro, ĉena/hara/ŝtofa fiziko, lipsinkronigo el sono aŭ transskribo, parolkonscia kapmovo, BVH-retargeto, viva enigo (MIDI, muso, ludkontrolilo, retkameraaj orientpunktoj, kiujn vi liveras), sonaj spuroj kun tondado, evanigo kaj miksado.
* **Rultempo.** Statmaŝinoj kun 1-D miksaj arboj, datuma ligado, rulumada fiziko, nivelo de detalo kun erara limo, Rhai-skripta sablokesto, agenta (MCP) servilo super flikaj operacioj.
* **Eligo.** SVG, PNG, PNG-sekvencoj kaj sprite-folioj, GIF, APNG, MP4/WebM (per ffmpeg), memstara HTML-ludilo, Lottie kaj dotLottie, glTF 2.0 duuma, OpenEXR/16-bita PNG, OCA; grandec-celita eksporto (`export-fit`). Importo: SVG, OpenRaster, Lottie, BVH, PNG/GIF/APNG-sekvencoj.
* **Kvalita ilaro.** `check`, `lint`, semantika `diff`, pozaj fuzzaj testoj kun varmomapoj, animacia CI kun perceptebla diferenco kaj orformaj kadroj ([docs/CI.md](docs/CI.md)), versikontrolo kun semantika kunfando (`vcs`), sekurecaj kontroloj por ekbrilado kaj movo.
* **Studio.** Retumila redaktilo servata de la CLI: kanvasaj gizmoj, tempolinio, dope sheet kaj grafika redaktilo, surmetaĵoj, komandpaletro kaj fulmklavoj, malfari/refari, realtempa plurutiliza redaktado kun laŭvola ĵetono kaj daŭra protokolo ([docs/STUDIO.md](docs/STUDIO.md)).
* **Bibliotekoj.** Stabila Rust-fasado ([docs/API.md](docs/API.md)), C ABI ([docs/C_ABI.md](docs/C_ABI.md)), WebAssembly-modulo kaj JavaScript-ĉirkaŭaĵo (konstruita kaj testita sub Node en CI, rulita nur en senkapa Chromium; [docs/WASM.md](docs/WASM.md)), laŭvola wgpu-bildigilo.

## Rapida komenco

Postuloj: lastatempa stabila Rust-ilaro (aŭ prefabrikita arĥivo el la sekcio [Elŝuti](#download): preterlasu la linion `cargo build` kaj uzu la malpakitan `osatura`). `ffmpeg` necesas nur por eksporto al MP4/WebM kaj por sono mp3/ogg; ĝi neniam estas kunpakita. Ĉiu komando sube estis rulita por ĉi tiu README (sencimiga konstruo, Linux). Eldonaj konstruoj (`cargo build --release`) estas multe pli rapidaj por bildigo kaj uziĝas same kun `target/release`.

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

`voice.wav` estas ajna mono- aŭ stereo-WAV-dosiero, kiun vi liveras. La studio aŭskultas nur ĉe `127.0.0.1` kaj rifuzas petojn por aliaj gastigantnomoj; por kunhavigi ĝin, legu unue [docs/SECURITY.md](docs/SECURITY.md).

Uzu la bibliotekojn:

```sh
cargo build -p osatura-capi                      # target/debug/libosatura_capi.so and .a
gcc -std=c99 -o smoke osatura-capi/tests/smoke.c -Ltarget/debug -losatura_capi
LD_LIBRARY_PATH=target/debug ./smoke demo.json    # abi 1, 48 frames, 320x240, rc=0, checksum=...
```

La Rust-fasado estas `osatura_core::prelude` ([docs/API.md](docs/API.md)); pliaj ekzemploj en C kaj Python troviĝas en [docs/C_ABI.md](docs/C_ABI.md).

Testoj (ĉirkaŭ 14 minutoj en sencimiga konstruo sur kunhavata maŝino; vidu [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md)):

```sh
cargo test --workspace
cargo test --doc -p osatura-core
cargo test -p osatura-cli --test spdx_audit
```

## Strukturo de la deponejo

| Vojo | Enhavo | Licenco |
|---|---|---|
| `osatura-core/` | motoro, formatoj, iloj, stabila fasado `api` | MPL-2.0 |
| `osatura-cli/` | la binaro `osatura`, studia kaj kunlabora servilo, tutvojaj kaj fumtestoj | AGPL-3.0-or-later |
| `osatura-gui/` | `osatura-studio`, la studio en denaska fenestro (Windows kaj macOS; stumpo sur Linux) | AGPL-3.0-or-later |
| `osatura-capi/` | C ABI (`osatura.h`, komuna kaj statika biblioteko) | MPL-2.0 |
| `osatura-wasm/` | WebAssembly-ABI, JavaScript-ĉirkaŭaĵo, demonstra paĝo (konstruita en CI) | MPL-2.0 |
| `osatura-gpu/` | laŭvola wgpu-bildigilo (ne defaŭlta membro) | MPL-2.0 |
| `docs/` | dokumentaro (CC-BY-4.0) kaj generitaj dosieroj de triaj partioj | CC-BY-4.0 |
| `.github/workflows/` | CI (`ci.yml`) kaj eldonaj konstruoj (`release.yml`) | MPL-2.0 |
| `scripts/` | `e2e.sh`, `licence-audit.sh` | MPL-2.0 |
| `LICENSES/`, `REUSE.toml`, `deny.toml` | licencaj tekstoj, licenca metadatumaro, dependeca politiko | - |
| `ROADMAP.md`, `FEATURES.md`, `CLEANROOM.md`, `LICENSING.md`, `TRADEMARK.md`, `CONTRIBUTING.md`, `CHANGELOG.md` | projektaj dokumentoj | CC-BY-4.0 |

## Mapo de la dokumentaro

Komencu ĉe [docs/INDEX.md](docs/INDEX.md) (ĉiuj dokumentoj, publikoj, legovojoj).

| Paĝo | Por |
|---|---|
| [docs/GETTING_STARTED.md](docs/GETTING_STARTED.md) | unua projekto, bildigo, eksporto |
| [docs/CLI_REFERENCE.md](docs/CLI_REFERENCE.md) | ĉiu komando kaj opcio |
| [docs/STUDIO.md](docs/STUDIO.md) | la retumila redaktilo |
| [docs/RIGGING_GUIDE.md](docs/RIGGING_GUIDE.md) | konstruado de skeletoj |
| [docs/ANIMATION_GUIDE.md](docs/ANIMATION_GUIDE.md) | animacii, klipoj, fiziko, sono |
| [docs/PROJECT_FORMAT.md](docs/PROJECT_FORMAT.md) | la JSON-projekta formato |
| [docs/EXPORT_FORMATS.md](docs/EXPORT_FORMATS.md) | kion ĉiu formato portas kaj forlasas |
| [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) | dezajno kaj moduloj |
| [docs/GLOSSARY.md](docs/GLOSSARY.md) | terminoj |
| [docs/FAQ.md](docs/FAQ.md) | oftaj demandoj |
| [docs/API.md](docs/API.md) | Rust-fasado 1.4 |
| [docs/C_ABI.md](docs/C_ABI.md) | C-interfaco |
| [docs/WASM.md](docs/WASM.md) | WebAssembly (konstruita en CI, rulita nur en senkapa Chromium) |
| [docs/CI.md](docs/CI.md) | animacia CI |
| [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md) | konstrui, testi, konvencioj, eldono |
| [docs/SECURITY.md](docs/SECURITY.md) | minacmodelo kaj fortikigo |
| [CODE_SIGNING_POLICY.md](CODE_SIGNING_POLICY.md) · [PRIVACY.md](PRIVACY.md) · [docs/UNINSTALL.md](docs/UNINSTALL.md) | politiko pri kodsubskribo, privateco, malinstalado |
| [docs/LIMITATIONS.md](docs/LIMITATIONS.md) | konataj limoj |
| [docs/PATENT_NOTES.md](docs/PATENT_NOTES.md), [docs/THIRD_PARTY.md](docs/THIRD_PARTY.md), [docs/THIRD_PARTY_NOTICES.md](docs/THIRD_PARTY_NOTICES.md) | patentoj, dependecaj licencoj |
| [CHANGELOG.md](CHANGELOG.md), [ROADMAP.md](ROADMAP.md), [FEATURES.md](FEATURES.md) | historio, plano kaj detala stato, funkcia matrico |
| [CLEANROOM.md](CLEANROOM.md), [LICENSING.md](LICENSING.md), [TRADEMARK.md](TRADEMARK.md), [CONTRIBUTING.md](CONTRIBUTING.md) | deveno, licencoj, nomaj reguloj, kontribuaj reguloj |

## Licenca resumo

* **MPL-2.0** por la bibliotekoj `osatura-core`, `osatura-capi`, `osatura-wasm`, `osatura-gpu` kaj por `scripts/`: vi rajtas ligi ilin en vian propran programon, malfermitan aŭ fermitan; ŝanĝoj al tiuj dosieroj devas esti publikigitaj sub la MPL.
* **AGPL-3.0-or-later** por `osatura-cli` (la komandlinio kaj la studio) kaj `osatura-gui` (la fenestro ĉirkaŭ ĝi). Se vi modifas ĝin kaj lasas aliajn interagi kun ĝi tra reto, sekcio 13 postulas, ke vi proponu al ili vian fontkodon: `osatura studio --source-url URL` publikigas, kie ĝi troviĝas; `/source` kaj `osatura --version` portas la proponon.
* **CC-BY-4.0** por dokumentaro kaj sintezaj rimedoj (inkluzive de la sinteza vizaĝdetekta modelo).
* **Viaj projektoj kaj bildigoj restas viaj.**
* La nomo kaj la emblemo ne estas kovritaj de ĉi tiuj licencoj ([TRADEMARK.md](TRADEMARK.md)). La patenta stato ne estas taksita ([docs/PATENT_NOTES.md](docs/PATENT_NOTES.md)). Komerca aŭ duobla licenco por kontribuita kodo ne eblas sen kontribuanta licenca interkonsento, kaj tia ne ekzistas.
* Triaj kestoj (crates): 363 en la inventaro de la 24-a de oktobro 2026 (ĉiuj platformoj kaj celoj kune, kio inkluzivas la kestojn nur por Windows / macOS / Linux de la fenestra aplikaĵo; unuopa binaro enhavas subaron), ĉiuj permesemaj krom ses malfortaj-kopileftaj MPL-2.0-kestoj: `smartstring` malantaŭ la laŭvola funkcio `scripting`, kaj kvin (`cssparser`, `cssparser-macros`, `dtoa-short`, `selectors`, `option-ext`), kiujn nur la fenestra aplikaĵo `osatura-gui` povas ensorbi ([docs/THIRD_PARTY.md](docs/THIRD_PARTY.md)). ffmpeg neniam estas kunpakita.

Vidu [COPYRIGHT](COPYRIGHT), [LICENSES/](LICENSES/) kaj [LICENSING.md](LICENSING.md). Nenio el tio estas jura konsilo; jura revizio ankoraŭ restas atendata.

## Kontribui

Kontribuoj estas bonvenaj sub la licenco de la parto, kiun ili ŝanĝas. Legu [CONTRIBUTING.md](CONTRIBUTING.md) (ĉiu enmetaĵo bezonas linion `Signed-off-by`, DCO 1.1), [CLEANROOM.md](CLEANROOM.md) (realigu nur el publikaj fontoj; ne kopiu el proprieta aŭ malkongrue licencita kodo) kaj [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md) (konvencioj, kontrollisto por nova modulo, testoj). Bonaj unuaj kontribuoj: riparo el [docs/LIMITATIONS.md](docs/LIMITATIONS.md), reala plenumo de la WebAssembly-kontrollisto, test sur reala labortablo de la Windows / macOS-plenumeblaj dosieroj, reala GPU-komparnormo.

Sekurecaj problemoj: ne malfermu publikan raporton (issue); sekvu [docs/SECURITY.md](docs/SECURITY.md) sekcio 10.

## Subteno

OSATURA estas evoluigata de Alexandru-Ionuț Chiuță (Alexio). Se ĝi utilas al vi, vi povas subteni la laboron:

* Buy Me a Coffee: <https://buymeacoffee.com/echo.of.the.strings>
* Patreon: <https://patreon.com/c/alexio_tf>

Kontakto de la prizorganto (ankaŭ presita de `osatura --version`): alexio@trom.tf.

## Dankoj

* La aŭtoroj de la publikaj artikoloj kaj lernolibroj, kiujn la algoritmoj sekvas, nomitaj laŭ modulo en [CLEANROOM.md](CLEANROOM.md) (matematiko de Bézier kaj splajnoj, inversa kinematiko, lineara-miksa haŭtumado, mezvaloraj koordinatoj, kurba alĝustigo kaj aliaj).
* La malfermaj specifoj, kiujn OSATURA legas kaj skribas: SVG, OpenRaster, OCA, Lottie/dotLottie, glTF, APNG, WebM, OpenEXR, BVH, PNG, GIF.
* La Rust-kestoj, sur kiuj ĝi konstruiĝas, listigitaj kun siaj licencoj en [docs/THIRD_PARTY.md](docs/THIRD_PARTY.md), precipe `tiny-skia`, `serde`, `png`, `zip`, `rhai` kaj `wgpu`.
* Ĉiuj, kiuj subtenas la projekton per la ligiloj supre.
