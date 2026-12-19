<!-- SPDX-License-Identifier: CC-BY-4.0 -->
<!-- Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio) -->
# OSATURA

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · **Latina**

**Languages:** [English](https://github.com/chiuta/osatura/blob/main/README.md) · [Română](https://github.com/chiuta/osatura/blob/main/README.ro.md) · [Français](https://github.com/chiuta/osatura/blob/main/README.fr.md) · [Italiano](https://github.com/chiuta/osatura/blob/main/README.it.md) · [Español](https://github.com/chiuta/osatura/blob/main/README.es.md) · [Português](https://github.com/chiuta/osatura/blob/main/README.pt.md) · [Deutsch](https://github.com/chiuta/osatura/blob/main/README.de.md) · [Magyar](https://github.com/chiuta/osatura/blob/main/README.hu.md)

**Machina bidimensionalis ad armaturam et animationem vectoriam in lingua Rust: ossa, cinematica inversa (IK), pellis, deformatores, tempus-actionis machinae statuum, instrumenta lineae mandatorum, studium in navigatro et bibliothecae inserendae, omnia in uno spatio operis.**

![Figura a latere visa cum capite, aure, cauda equina, trunco, bracchiis cum digitis, cruribus et pedibus, in loco ambulans super solum quod praeterfluit; verus exitus mandati osatura export in incluso exemplo](docs/img/walk.gif)

*Quid faciat: persona ambulans inclusa, exportata per `osatura demo-person` et `osatura export` (totum propositum unum est fasciculum JSON). Tempta intra duas minutas: [docs/GETTING_STARTED.md](docs/GETTING_STARTED.md).*

**[Norma de subscriptione codicis](CODE_SIGNING_POLICY.md)** · [Secretum](PRIVACY.md) · [Deponere](#download)

## Summa et philosophia

OSATURA sinit te figuram vel scaenam ex formis vectoriis et imaginibus construere, eam ossibus et coercitionibus armare, clavibus, clippis et physica animare, et edere ut GIF, video, Lottie, glTF, lusorem HTML per se constantem vel tempus-actionis interactivum. Constat ex partibus parvis et deterministicis: idem propositum et idem semen eadem pixela dant, omne instrumentum propositum JSON documentatum legit et scribit, et omne mandatum e terminali operatur, ita ut animatio ut codex fontis scribi, recenseri, comparari (diff) et probari possit.

Principia quae propositum formant:

* **Effectio independens.** Ex specificationibus publicis, commentationibus et mathematica in libris scholasticis scripta. Indices facultatum aemulorum de *ambitu* consulti sunt; nullus codex fontis tertiarum partium exscriptus est, et propositum nullum formatum proprium neque legit neque scribit. Non est processus "clean-room" strictus (vide [CLEANROOM.md](CLEANROOM.md), una cum eius declaratione investigationis) neque cum Moho aliove producto commerciali coniunctum, ex eo derivatum vel cum eo compatibile est. Codex magna ex parte ope exempli intellegentiae artificialis scriptus est.
* **Status sincerus.** Omnis facultas describitur una cum eo quod *non* facit ([docs/LIMITATIONS.md](docs/LIMITATIONS.md), [ROADMAP.md](ROADMAP.md) sectio 9).
* **Tuta ex defectu.** Nullae "panicae" ex input, probationes valorum finitorum, termini copiarum, scripturae atomicae, viae bonorum intra directorium propositi inclusae ([docs/SECURITY.md](docs/SECURITY.md)).
* **Formata aperta primum.** OpenRaster, OCA, SVG, Lottie, glTF, APNG, WebM, EXR; nulla formata fasciculorum propria ex consilio.
* **Vestigium dependentiarum parvum** cum norma licentiarum per probationes et `cargo deny` examinata.

## Status

*Nomen: propositum ARMATURA vocabatur usque ad diem 24 Oct 2026 et post quaestionem de notis mercatoriis OSATURA renominatum est ([docs/LIMITATIONS.md](docs/LIMITATIONS.md) L-78). Repositorium et inscriptio loci etiam renominata sunt (nexus veteres ad repositorium redirigunt).*

> **Alpha. Ultima praeeditio publicata: `v0.1.0-alpha.5`.** Fasciculi exsecutabiles pro Windows x86-64, macOS arm64 et Linux x86-64 et modulus WebAssembly a GitHub Actions aedificantur et ad praeeditionem *schedam* (draft) in <https://github.com/chiuta/osatura/releases> adnectuntur (scheda soli domino conspicua est donec manu publicetur). Omnes cistae (crates) adhuc versionem `0.1.0` habent; "v0.5 / v0.6 / v0.7" sunt *gradus facultatum* in historia, non numeri editionum ([CHANGELOG.md](CHANGELOG.md)).
>
> | Comprobatum | Non comprobatum |
> |---|---|
> | **Localiter (Linux x86-64, 24 Oct 2026):** 1343 probationes ex `cargo test --workspace --exclude osatura-gpu --exclude osatura-gui` et 19 probationes documentorum succedunt (cista GPU adaptatorem requirit et cista fenestrae mensam operis; antea numerus una cum cista GPU erat 1368). **In GitHub Actions (24 Oct 2026, instrumentarium 1.97.0):** series probationum et `clippy -D warnings` in Linux, macOS (arm64) et Windows succedunt; `cargo deny` et `reuse lint` succedunt; modulus WebAssembly pro `wasm32-unknown-unknown` aedificatur et probatio involucri contra verum modulum sub Node 20 succedit; binaria editionis probationem fumi (`--version`, `demo`, `check`, `render`) superant et `osatura-studio --selftest` in Windows et macOS currit. Quinque probationes fumi studii per Chromium sine capite localiter succedunt (CI eas non currit); CLI, facies Rust et C ABI (etiam sub ASan/UBSan) cum exemplis in documentis cursa sunt | **Nemo exsecutabilia in vera mensa operis Windows vel macOS usus est**: initiator Windows duplici pressione et applicatio fenestrae `osatura-studio` (WebView2 / WKWebView) in CI tantum compilata et per se probata sunt; binaria **non sunt subscripta** (SmartScreen "Editor ignotus", macOS Gatekeeper); binarium Linux in solo cursore Ubuntu aedificatum est; **modulus WebAssembly in solo Chromium sine capite cursus est** (Firefox et Safari non temptata; circa 73 ms per tabulam 640x480 sine GPU); studium numquam a persona in productione adhibitum est, neque in navigatro praeter Chromium; nulla vera GPU (adaptator programmatis tantum), nulla camera interretialis, photographia vel fasciculus captionis motus umquam adhibita est; nulla securitatis recensio, iuris consulti recensio vel patentium quaestio |
>
> Lege [docs/LIMITATIONS.md](docs/LIMITATIONS.md) (78 limites numerati cum gravitate et remedio) antequam ullam rem fidas.

## Demonstratio viva et exempla animationis

* **Demonstratio viva (in navigatro, hospitata): destinata.** Hodie nulla demonstratio hospitata est nec inscriptio interretialis ad quam monstrare liceat. Interim studium localiter temptare potes (`osatura studio demo.json --port 8080`, vide Initium celere) vel, cum editio exstabit, per tabularium `osatura-web.tar.gz`; pagina demonstrationis WebAssembly adhuc in solo Chromium sine capite sine fasciculo `.wasm` onerata est ([docs/WASM.md](docs/WASM.md)), itaque ne exspectes renderationem in navigatro comprobatam.
* **Exempla animationis quae in hoc repositorio exstant** (in indice fasciculorum comprobata, in hac recensione non iterum reddita):
  * [`docs/img/walk.gif`](docs/img/walk.gif): persona ambulans inclusa, verus exitus mandati `osatura export` (imago in summa hac pagina); [`docs/img/walk-cycle.png`](docs/img/walk-cycle.png): idem cyclus ut tabula.
  * [`docs/examples/pip.svg`](docs/examples/pip.svg) et [`docs/examples/pip-rig.rhai`](docs/examples/pip-rig.rhai): pictura et scriptum quod eam armat et ei cyclum ambulationis dat, gradatim in [docs/TUTORIAL_SVG.md](docs/TUTORIAL_SVG.md) adhibita (exitus: [`docs/img/tutorial-svg-walk.png`](docs/img/tutorial-svg-walk.png)).
  * `osatura demo` (demonstratio armaturae, 48 tabulae) et `osatura demo-fx` (liquor, operationes booleanae, particulae) fasciculos propositi generant quos ipse reddere et exportare potes.
  * Plura exempla animata: nondum addita (destinata).

## Maturitas: unde incipiendum

OSATURA multo plures facultates habet quam una persona comprobare potest. Haec tabula dicit ubi auctor operam primum ponat. **Intentio est, non promissio qualitatis: nullus animator praeter auctorem quicquam ex ea adhuc usus est** ([docs/LIMITATIONS.md](docs/LIMITATIONS.md)).

| Gradus | Quid | Quid significet |
|---|---|---|
| Nucleus | Formatum propositi, ossa, IK, pellis, claves et lenimentum (easing), redditio, exportatio ad GIF, PNG, SVG, Lottie et HTML, linea mandatorum `osatura`, elementa studii | Primum emendatur, plurimis probationibus tegitur, hinc incipe ([tirocinium](docs/TUTORIAL_SVG.md)) |
| Sustentatum | Deformatores, physica, machinae statuum, importatio SVG et OpenRaster, bibliotheca C, modulus WebAssembly | In probationibus operatur; pauciores oculi in eo |
| Experimentale | Retargeting captionis motus, synchronizatio labiorum et loquela, detectio vultus, input vivum, collaboratio, imperium versionum, exportatio ad magnitudinem destinatam, gradus detaili, redditio GPU | Exspecta asperitates et mutationes; noli adhuc in eo aedificare |

## Deponere

Tabularia praefabricata, postquam dominus scedam editionis publicavit, in [pagina Editionum](https://github.com/chiuta/osatura/releases) propositi inveniuntur. **[Norma de subscriptione codicis](CODE_SIGNING_POLICY.md)** · [Secretum](PRIVACY.md) (programmata nihil per rete mittunt nisi rogaveris) · [Removere](docs/UNINSTALL.md) · [Depositum verificare](docs/VERIFY_DOWNLOADS.md)

| Tabularium | Contenta |
|---|---|
| `osatura-windows-x86_64.zip` | `osatura.exe` (linea mandatorum + servitor studii), `osatura-studio.exe` (applicatio fenestrae), bibliotheca C et caput, licentiae, notae de tertiis partibus |
| `osatura-macos-arm64.tar.gz` | `osatura`, `osatura-studio` (solum Apple-silicium), bibliotheca C et caput, licentiae, notae |
| `osatura-linux-x86_64.tar.gz` | `osatura`, bibliotheca C et caput, licentiae, notae (nulla applicatio fenestrae: utere `osatura studio` et navigatro); glibc 2.35+ requirit (Ubuntu 22.04+, Debian 12+, Fedora 36+) |
| `osatura-linux-x86_64-musl.tar.gz` | `osatura` staticum (musl libc, nullae bibliothecae systematis necessariae) pro distributionibus vetustioribus ut RHEL/Rocky/Alma 8 et 9, Debian 10 et 11, Ubuntu 20.04; nulla bibliotheca C; circa 5-50 % tardius quam aedificatio glibc. **Non in alpha.4**: cum proxima editione incipit |
| `osatura-web.tar.gz` | `osatura_wasm.wasm`, `osatura.js`, `index.html` demonstrationis (solum in Chromium sine capite cursum, vide [docs/WASM.md](docs/WASM.md)) |
| `SHA256SUMS.txt` | omne depositum contra eum verifica |
| `*.sigstore.json` | subscriptio Sigstore cuiusque fasciculi ([docs/VERIFY_DOWNLOADS.md](docs/VERIFY_DOWNLOADS.md)) |

* **Windows:** `osatura.exe` bis preme ut `Documents\OSATURA\first-rig.json` creetur (demonstratio personae ambulantis: caput cum aure, manus cum digitis, pedes cum digitis pedum) et studium in navigatro tuo aperiatur, vel `osatura-studio.exe` bis preme ut fenestra propria aperiatur. Ambo programmata nondum Authenticode subscripta sunt ([Norma de subscriptione codicis](CODE_SIGNING_POLICY.md)): in SmartScreen elige *More info* deinde *Run anyway*. Nihil instruitur: ut OSATURA removeas, directorium et fasciculos in [docs/UNINSTALL.md](docs/UNINSTALL.md) dele. Vide [docs/GETTING_STARTED.md](docs/GETTING_STARTED.md).
* **macOS:** primo programma approba in *System Settings > Privacy & Security*.
* **Fons:** omne tabularium nominat commissionem (commit) ex qua aedificatum est; partes AGPL cum oblatione fontis sui praebentur (`osatura --version`, `/source`).

## Facultates per provincias

Singula et optiones exactae: [docs/CLI_REFERENCE.md](docs/CLI_REFERENCE.md); quid partiale sit vel desit: [docs/LIMITATIONS.md](docs/LIMITATIONS.md).

* **Exemplar delineandi.** Viae vectoriae, repletiones, lineamenta (lineae interruptae, latitudo variabilis), gradientes lineares et radiales, larvae, modi mixturae, effectus per stratum (obscuratio, umbra, tinctura, repletio), strata imaginum cum deformatione retis, metaballae liquidae, operationes booleanae polygonorum, particulae deterministicae, camera multiplana cum positionibus servatis, profunditas campi.
* **Armatura.** Ossa cum cinematica directa; IK duorum ossium, mollis, extensa et FABRIK; limites, coercitiones, nervi (springs); pellis cum instrumentis ponderum; deformatores reticuli, spinae, metamorphoseos, ondulationis et caveae; vestigatio retis ex alpha; cardines deformationis et glutinum; moderatores (indices, manubria, commutatio visus); copiae pellium; armatura automatica ex nominibus stratorum; praecisio oculorum; receptacula dispositionis et regiones volutionis.
* **Animatio.** Claves cum lenimento Bézier/gradatim/nervi/resilientiae, expressiones et canales moderati, strata commutationis, captiones (takes) et acervus clipparum stratificatus, conversio in cyclum et in loco, fixatio pedis, magnetes, secutio viae, generatores quietis et superpositionis, physica catenae/capillorum/panni, synchronizatio labiorum ex sono vel transcriptione, motus capitis loquelae conscius, BVH retargeting, input vivum (MIDI, mus, moderator ludorum, puncta notabilia camerae interretialis a te praebita), orbitae sonorum cum praecisione, evanescentia et mixtura.
* **Tempus-actionis.** Machinae statuum cum arboribus mixturae 1-D, ligatio datorum, physica volutionis, gradus detaili cum termino erroris, arena Rhai ad scripta, servitor agentis (MCP) super operationes emendationis.
* **Exitus.** SVG, PNG, sequentiae PNG et tabulae spritorum, GIF, APNG, MP4/WebM (per ffmpeg), lusor HTML per se constans, Lottie et dotLottie, glTF 2.0 binarium, OpenEXR/PNG 16-bit, OCA; exportatio ad magnitudinem destinatam (`export-fit`). Importatio: SVG, OpenRaster, Lottie, BVH, sequentiae PNG/GIF/APNG.
* **Instrumenta qualitatis.** `check`, `lint`, `diff` semanticum, fuzzing positurarum cum mappis caloris, CI animationis cum differentia perceptibili et tabulis aureis ([docs/CI.md](docs/CI.md)), imperium versionum cum confusione semantica (`vcs`), probationes securitatis pro coruscatione et motu.
* **Studium.** Editor in navigatro a CLI praebitus: gizmo in tela, linea temporis, dope sheet et editor graphorum, superpositiones, palette mandatorum et breves vias, revocare/iterare, editio multorum usorum in tempore reali cum indicio optionali et diario perpetuo ([docs/STUDIO.md](docs/STUDIO.md)).
* **Bibliothecae.** Facies Rust stabilis ([docs/API.md](docs/API.md)), C ABI ([docs/C_ABI.md](docs/C_ABI.md)), modulus WebAssembly et involucrum JavaScript (in CI sub Node aedificata et probata, in solo Chromium sine capite cursa; [docs/WASM.md](docs/WASM.md)), redditor wgpu optionalis.

## Initium celere

Requisita: instrumentarium Rust stabile recens (vel tabularium praefabricatum ex sectione [Deponere](#download): lineam `cargo build` omitte et `osatura` explicatum utere). `ffmpeg` solum ad exportationem MP4/WebM et ad sonum mp3/ogg necessarium est; numquam includitur. Omne mandatum infra pro hoc README cursum est (aedificatio debug, Linux). Aedificationes editionis (`cargo build --release`) ad redditionem multo celeriores sunt et eodem modo cum `target/release` adhibentur.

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

`voice.wav` est quodlibet fasciculum WAV monophonicum vel stereophonicum quod praebes. Studium solum in `127.0.0.1` auscultat et petitiones aliorum nominum hospitum respuit; ut id communices, prius lege [docs/SECURITY.md](docs/SECURITY.md).

Bibliothecis utere:

```sh
cargo build -p osatura-capi                      # target/debug/libosatura_capi.so and .a
gcc -std=c99 -o smoke osatura-capi/tests/smoke.c -Ltarget/debug -losatura_capi
LD_LIBRARY_PATH=target/debug ./smoke demo.json    # abi 1, 48 frames, 320x240, rc=0, checksum=...
```

Facies Rust est `osatura_core::prelude` ([docs/API.md](docs/API.md)); plura exempla C et Python in [docs/C_ABI.md](docs/C_ABI.md) sunt.

Probationes (circa 14 minutae in aedificatione debug in machina communi; vide [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md)):

```sh
cargo test --workspace
cargo test --doc -p osatura-core
cargo test -p osatura-cli --test spdx_audit
```

## Structura repositorii

| Via | Contenta | Licentia |
|---|---|---|
| `osatura-core/` | machina, formata, instrumenta, facies stabilis `api` | MPL-2.0 |
| `osatura-cli/` | binarium `osatura`, servitor studii et collaborationis, probationes finis ad finem et fumi | AGPL-3.0-or-later |
| `osatura-gui/` | `osatura-studio`, studium in fenestra nativa (Windows et macOS; surrogatum in Linux) | AGPL-3.0-or-later |
| `osatura-capi/` | C ABI (`osatura.h`, bibliotheca communis et statica) | MPL-2.0 |
| `osatura-wasm/` | ABI WebAssembly, involucrum JavaScript, pagina demonstrationis (in CI aedificata) | MPL-2.0 |
| `osatura-gpu/` | redditor wgpu optionalis (non membrum defectivum) | MPL-2.0 |
| `docs/` | documenta (CC-BY-4.0) et fasciculi tertiarum partium generati | CC-BY-4.0 |
| `.github/workflows/` | CI (`ci.yml`) et aedificationes editionis (`release.yml`) | MPL-2.0 |
| `scripts/` | `e2e.sh`, `licence-audit.sh` | MPL-2.0 |
| `LICENSES/`, `REUSE.toml`, `deny.toml` | textus licentiarum, metadata licentiarum, norma dependentiarum | - |
| `ROADMAP.md`, `FEATURES.md`, `CLEANROOM.md`, `LICENSING.md`, `TRADEMARK.md`, `CONTRIBUTING.md`, `CHANGELOG.md` | documenta propositi | CC-BY-4.0 |

## Tabula documentorum

Ab [docs/INDEX.md](docs/INDEX.md) incipe (omnia documenta, auditores, viae legendi).

| Pagina | Pro |
|---|---|
| [docs/GETTING_STARTED.md](docs/GETTING_STARTED.md) | primum propositum, redditio, exportatio |
| [docs/CLI_REFERENCE.md](docs/CLI_REFERENCE.md) | omne mandatum et optio |
| [docs/STUDIO.md](docs/STUDIO.md) | editor in navigatro |
| [docs/RIGGING_GUIDE.md](docs/RIGGING_GUIDE.md) | armaturas construere |
| [docs/ANIMATION_GUIDE.md](docs/ANIMATION_GUIDE.md) | animare, clippae, physica, sonus |
| [docs/PROJECT_FORMAT.md](docs/PROJECT_FORMAT.md) | formatum propositi JSON |
| [docs/EXPORT_FORMATS.md](docs/EXPORT_FORMATS.md) | quid quodque formatum ferat et omittat |
| [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) | consilium et moduli |
| [docs/GLOSSARY.md](docs/GLOSSARY.md) | termini |
| [docs/FAQ.md](docs/FAQ.md) | quaestiones frequentes |
| [docs/API.md](docs/API.md) | facies Rust 1.4 |
| [docs/C_ABI.md](docs/C_ABI.md) | interfacies C |
| [docs/WASM.md](docs/WASM.md) | WebAssembly (in CI aedificatum, in solo Chromium sine capite cursum) |
| [docs/CI.md](docs/CI.md) | CI animationis |
| [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md) | aedificare, probare, consuetudines, editio |
| [docs/SECURITY.md](docs/SECURITY.md) | exemplar minarum et munitio |
| [CODE_SIGNING_POLICY.md](CODE_SIGNING_POLICY.md) · [PRIVACY.md](PRIVACY.md) · [docs/UNINSTALL.md](docs/UNINSTALL.md) | norma de subscriptione codicis, secretum, remotio |
| [docs/LIMITATIONS.md](docs/LIMITATIONS.md) | limites noti |
| [docs/PATENT_NOTES.md](docs/PATENT_NOTES.md), [docs/THIRD_PARTY.md](docs/THIRD_PARTY.md), [docs/THIRD_PARTY_NOTICES.md](docs/THIRD_PARTY_NOTICES.md) | patentes, licentiae dependentiarum |
| [CHANGELOG.md](CHANGELOG.md), [ROADMAP.md](ROADMAP.md), [FEATURES.md](FEATURES.md) | historia, consilium et status detailis, matrix facultatum |
| [CLEANROOM.md](CLEANROOM.md), [LICENSING.md](LICENSING.md), [TRADEMARK.md](TRADEMARK.md), [CONTRIBUTING.md](CONTRIBUTING.md) | origo, licentiae, norma nominis, regulae conferendi |

## Summa licentiarum

* **MPL-2.0** pro bibliothecis `osatura-core`, `osatura-capi`, `osatura-wasm`, `osatura-gpu` et pro `scripts/`: eas in programma tuum proprium, apertum vel clausum, connectere licet; mutationes illorum fasciculorum sub MPL publicandae sunt.
* **AGPL-3.0-or-later** pro `osatura-cli` (linea mandatorum et studium) et `osatura-gui` (fenestra circa id). Si id mutas et alios per rete cum eo agere sinis, sectio 13 postulat ut eis fontem tuum offeras: `osatura studio --source-url URL` publicat ubi sit; `/source` et `osatura --version` oblationem ferunt.
* **CC-BY-4.0** pro documentis et bonis syntheticis (inclusum exemplar syntheticum detectionis vultus).
* **Proposita tua et redditiones tuae tuae manent.**
* Nomen et signum his licentiis non teguntur ([TRADEMARK.md](TRADEMARK.md)). Status patentium non aestimatur ([docs/PATENT_NOTES.md](docs/PATENT_NOTES.md)). Licentia commercialis vel duplex pro codice collato sine pacto licentiae conferentium fieri non potest, et nullum exstat.
* Cistae (crates) tertiarum partium: 363 in inventario diei 24 Oct 2026 (omnes plataformae et metae simul, quod cistas applicationis fenestrae solum Windows / macOS / Linux comprehendit; binarium singulare partem continet), omnes permissivae praeter sex cistas MPL-2.0 leviter copyleft: `smartstring` post facultatem optionalem `scripting`, et quinque (`cssparser`, `cssparser-macros`, `dtoa-short`, `selectors`, `option-ext`) quas solum applicatio fenestrae `osatura-gui` attrahere potest ([docs/THIRD_PARTY.md](docs/THIRD_PARTY.md)). ffmpeg numquam includitur.

Vide [COPYRIGHT](COPYRIGHT), [LICENSES/](LICENSES/) et [LICENSING.md](LICENSING.md). Nihil horum consilium iuridicum est; recensio iuris consulti adhuc restat.

## Conferre

Collationes sub licentia partis quam mutant bene accipiuntur. Lege [CONTRIBUTING.md](CONTRIBUTING.md) (omnis commissio lineam `Signed-off-by` requirit, DCO 1.1), [CLEANROOM.md](CLEANROOM.md) (ex fontibus publicis tantum effice; noli ex codice proprio vel incompatibiliter licentiato exscribere) et [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md) (consuetudines, index pro novo modulo, probationes). Bonae primae collationes: emendatio ex [docs/LIMITATIONS.md](docs/LIMITATIONS.md), vera exsecutio indicis WebAssembly, probatio exsecutabilium Windows / macOS in vera mensa operis, comparatio vera in GPU.

Quaestiones securitatis: noli quaestionem (issue) publicam aperire; sequere [docs/SECURITY.md](docs/SECURITY.md) sectionem 10.

## Auxilium

OSATURA ab Alexandru-Ionuț Chiuță (Alexio) evolvitur. Si tibi utilis est, opus sustinere potes:

* Buy Me a Coffee: <https://buymeacoffee.com/echo.of.the.strings>
* Patreon: <https://patreon.com/c/alexio_tf>

Contactus curatoris (etiam a `osatura --version` impressus): alexio@trom.tf.

## Gratiae

* Auctores commentationum publicarum et librorum scholasticorum quos algorithmi sequuntur, per modulum in [CLEANROOM.md](CLEANROOM.md) nominati (mathematica Bézier et splinearum, cinematica inversa, pellis lineari-mixta, coordinatae valoris medii, aptatio curvarum et alia).
* Specificationes apertae quas OSATURA legit et scribit: SVG, OpenRaster, OCA, Lottie/dotLottie, glTF, APNG, WebM, OpenEXR, BVH, PNG, GIF.
* Cistae Rust in quibus aedificatur, cum licentiis suis in [docs/THIRD_PARTY.md](docs/THIRD_PARTY.md) enumeratae, praesertim `tiny-skia`, `serde`, `png`, `zip`, `rhai` et `wgpu`.
* Omnes qui propositum per nexus supra positos sustinent.
