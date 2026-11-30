<!-- SPDX-License-Identifier: CC-BY-4.0 -->
<!-- Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio) -->
# OSATURA

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · **Shqip** · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

**Languages:** [English](https://github.com/chiuta/osatura/blob/main/README.md) · [Română](https://github.com/chiuta/osatura/blob/main/README.ro.md) · [Français](https://github.com/chiuta/osatura/blob/main/README.fr.md) · [Italiano](https://github.com/chiuta/osatura/blob/main/README.it.md) · [Español](https://github.com/chiuta/osatura/blob/main/README.es.md) · [Português](https://github.com/chiuta/osatura/blob/main/README.pt.md) · [Deutsch](https://github.com/chiuta/osatura/blob/main/README.de.md) · [Magyar](https://github.com/chiuta/osatura/blob/main/README.hu.md)

**Një motor 2D rigging-u dhe animacioni vektorial në Rust: kocka, IK, skinning, deformues, një runtime me makina gjendjesh, një set veglash në vijë komandash, një studio në shfletues dhe biblioteka të integrueshme, të gjitha në një workspace.**

![Një personazh nga ana, me kokë, vesh, bisht kali, trup, krahë me gishta, këmbë dhe tabane, që ecën në vend mbi një tokë që rrëshqet pranë; dalja e vërtetë e osatura export në projektin demo të brendshëm](docs/img/walk.gif)

*Çfarë prodhon: personi ecës i brendshëm, eksportuar me `osatura demo-person` dhe `osatura export` (i gjithë projekti është një skedar JSON). Provojeni për dy minuta: [docs/GETTING_STARTED.md](docs/GETTING_STARTED.md).*

**[Politika e nënshkrimit të kodit](CODE_SIGNING_POLICY.md)** · [Privatësia](PRIVACY.md) · [Shkarkimi](#download)

## Përmbledhje dhe filozofi

OSATURA ju lejon të ndërtoni një personazh ose një skenë nga forma vektoriale dhe imazhe, ta rigoni me kocka dhe kufizime, ta animoni me çelësa, klipe dhe fizikë, dhe ta nxirrni si GIF, video, Lottie, glTF, një player HTML i vetëmjaftueshëm ose një runtime interaktiv. Ai përbëhet nga pjesë të vogla, deterministe: i njëjti projekt dhe i njëjti seed japin të njëjtët piksel, çdo vegël lexon dhe shkruan një projekt JSON të dokumentuar, dhe çdo komandë funksionon nga një terminal, kështu që animacioni mund të skriptohet, rishikohet, krahasohet (diff) dhe testohet si kod burimor.

Parimet që formësojnë projektin:

* **Zbatim i pavarur.** Shkruar nga specifikime publike, artikuj dhe matematikë e teksteve mësimore. Listat e veçorive të konkurrentëve u konsultuan për *shtrirjen*; nuk u kopjua asnjë kod burimor i palëve të treta, dhe projekti nuk lexon dhe nuk shkruan asnjë format pronësor. Nuk është një proces i rreptë clean-room (shihni [CLEANROOM.md](CLEANROOM.md), përfshirë deklarimin e kërkimit) dhe nuk është i lidhur me, i prejardhur nga apo i përputhshëm me Moho ose ndonjë produkt tjetër komercial. Kodi u shkrua kryesisht me një model IA.
* **Status i ndershëm.** Çdo veçori përshkruhet së bashku me atë që *nuk* bën ([docs/LIMITATIONS.md](docs/LIMITATIONS.md), [ROADMAP.md](ROADMAP.md) seksioni 9).
* **E sigurt si parazgjedhje.** Pa panic në hyrje, kontrolle të vlerave të fundme, kufij burimesh, shkrime atomike, shtigje asetesh të kufizuara në dosjen e projektit ([docs/SECURITY.md](docs/SECURITY.md)).
* **Së pari formate të hapura.** OpenRaster, OCA, SVG, Lottie, glTF, APNG, WebM, EXR; asnjë format skedari pronësor by design.
* **Gjurmë e vogël varësish** me një politikë licencash të kontrolluar nga teste dhe `cargo deny`.

## Statusi

*Emri: projekti quhej ARMATURA deri më 24 tetor 2026 dhe u riemërua OSATURA pas një kërkimi marke tregtare ([docs/LIMITATIONS.md](docs/LIMITATIONS.md) L-78). Edhe depoja dhe adresa e sajtit u riemëruan (lidhjet e vjetra të depos ridrejtohen).*

> **Alfa. Para-botimi i fundit i publikuar: `v0.1.0-alpha.5`.** Ekzekutueshmet për Windows x86-64, macOS arm64 dhe Linux x86-64 dhe moduli WebAssembly ndërtohen nga GitHub Actions dhe i bashkëngjiten një para-botimi *draft* në <https://github.com/chiuta/osatura/releases> (një draft është i dukshëm vetëm për pronarin derisa të publikohet me dorë). Të gjitha crate-et janë ende në version `0.1.0`; "v0.5 / v0.6 / v0.7" janë *nivele veçorish* në histori, jo numra botimesh ([CHANGELOG.md](CHANGELOG.md)).
>
> | E verifikuar | E paverifikuar |
> |---|---|
> | **Lokalisht (Linux x86-64, 24 tetor 2026):** kalojnë 1343 teste të `cargo test --workspace --exclude osatura-gpu --exclude osatura-gui` plus 19 doc-teste (crate-i GPU kërkon një adaptor dhe crate-i i dritares një desktop; para kësaj numri përfshirë crate-in GPU ishte 1368). **Në GitHub Actions (24 tetor 2026, toolchain 1.97.0):** paketa e testeve dhe `clippy -D warnings` kalojnë në Linux, macOS (arm64) dhe Windows; `cargo deny` dhe `reuse lint` kalojnë; moduli WebAssembly ndërtohet për `wasm32-unknown-unknown` dhe testi i mbështjellësit kalon kundër modulit të vërtetë nën Node 20; ekzekutueshmet e botimit kalojnë një smoke test (`--version`, `demo`, `check`, `render`) dhe `osatura-studio --selftest` ekzekutohet në Windows dhe macOS. Pesë smoke teste të studios në Chromium pa kokë kalojnë lokalisht (CI nuk i ekzekuton); CLI, fasada Rust dhe C ABI (edhe nën ASan/UBSan) u ekzekutuan me shembujt në dokumentim | **Asnjë person nuk i ka përdorur ekzekutueshmet në një desktop të vërtetë Windows ose macOS**: nisësi me dyklikim për Windows dhe aplikacioni me dritare `osatura-studio` (WebView2 / WKWebView) vetëm u kompiluan dhe u vetëtestuan në CI; binarët **nuk janë të nënshkruar me kod** (SmartScreen "Unknown publisher", macOS Gatekeeper); binari Linux u ndërtua vetëm në një runner Ubuntu; **moduli WebAssembly u ekzekutua vetëm në Chromium pa kokë** (Firefox dhe Safari nuk u provuan; rreth 73 ms për kornizë 640x480 pa GPU); studioja nuk është përdorur kurrë nga një person në prodhim, as në një shfletues tjetër përveç Chromium; nuk u përdor kurrë një GPU i vërtetë (vetëm një adaptor softuerik), webcam, fotografi apo skedar motion-capture; pa audit sigurie, rishikim juristi apo kërkim patentash |
>
> Lexoni [docs/LIMITATIONS.md](docs/LIMITATIONS.md) (78 kufizime të numëruara me ashpërsi dhe zgjidhje alternative) para se të vareni nga ndonjë gjë.

## Demo e drejtpërdrejtë dhe shembuj animacioni

* **Demo e drejtpërdrejtë (në shfletues, e hostuar): e planifikuar.** Sot nuk ka demo të hostuar dhe as adresë uebi për t'u treguar. Deri atëherë mund ta provoni studion lokalisht (`osatura studio demo.json --port 8080`, shihni Fillim i shpejtë) ose, kur të ketë një botim, me arkivin `osatura-web.tar.gz`; faqja demo e WebAssembly deri tani është ngarkuar vetëm në Chromium pa kokë pa skedarin `.wasm` ([docs/WASM.md](docs/WASM.md)), prandaj mos prisni një renderim të verifikuar në shfletues.
* **Shembuj animacioni që ekzistojnë në këtë depo** (kontrolluar te lista e skedarëve, jo rirenderuar në këtë rishikim):
  * [`docs/img/walk.gif`](docs/img/walk.gif): personi ecës i brendshëm, dalje e vërtetë e `osatura export` (imazhi në krye të kësaj faqeje); [`docs/img/walk-cycle.png`](docs/img/walk-cycle.png): i njëjti cikël si fletë.
  * [`docs/examples/pip.svg`](docs/examples/pip.svg) dhe [`docs/examples/pip-rig.rhai`](docs/examples/pip-rig.rhai): një vizatim dhe skripti që e rigon dhe i jep një cikël ecjeje, përdorur hap pas hapi te [docs/TUTORIAL_SVG.md](docs/TUTORIAL_SVG.md) (rezultati: [`docs/img/tutorial-svg-walk.png`](docs/img/tutorial-svg-walk.png)).
  * `osatura demo` (demo rigu, 48 korniza) dhe `osatura demo-fx` (lëng, booleane, grimca) gjenerojnë skedarë projekti që mund t'i renderoni dhe eksportoni vetë.
  * Më shumë shembuj të animuar: ende të pashtuar (të planifikuar).

## Pjekuria: nga të filloni

OSATURA ka shumë më tepër veçori sesa mund të vlerësojë një person. Kjo tabelë tregon ku e përqendron përpjekjen së pari autori. **Është një synim, jo garanci cilësie: asnjë animator tjetër përveç autorit nuk e ka përdorur ende asnjë pjesë të saj** ([docs/LIMITATIONS.md](docs/LIMITATIONS.md)).

| Niveli | Çfarë | Çfarë do të thotë |
|---|---|---|
| Bërthama | Formati i projektit, kocka, IK, skinning, çelësa dhe easing, renderimi, eksporti në GIF, PNG, SVG, Lottie dhe HTML, vija e komandave `osatura`, bazat e studios | Rregullohet së pari, e mbuluar me më shumë teste, filloni këtu ([tutorial](docs/TUTORIAL_SVG.md)) |
| E mbështetur | Deformuesit, fizika, makinat e gjendjeve, importi SVG dhe OpenRaster, biblioteka C, moduli WebAssembly | Funksionon në teste; më pak sy mbi të |
| Eksperimentale | Retargeting i mocap, lip-sync dhe të folur, zbulim fytyre, hyrje e drejtpërdrejtë, bashkëpunim, kontroll versionesh, eksport me madhësi të synuar, nivel detajesh, renderim GPU | Prisni skaje të ashpra dhe ndryshime; mos ndërtoni ende mbi të |

## Shkarkimi

Arkivat e gatshme, pasi pronari ta ketë publikuar botimin draft, ndodhen në [faqen Releases](https://github.com/chiuta/osatura/releases) të projektit. **[Politika e nënshkrimit të kodit](CODE_SIGNING_POLICY.md)** · [Privatësia](PRIVACY.md) (programet nuk dërgojnë asgjë në rrjet përveç nëse ua kërkoni) · [Çinstalimi](docs/UNINSTALL.md) · [Verifikoni një shkarkim](docs/VERIFY_DOWNLOADS.md)

| Arkivi | Përmbajtja |
|---|---|
| `osatura-windows-x86_64.zip` | `osatura.exe` (vija e komandave + serveri i studios), `osatura-studio.exe` (aplikacioni me dritare), biblioteka C dhe header-i, licencat, njoftimet e palëve të treta |
| `osatura-macos-arm64.tar.gz` | `osatura`, `osatura-studio` (vetëm Apple-silicon), biblioteka C dhe header-i, licencat, njoftimet |
| `osatura-linux-x86_64.tar.gz` | `osatura`, biblioteka C dhe header-i, licencat, njoftimet (pa aplikacion me dritare: përdorni `osatura studio` dhe një shfletues); kërkon glibc 2.35+ (Ubuntu 22.04+, Debian 12+, Fedora 36+) |
| `osatura-linux-x86_64-musl.tar.gz` | `osatura` statik (musl libc, pa nevojë për biblioteka sistemi) për shpërndarje më të vjetra si RHEL/Rocky/Alma 8 dhe 9, Debian 10 dhe 11, Ubuntu 20.04; pa bibliotekë C; rreth 5-50 % më i ngadaltë se ndërtimi glibc. **Jo në alpha.4**: fillon me botimin e radhës |
| `osatura-web.tar.gz` | `osatura_wasm.wasm`, `osatura.js`, `index.html` demo (ekzekutuar vetëm në Chromium pa kokë, shihni [docs/WASM.md](docs/WASM.md)) |
| `SHA256SUMS.txt` | kontrolloni çdo shkarkim kundrejt tij |
| `*.sigstore.json` | nënshkrimi Sigstore i çdo skedari ([docs/VERIFY_DOWNLOADS.md](docs/VERIFY_DOWNLOADS.md)) |

* **Windows:** klikoni dy herë `osatura.exe` për të krijuar `Documents\OSATURA\first-rig.json` (demoja e personit ecës: kokë me vesh, duar me gishta, këmbë me gishta) dhe për të hapur studion në shfletuesin tuaj, ose klikoni dy herë `osatura-studio.exe` për një dritare të vetën. Të dy programet ende nuk janë të nënshkruar me Authenticode ([Politika e nënshkrimit të kodit](CODE_SIGNING_POLICY.md)): në SmartScreen zgjidhni *More info* pastaj *Run anyway*. Nuk instalohet asgjë: për ta hequr OSATURA fshini dosjen dhe skedarët te [docs/UNINSTALL.md](docs/UNINSTALL.md). Shihni [docs/GETTING_STARTED.md](docs/GETTING_STARTED.md).
* **macOS:** miratojeni programin te *System Settings > Privacy & Security* herën e parë.
* **Burimi:** çdo arkiv emërton commit-in nga u ndërtua; pjesët AGPL shërbehen me ofertën e tyre të burimit (`osatura --version`, `/source`).

## Veçoritë sipas fushës

Detajet dhe opsionet e sakta: [docs/CLI_REFERENCE.md](docs/CLI_REFERENCE.md); ç'është e pjesshme ose mungon: [docs/LIMITATIONS.md](docs/LIMITATIONS.md).

* **Modeli i vizatimit.** Shtigje vektoriale, mbushje, kontura (vija me pika, gjerësi e ndryshueshme), gradientë linearë dhe radialë, maska, mënyra përzierjeje, efekte për shtresë (blur, hije, ngjyrosje, mbushje), shtresa imazhi me mesh warp, metaballs lëngje, booleanë poligonesh, grimca deterministe, kamerë shumëplanëshe me xhirime të ruajtura, thellësi fushe.
* **Rigging.** Kocka me kinematikë të drejtë; IK me dy kocka, i butë, me shtrirje dhe FABRIK; kufij, kufizime, susta; skinning me vegla peshash; deformues lattice, spine, morph, wobble dhe cage; gjurmim mesh nga alfa; pivote warp dhe ngjitës; drivera (rrëshqitës, joystick-e, këmbim pamjeje); sete lëkurash; auto-rig nga emrat e shtresave; prerje e syve; kontejnerë faqosjeje dhe rajone rrotullimi.
* **Animacion.** Çelësa me easing Bézier/hap/susta/kërcim, shprehje dhe kanale të drejtuara, shtresa këmbimi, marrje (takes) dhe një stivë klipesh me shtresa, konvertim në loop dhe në vend, bllokim këmbe, magnetë, ndjekje shtegu, gjeneratorë idle dhe overlap, fizikë zinxhiri/flokësh/stofi, lip-sync nga audio ose transkript, lëvizje koke e vetëdijshme për të folurin, retargeting BVH, hyrje e drejtpërdrejtë (MIDI, maus, gamepad, pika referimi webcam që i jepni ju), pista audio me prerje, zbehje dhe përzierje.
* **Runtime.** Makina gjendjesh me pemë përzierjeje 1-D, lidhje të dhënash, fizikë rrotullimi, nivel detajesh me kufi gabimi, një sandbox skriptimi Rhai, një server agjenti (MCP) mbi operacione patch.
* **Dalja.** SVG, PNG, sekuenca PNG dhe sprite sheets, GIF, APNG, MP4/WebM (përmes ffmpeg), player HTML i vetëmjaftueshëm, Lottie dhe dotLottie, glTF 2.0 binar, OpenEXR/PNG 16-bit, OCA; eksport me madhësi të synuar (`export-fit`). Importi: SVG, OpenRaster, Lottie, BVH, sekuenca PNG/GIF/APNG.
* **Vegla cilësie.** `check`, `lint`, `diff` semantik, fuzzing pozash me harta nxehtësie, CI animacioni me diff perceptual dhe korniza golden ([docs/CI.md](docs/CI.md)), kontroll versionesh me bashkim semantik (`vcs`), kontrolle sigurie për vezullim dhe lëvizje.
* **Studio.** Redaktor në shfletues i shërbyer nga CLI: gizmo mbi kanavacë, timeline, dope sheet dhe redaktor grafiku, mbivendosje, paletë komandash dhe shkurtore, undo/redo, redaktim shumëpërdorues në kohë reale me token opsional dhe regjistër të përhershëm ([docs/STUDIO.md](docs/STUDIO.md)).
* **Biblioteka.** Fasadë Rust e qëndrueshme ([docs/API.md](docs/API.md)), C ABI ([docs/C_ABI.md](docs/C_ABI.md)), modul WebAssembly dhe mbështjellës JavaScript (ndërtuar dhe testuar nën Node në CI, ekzekutuar vetëm në Chromium pa kokë; [docs/WASM.md](docs/WASM.md)), renderues opsional wgpu.

## Fillim i shpejtë

Kërkesat: një toolchain Rust stabël i fundit (ose një arkiv i gatshëm nga seksioni [Shkarkimi](#download): kapërceni rreshtin `cargo build` dhe përdorni `osatura` të çpaketuar). `ffmpeg` nevojitet vetëm për eksportin MP4/WebM dhe për audio mp3/ogg; nuk përfshihet kurrë. Çdo komandë më poshtë u ekzekutua për këtë README (ndërtim debug, Linux). Ndërtimet release (`cargo build --release`) janë shumë më të shpejta për renderim dhe përdoren njësoj me `target/release`.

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

`voice.wav` është çdo skedar WAV mono ose stereo që jepni ju. Studioja dëgjon vetëm në `127.0.0.1` dhe refuzon kërkesat për emra të tjerë hosti; për ta ndarë, lexoni së pari [docs/SECURITY.md](docs/SECURITY.md).

Përdorni bibliotekat:

```sh
cargo build -p osatura-capi                      # target/debug/libosatura_capi.so and .a
gcc -std=c99 -o smoke osatura-capi/tests/smoke.c -Ltarget/debug -losatura_capi
LD_LIBRARY_PATH=target/debug ./smoke demo.json    # abi 1, 48 frames, 320x240, rc=0, checksum=...
```

Fasada Rust është `osatura_core::prelude` ([docs/API.md](docs/API.md)); më shumë shembuj C dhe Python ndodhen te [docs/C_ABI.md](docs/C_ABI.md).

Testet (rreth 14 minuta në një ndërtim debug në një makinë të përbashkët; shihni [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md)):

```sh
cargo test --workspace
cargo test --doc -p osatura-core
cargo test -p osatura-cli --test spdx_audit
```

## Struktura e depos

| Shtegu | Përmbajtja | Licenca |
|---|---|---|
| `osatura-core/` | motori, formatet, veglat, fasada e qëndrueshme `api` | MPL-2.0 |
| `osatura-cli/` | binari `osatura`, serveri i studios dhe i bashkëpunimit, teste end-to-end dhe smoke | AGPL-3.0-or-later |
| `osatura-gui/` | `osatura-studio`, studioja në një dritare vendase (Windows dhe macOS; stub në Linux) | AGPL-3.0-or-later |
| `osatura-capi/` | C ABI (`osatura.h`, bibliotekë e përbashkët dhe statike) | MPL-2.0 |
| `osatura-wasm/` | ABI WebAssembly, mbështjellës JavaScript, faqe demo (ndërtuar në CI) | MPL-2.0 |
| `osatura-gpu/` | renderues opsional wgpu (jo anëtar parazgjedhës) | MPL-2.0 |
| `docs/` | dokumentim (CC-BY-4.0) dhe skedarë të gjeneruar të palëve të treta | CC-BY-4.0 |
| `.github/workflows/` | CI (`ci.yml`) dhe ndërtime botimi (`release.yml`) | MPL-2.0 |
| `scripts/` | `e2e.sh`, `licence-audit.sh` | MPL-2.0 |
| `LICENSES/`, `REUSE.toml`, `deny.toml` | tekstet e licencave, metadatat e licencave, politika e varësive | - |
| `ROADMAP.md`, `FEATURES.md`, `CLEANROOM.md`, `LICENSING.md`, `TRADEMARK.md`, `CONTRIBUTING.md`, `CHANGELOG.md` | dokumentet e projektit | CC-BY-4.0 |

## Harta e dokumentimit

Filloni te [docs/INDEX.md](docs/INDEX.md) (të gjitha dokumentet, audiencat, shtigjet e leximit).

| Faqja | Për |
|---|---|
| [docs/GETTING_STARTED.md](docs/GETTING_STARTED.md) | projekti i parë, renderimi, eksporti |
| [docs/CLI_REFERENCE.md](docs/CLI_REFERENCE.md) | çdo komandë dhe opsion |
| [docs/STUDIO.md](docs/STUDIO.md) | redaktori në shfletues |
| [docs/RIGGING_GUIDE.md](docs/RIGGING_GUIDE.md) | ndërtimi i rigjeve |
| [docs/ANIMATION_GUIDE.md](docs/ANIMATION_GUIDE.md) | animimi, klipet, fizika, audio |
| [docs/PROJECT_FORMAT.md](docs/PROJECT_FORMAT.md) | formati JSON i projektit |
| [docs/EXPORT_FORMATS.md](docs/EXPORT_FORMATS.md) | çfarë mbart dhe çfarë heq çdo format |
| [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) | dizajni dhe modulet |
| [docs/GLOSSARY.md](docs/GLOSSARY.md) | terma |
| [docs/FAQ.md](docs/FAQ.md) | pyetje të shpeshta |
| [docs/API.md](docs/API.md) | fasada Rust 1.4 |
| [docs/C_ABI.md](docs/C_ABI.md) | ndërfaqja C |
| [docs/WASM.md](docs/WASM.md) | WebAssembly (ndërtuar në CI, ekzekutuar vetëm në Chromium pa kokë) |
| [docs/CI.md](docs/CI.md) | CI e animacionit |
| [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md) | ndërtim, test, konventa, botim |
| [docs/SECURITY.md](docs/SECURITY.md) | modeli i kërcënimeve dhe forcimi |
| [CODE_SIGNING_POLICY.md](CODE_SIGNING_POLICY.md) · [PRIVACY.md](PRIVACY.md) · [docs/UNINSTALL.md](docs/UNINSTALL.md) | politika e nënshkrimit të kodit, privatësia, çinstalimi |
| [docs/LIMITATIONS.md](docs/LIMITATIONS.md) | kufizime të njohura |
| [docs/PATENT_NOTES.md](docs/PATENT_NOTES.md), [docs/THIRD_PARTY.md](docs/THIRD_PARTY.md), [docs/THIRD_PARTY_NOTICES.md](docs/THIRD_PARTY_NOTICES.md) | patenta, licencat e varësive |
| [CHANGELOG.md](CHANGELOG.md), [ROADMAP.md](ROADMAP.md), [FEATURES.md](FEATURES.md) | historia, plani dhe statusi i detajuar, matrica e veçorive |
| [CLEANROOM.md](CLEANROOM.md), [LICENSING.md](LICENSING.md), [TRADEMARK.md](TRADEMARK.md), [CONTRIBUTING.md](CONTRIBUTING.md) | prejardhja, licencat, politika e emrit, rregullat e kontributit |

## Përmbledhje licencash

* **MPL-2.0** për bibliotekat `osatura-core`, `osatura-capi`, `osatura-wasm`, `osatura-gpu` dhe për `scripts/`: mund t'i lidhni në programin tuaj, të hapur ose të mbyllur; ndryshimet në ato skedarë duhet të publikohen nën MPL.
* **AGPL-3.0-or-later** për `osatura-cli` (vija e komandave dhe studioja) dhe `osatura-gui` (dritarja rreth saj). Nëse e ndryshoni dhe i lini të tjerët të ndërveprojnë me të përmes rrjetit, seksioni 13 ju kërkon t'u ofroni burimin tuaj: `osatura studio --source-url URL` publikon ku ndodhet; `/source` dhe `osatura --version` mbartin ofertën.
* **CC-BY-4.0** për dokumentimin dhe asetet sintetike (përfshirë modelin sintetik të zbuluesit të fytyrës).
* **Projektet dhe renderimet tuaja mbeten tuajat.**
* Emri dhe logoja nuk mbulohen nga këto licenca ([TRADEMARK.md](TRADEMARK.md)). Statusi i patentave nuk është vlerësuar ([docs/PATENT_NOTES.md](docs/PATENT_NOTES.md)). Një licencë komerciale ose e dyfishtë për kodin e kontribuar nuk është e mundur pa një marrëveshje licence kontribuesi, dhe e tillë nuk ekziston.
* Crate-et e palëve të treta: 363 në inventarin e 24 tetorit 2026 (të gjitha platformat dhe synimet së bashku, që përfshin crate-et vetëm për Windows / macOS / Linux të aplikacionit me dritare; një binar i dhënë përmban një nëngrup), të gjitha lejuese përveç gjashtë crate-eve MPL-2.0 me copyleft të dobët: `smartstring` pas veçorisë opsionale `scripting`, dhe pesë (`cssparser`, `cssparser-macros`, `dtoa-short`, `selectors`, `option-ext`) që vetëm aplikacioni me dritare `osatura-gui` mund t'i tërheqë ([docs/THIRD_PARTY.md](docs/THIRD_PARTY.md)). ffmpeg nuk përfshihet kurrë.

Shihni [COPYRIGHT](COPYRIGHT), [LICENSES/](LICENSES/) dhe [LICENSING.md](LICENSING.md). Asgjë nga këto nuk është këshillë ligjore; rishikimi i një juristi është ende në pritje.

## Kontributi

Kontributet mirëpriten nën licencën e pjesës që ndryshojnë. Lexoni [CONTRIBUTING.md](CONTRIBUTING.md) (çdo commit kërkon një rresht `Signed-off-by`, DCO 1.1), [CLEANROOM.md](CLEANROOM.md) (zbatoni vetëm nga burime publike; mos kopjoni nga kod pronësor ose me licencë të papërputhshme) dhe [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md) (konventat, lista kontrolli për një modul të ri, testet). Kontribute të mira për fillim: një ndreqje nga [docs/LIMITATIONS.md](docs/LIMITATIONS.md), një ekzekutim i vërtetë i listës së kontrollit WebAssembly, një test në desktop të vërtetë i ekzekutueshmeve Windows / macOS, një benchmark me GPU të vërtetë.

Çështjet e sigurisë: mos hapni issue publik; ndiqni [docs/SECURITY.md](docs/SECURITY.md) seksioni 10.

## Mbështetja

OSATURA zhvillohet nga Alexandru-Ionuț Chiuță (Alexio). Nëse ju shërben, mund ta mbështesni punën:

* Buy Me a Coffee: <https://buymeacoffee.com/echo.of.the.strings>
* Patreon: <https://patreon.com/c/alexio_tf>

Kontakti i mirëmbajtësit (shtypet edhe nga `osatura --version`): alexio@trom.tf.

## Falënderime

* Autorët e artikujve publikë dhe teksteve mësimore që ndjekin algoritmet, të emërtuar sipas modulit te [CLEANROOM.md](CLEANROOM.md) (matematika e Bézier-ve dhe spline-ve, kinematika e anasjellë, linear-blend skinning, koordinatat mean-value, përshtatja e kurbave dhe të tjera).
* Specifikimet e hapura që OSATURA lexon dhe shkruan: SVG, OpenRaster, OCA, Lottie/dotLottie, glTF, APNG, WebM, OpenEXR, BVH, PNG, GIF.
* Crate-et Rust mbi të cilat ndërtohet, të listuara me licencat e tyre te [docs/THIRD_PARTY.md](docs/THIRD_PARTY.md), veçanërisht `tiny-skia`, `serde`, `png`, `zip`, `rhai` dhe `wgpu`.
* Këdo që e mbështet projektin përmes lidhjeve më sipër.
