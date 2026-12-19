<!-- SPDX-License-Identifier: CC-BY-4.0 -->
<!-- Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio) -->
# OSATURA

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · **Slovenčina** · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

**Languages:** [English](https://github.com/chiuta/osatura/blob/main/README.md) · [Română](https://github.com/chiuta/osatura/blob/main/README.ro.md) · [Français](https://github.com/chiuta/osatura/blob/main/README.fr.md) · [Italiano](https://github.com/chiuta/osatura/blob/main/README.it.md) · [Español](https://github.com/chiuta/osatura/blob/main/README.es.md) · [Português](https://github.com/chiuta/osatura/blob/main/README.pt.md) · [Deutsch](https://github.com/chiuta/osatura/blob/main/README.de.md) · [Magyar](https://github.com/chiuta/osatura/blob/main/README.hu.md)

**Engine na 2D vektorový rigging a animáciu v jazyku Rust: kosti, IK, skinning, deformátory, runtime stavových automatov, nástroje príkazového riadka, štúdio v prehliadači a vložiteľné knižnice, všetko v jednom pracovnom priestore.**

![Postava z bočného pohľadu s hlavou, uchom, vrkočom, trupom, rukami s prstami, nohami a chodidlami, ktorá kráča na mieste po zemi, ktorá sa posúva dozadu; skutočný výstup príkazu osatura export na vstavanom demonštračnom projekte](docs/img/walk.gif)

*Čo vytvára: vstavaná kráčajúca osoba, exportovaná pomocou `osatura demo-person` a `osatura export` (celý projekt je jeden súbor JSON). Vyskúšajte za dve minúty: [docs/GETTING_STARTED.md](docs/GETTING_STARTED.md).*

**[Politika podpisovania kódu](CODE_SIGNING_POLICY.md)** · [Súkromie](PRIVACY.md) · [Stiahnutie](#download)

## Zhrnutie a filozofia

OSATURA vám umožňuje vytvoriť postavu alebo scénu z vektorových tvarov a obrázkov, vybaviť ju kosťami a obmedzeniami (rigging), animovať ju kľúčmi, klipmi a fyzikou a exportovať ju ako GIF, video, Lottie, glTF, samostatný HTML prehrávač alebo interaktívny runtime. Skladá sa z malých deterministických súčastí: rovnaký projekt a rovnaký seed dávajú rovnaké pixely, každý nástroj číta a zapisuje zdokumentovaný projekt vo formáte JSON a každý príkaz funguje z terminálu, takže animáciu možno skriptovať, revidovať, porovnávať a testovať ako zdrojový kód.

Zásady, ktoré formujú projekt:

* **Nezávislá implementácia.** Napísané podľa verejných špecifikácií, článkov a učebnicovej matematiky. Zoznamy funkcií konkurencie sa použili len na určenie *rozsahu*; nijaký cudzí zdrojový kód sa nekopíroval a projekt nečíta ani nezapisuje žiadny proprietárny formát. Nejde o prísny postup „čistej miestnosti“ (clean-room) (pozri [CLEANROOM.md](CLEANROOM.md) vrátane zverejnenia výskumu) a projekt nie je spojený s Moho ani s iným komerčným produktom, nie je z neho odvodený ani s ním kompatibilný. Kód bol z veľkej časti napísaný pomocou modelu AI.
* **Úprimný stav.** Každá funkcia je opísaná spolu s tým, čo *nerobí* ([docs/LIMITATIONS.md](docs/LIMITATIONS.md), [ROADMAP.md](ROADMAP.md) oddiel 9).
* **Predvolene bezpečné.** Žiadne panics pri vstupe, kontroly konečných hodnôt, limity zdrojov, atomické zápisy, cesty k zdrojom obmedzené na priečinok projektu ([docs/SECURITY.md](docs/SECURITY.md)).
* **Najprv otvorené formáty.** OpenRaster, OCA, SVG, Lottie, glTF, APNG, WebM, EXR; zámerne žiadne proprietárne formáty súborov.
* **Malá stopa závislostí** s licenčnou politikou kontrolovanou testami a `cargo deny`.

## Stav

*Názov: projekt sa do 24. okt. 2026 volal ARMATURA a po vyhľadávaní ochranných známok bol premenovaný na OSATURA ([docs/LIMITATIONS.md](docs/LIMITATIONS.md) L-78). Premenované boli aj repozitár a adresa stránky (staré odkazy na repozitár presmerujú).*

> **Alfa. Posledné zverejnené predbežné vydanie: `v0.1.0-alpha.5`.** Spustiteľné súbory pre Windows x86-64, macOS arm64 a Linux x86-64 a modul WebAssembly zostavuje GitHub Actions a pripája ich k *rozpracovanému* predbežnému vydaniu (draft) na <https://github.com/chiuta/osatura/releases> (draft je viditeľný len vlastníkovi, kým ho ručne nezverejní). Všetky crates majú stále verziu `0.1.0`; „v0.5 / v0.6 / v0.7“ sú *úrovne funkcií* v histórii, nie čísla vydaní ([CHANGELOG.md](CHANGELOG.md)).
>
> | Overené | Neoverené |
> |---|---|
> | **Lokálne (Linux x86-64, 24. okt. 2026):** prechádza 1343 testov príkazu `cargo test --workspace --exclude osatura-gpu --exclude osatura-gui` plus 19 doc-testov (crate GPU potrebuje adaptér a crate okna pracovnú plochu; predtým bol počet vrátane crate GPU 1368). **Na GitHub Actions (24. okt. 2026, toolchain 1.97.0):** súbor testov a `clippy -D warnings` prechádzajú na Linuxe, macOS (arm64) a Windows; `cargo deny` a `reuse lint` prechádzajú; modul WebAssembly sa zostaví pre `wasm32-unknown-unknown` a test obalu prechádza proti skutočnému modulu pod Node 20; binárky vydania prechádzajú základným testom (smoke test: `--version`, `demo`, `check`, `render`) a `osatura-studio --selftest` beží na Windows a macOS. Päť smoke testov štúdia v headless Chromiu prechádza lokálne (CI ich nespúšťa); CLI, fasáda Rust a C ABI (aj pod ASan/UBSan) boli spustené s príkladmi z dokumentácie | **Spustiteľné súbory nepoužil žiadny človek na skutočnej pracovnej ploche Windows ani macOS**: spúšťač dvojklikom pre Windows a okenná aplikácia `osatura-studio` (WebView2 / WKWebView) boli v CI len skompilované a otestované samotestom; binárky **nie sú podpísané kódom** (SmartScreen „Unknown publisher“, macOS Gatekeeper); binárka pre Linux bola zostavená len na runneri Ubuntu; **modul WebAssembly bol spustený len v headless Chromiu** (Firefox a Safari sa neskúšali; približne 73 ms na snímku 640x480 bez GPU); štúdio nikdy nepoužil človek v produkcii ani v inom prehliadači ako Chromium; nikdy sa nepoužil skutočný GPU (len softvérový adaptér), webkamera, fotografia ani súbor snímania pohybu; žiadny bezpečnostný audit, posúdenie právnikom ani patentová rešerš |
>
> Prečítajte si [docs/LIMITATIONS.md](docs/LIMITATIONS.md) (78 číslovaných obmedzení so závažnosťou a náhradným riešením), skôr než sa na čokoľvek spoliehate.

## Živé demo a príklady animácií

* **Živé demo (v prehliadači, hostované): plánované.** Dnes neexistuje hostované demo ani webová adresa, na ktorú by sa dalo odkázať. Dovtedy môžete štúdio vyskúšať lokálne (`osatura studio demo.json --port 8080`, pozri Rýchly štart) alebo, keď vydanie existuje, s archívom `osatura-web.tar.gz`; demo stránka WebAssembly bola doteraz načítaná len v headless Chromiu bez súboru `.wasm` ([docs/WASM.md](docs/WASM.md)), preto nečakajte overené vykresľovanie v prehliadači.
* **Príklady animácií, ktoré v tomto repozitári existujú** (overené v zozname súborov, pri tejto revízii znova nevykreslené):
  * [`docs/img/walk.gif`](docs/img/walk.gif): vstavaná kráčajúca osoba, skutočný výstup `osatura export` (obrázok na vrchu tejto stránky); [`docs/img/walk-cycle.png`](docs/img/walk-cycle.png): ten istý cyklus ako hárok.
  * [`docs/examples/pip.svg`](docs/examples/pip.svg) a [`docs/examples/pip-rig.rhai`](docs/examples/pip-rig.rhai): kresba a skript, ktorý ju vybaví kosťami a dá jej cyklus chôdze, použité krok za krokom v [docs/TUTORIAL_SVG.md](docs/TUTORIAL_SVG.md) (výsledok: [`docs/img/tutorial-svg-walk.png`](docs/img/tutorial-svg-walk.png)).
  * `osatura demo` (demo riggu, 48 snímok) a `osatura demo-fx` (kvapalina, booleovské operácie, častice) generujú projektové súbory, ktoré si môžete sami vykresliť a exportovať.
  * Ďalšie animované príklady: zatiaľ nepridané (plánované).

## Zrelosť: kde začať

OSATURA má oveľa viac funkcií, než dokáže overiť jeden človek. Táto tabuľka hovorí, kam autor vkladá úsilie ako prvé. **Je to zámer, nie záruka kvality: okrem autora zatiaľ nič z toho nepoužil žiadny animátor** ([docs/LIMITATIONS.md](docs/LIMITATIONS.md)).

| Úroveň | Čo | Čo to znamená |
|---|---|---|
| Jadro | Formát projektu, kosti, IK, skinning, kľúče a easing, vykresľovanie, export do GIF, PNG, SVG, Lottie a HTML, príkazový riadok `osatura`, základy štúdia | Opravuje sa ako prvé, pokryté najväčším počtom testov, začnite tu ([návod](docs/TUTORIAL_SVG.md)) |
| Podporované | Deformátory, fyzika, stavové automaty, import SVG a OpenRaster, knižnica C, modul WebAssembly | Funguje v testoch; menej očí ho videlo |
| Experimentálne | Retargeting mocapu, lip-sync a reč, detekcia tváre, živý vstup, spolupráca, správa verzií, export na cieľovú veľkosť, úroveň detailu, vykresľovanie na GPU | Čakajte drsné hrany a zmeny; zatiaľ na tom nestavajte |

## Stiahnutie

Vopred zostavené archívy sú po zverejnení rozpracovaného vydania vlastníkom na [stránke vydaní](https://github.com/chiuta/osatura/releases) projektu. **[Politika podpisovania kódu](CODE_SIGNING_POLICY.md)** · [Súkromie](PRIVACY.md) (programy nič neposielajú po sieti, kým o to nepožiadate) · [Odinštalovanie](docs/UNINSTALL.md) · [Overenie stiahnutého súboru](docs/VERIFY_DOWNLOADS.md)

| Archív | Obsah |
|---|---|
| `osatura-windows-x86_64.zip` | `osatura.exe` (príkazový riadok + server štúdia), `osatura-studio.exe` (okenná aplikácia), knižnica C a hlavičkový súbor, licencie, oznámenia tretích strán |
| `osatura-macos-arm64.tar.gz` | `osatura`, `osatura-studio` (len Apple-silicon), knižnica C a hlavičkový súbor, licencie, oznámenia |
| `osatura-linux-x86_64.tar.gz` | `osatura`, knižnica C a hlavičkový súbor, licencie, oznámenia (bez okennej aplikácie: použite `osatura studio` a prehliadač); vyžaduje glibc 2.35+ (Ubuntu 22.04+, Debian 12+, Fedora 36+) |
| `osatura-linux-x86_64-musl.tar.gz` | statický `osatura` (musl libc, nepotrebuje systémové knižnice) pre staršie distribúcie ako RHEL/Rocky/Alma 8 a 9, Debian 10 a 11, Ubuntu 20.04; bez knižnice C; približne o 5-50 % pomalší než zostavenie s glibc. **Nie je v alpha.4**: začína nasledujúcim vydaním |
| `osatura-web.tar.gz` | `osatura_wasm.wasm`, `osatura.js`, demo `index.html` (spustené len v headless Chromiu, pozri [docs/WASM.md](docs/WASM.md)) |
| `SHA256SUMS.txt` | každé stiahnutie skontrolujte voči nemu |
| `*.sigstore.json` | podpis Sigstore každého súboru ([docs/VERIFY_DOWNLOADS.md](docs/VERIFY_DOWNLOADS.md)) |

* **Windows:** dvojklikom na `osatura.exe` vytvoríte `Documents\OSATURA\first-rig.json` (demo kráčajúcej osoby: hlava s uchom, ruky s prstami, chodidlá s prstami na nohách) a otvoríte štúdio v prehliadači, alebo dvojklikom na `osatura-studio.exe` získate vlastné okno. Oba programy zatiaľ nie sú podpísané Authenticode ([Politika podpisovania kódu](CODE_SIGNING_POLICY.md)): v SmartScreen zvoľte *More info* a potom *Run anyway*. Nič sa neinštaluje: OSATURA odstránite zmazaním priečinka a súborov uvedených v [docs/UNINSTALL.md](docs/UNINSTALL.md). Pozri [docs/GETTING_STARTED.md](docs/GETTING_STARTED.md).
* **macOS:** program pri prvom spustení schváľte v *System Settings > Privacy & Security*.
* **Zdroj:** každý archív uvádza commit, z ktorého bol zostavený; časti pod AGPL sa poskytujú s ponukou zdrojového kódu (`osatura --version`, `/source`).

## Funkcie podľa oblastí

Podrobnosti a presné voľby: [docs/CLI_REFERENCE.md](docs/CLI_REFERENCE.md); čo je čiastočné alebo chýba: [docs/LIMITATIONS.md](docs/LIMITATIONS.md).

* **Model kreslenia.** Vektorové cesty, výplne, ťahy (čiarkované, s premenlivou šírkou), lineárne a radiálne prechody, masky, režimy zmiešavania, efekty na vrstvu (rozmazanie, tieň, tónovanie, výplň), obrazové vrstvy s deformáciou mriežky, kvapalné metabally, polygónové booleovské operácie, deterministické častice, multiplane kamera s uloženými zábermi, hĺbka ostrosti.
* **Rigging.** Kosti s priamou kinematikou; dvojkostné, mäkké, naťahovacie a FABRIK IK; limity, obmedzenia, pružiny; skinning s nástrojmi na váhy; deformátory mriežky, chrbtice, morfu, kolísania a klietky; trasovanie mriežky z alfa kanála; pivoty deformácie a lepidlo; drivery (posuvníky, joysticky, výmena pohľadu); sady skinov; auto-rig z názvov vrstiev; orezanie očí; kontajnery rozloženia a oblasti posúvania.
* **Animácia.** Kľúče s Bézierovým/skokovým/pružinovým/odrazovým easingom, výrazy a riadené kanály, prepínacie vrstvy, zábery (takes) a vrstvený zásobník klipov, prevod na slučku a na miesto, uzamknutie chodidla, magnety, nasledovanie cesty, generátory nečinnosti a presahu, fyzika reťaze/vlasov/látky, lip-sync zo zvuku alebo prepisu, pohyb hlavy citlivý na reč, retargeting BVH, živý vstup (MIDI, myš, gamepad, landmarky webkamery, ktoré dodáte), zvukové stopy s orezaním, zoslabením a miešaním.
* **Runtime.** Stavové automaty s 1-D zmiešavacími stromami, väzba dát, fyzika posúvania, úroveň detailu s hranicou chyby, skriptovací sandbox Rhai, agentský server (MCP) nad operáciami záplat.
* **Výstup.** SVG, PNG, sekvencie PNG a sprite sheety, GIF, APNG, MP4/WebM (cez ffmpeg), samostatný HTML prehrávač, Lottie a dotLottie, binárny glTF 2.0, OpenEXR/16-bitové PNG, OCA; export na cieľovú veľkosť (`export-fit`). Import: SVG, OpenRaster, Lottie, BVH, sekvencie PNG/GIF/APNG.
* **Nástroje kvality.** `check`, `lint`, sémantický `diff`, fuzzing póz s teplotnými mapami, animačné CI s percepčným porovnaním a zlatými snímkami ([docs/CI.md](docs/CI.md)), správa verzií so sémantickým zlučovaním (`vcs`), bezpečnostné kontroly blikania a pohybu.
* **Štúdio.** Editor v prehliadači poskytovaný príkazovým riadkom: gizmá na plátne, časová os, dope sheet a editor grafov, prekrytia, paleta príkazov a skratky, späť/znova, súčasná úprava viacerými používateľmi v reálnom čase s voliteľným tokenom a trvalým logom ([docs/STUDIO.md](docs/STUDIO.md)).
* **Knižnice.** Stabilná fasáda Rust ([docs/API.md](docs/API.md)), C ABI ([docs/C_ABI.md](docs/C_ABI.md)), modul WebAssembly a obal JavaScript (zostavené a testované pod Node v CI, spustené len v headless Chromiu; [docs/WASM.md](docs/WASM.md)), voliteľný renderer wgpu.

## Rýchly štart

Požiadavky: aktuálny stabilný toolchain Rustu (alebo vopred zostavený archív z oddielu [Stiahnutie](#download): preskočte riadok `cargo build` a použite rozbalený `osatura`). `ffmpeg` je potrebný len na export MP4/WebM a na zvuk mp3/ogg; nikdy sa nedodáva. Každý nižšie uvedený príkaz bol spustený pre tento README (debug zostavenie, Linux). Release zostavenia (`cargo build --release`) sú pri vykresľovaní oveľa rýchlejšie a používajú sa rovnako s `target/release`.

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

`voice.wav` je ľubovoľný mono alebo stereo súbor WAV, ktorý dodáte. Štúdio počúva iba na `127.0.0.1` a odmieta požiadavky pre iné názvy hostiteľov; ak ho chcete zdieľať, najprv si prečítajte [docs/SECURITY.md](docs/SECURITY.md).

Použitie knižníc:

```sh
cargo build -p osatura-capi                      # target/debug/libosatura_capi.so and .a
gcc -std=c99 -o smoke osatura-capi/tests/smoke.c -Ltarget/debug -losatura_capi
LD_LIBRARY_PATH=target/debug ./smoke demo.json    # abi 1, 48 frames, 320x240, rc=0, checksum=...
```

Fasáda Rust je `osatura_core::prelude` ([docs/API.md](docs/API.md)); ďalšie príklady v C a Pythone sú v [docs/C_ABI.md](docs/C_ABI.md).

Testy (približne 14 minút v debug zostavení na zdieľanom stroji; pozri [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md)):

```sh
cargo test --workspace
cargo test --doc -p osatura-core
cargo test -p osatura-cli --test spdx_audit
```

## Štruktúra repozitára

| Cesta | Obsah | Licencia |
|---|---|---|
| `osatura-core/` | engine, formáty, nástroje, stabilná fasáda `api` | MPL-2.0 |
| `osatura-cli/` | binárka `osatura`, server štúdia a spolupráce, end-to-end a smoke testy | AGPL-3.0-or-later |
| `osatura-gui/` | `osatura-studio`, štúdio v natívnom okne (Windows a macOS; na Linuxe zástupný stub) | AGPL-3.0-or-later |
| `osatura-capi/` | C ABI (`osatura.h`, zdieľaná a statická knižnica) | MPL-2.0 |
| `osatura-wasm/` | ABI WebAssembly, obal JavaScript, demo stránka (zostavuje sa v CI) | MPL-2.0 |
| `osatura-gpu/` | voliteľný renderer wgpu (nie predvolený člen) | MPL-2.0 |
| `docs/` | dokumentácia (CC-BY-4.0) a generované súbory tretích strán | CC-BY-4.0 |
| `.github/workflows/` | CI (`ci.yml`) a zostavenia vydaní (`release.yml`) | MPL-2.0 |
| `scripts/` | `e2e.sh`, `licence-audit.sh` | MPL-2.0 |
| `LICENSES/`, `REUSE.toml`, `deny.toml` | texty licencií, metadáta licencií, politika závislostí | - |
| `ROADMAP.md`, `FEATURES.md`, `CLEANROOM.md`, `LICENSING.md`, `TRADEMARK.md`, `CONTRIBUTING.md`, `CHANGELOG.md` | dokumenty projektu | CC-BY-4.0 |

## Mapa dokumentácie

Začnite v [docs/INDEX.md](docs/INDEX.md) (všetky dokumenty, cieľové skupiny, cesty čítania).

| Stránka | Pre |
|---|---|
| [docs/GETTING_STARTED.md](docs/GETTING_STARTED.md) | prvý projekt, vykresľovanie, export |
| [docs/CLI_REFERENCE.md](docs/CLI_REFERENCE.md) | každý príkaz a voľba |
| [docs/STUDIO.md](docs/STUDIO.md) | editor v prehliadači |
| [docs/RIGGING_GUIDE.md](docs/RIGGING_GUIDE.md) | tvorba riggov |
| [docs/ANIMATION_GUIDE.md](docs/ANIMATION_GUIDE.md) | animácia, klipy, fyzika, zvuk |
| [docs/PROJECT_FORMAT.md](docs/PROJECT_FORMAT.md) | formát projektu JSON |
| [docs/EXPORT_FORMATS.md](docs/EXPORT_FORMATS.md) | čo každý formát nesie a čo zahadzuje |
| [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) | návrh a moduly |
| [docs/GLOSSARY.md](docs/GLOSSARY.md) | pojmy |
| [docs/FAQ.md](docs/FAQ.md) | časté otázky |
| [docs/API.md](docs/API.md) | fasáda Rust 1.4 |
| [docs/C_ABI.md](docs/C_ABI.md) | rozhranie C |
| [docs/WASM.md](docs/WASM.md) | WebAssembly (zostavuje sa v CI, spúšťa sa len v headless Chromiu) |
| [docs/CI.md](docs/CI.md) | animačné CI |
| [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md) | zostavenie, testovanie, konvencie, vydanie |
| [docs/SECURITY.md](docs/SECURITY.md) | model hrozieb a sprísnenie ochrany |
| [CODE_SIGNING_POLICY.md](CODE_SIGNING_POLICY.md) · [PRIVACY.md](PRIVACY.md) · [docs/UNINSTALL.md](docs/UNINSTALL.md) | politika podpisovania kódu, súkromie, odinštalovanie |
| [docs/LIMITATIONS.md](docs/LIMITATIONS.md) | známe obmedzenia |
| [docs/PATENT_NOTES.md](docs/PATENT_NOTES.md), [docs/THIRD_PARTY.md](docs/THIRD_PARTY.md), [docs/THIRD_PARTY_NOTICES.md](docs/THIRD_PARTY_NOTICES.md) | patenty, licencie závislostí |
| [CHANGELOG.md](CHANGELOG.md), [ROADMAP.md](ROADMAP.md), [FEATURES.md](FEATURES.md) | história, plán a podrobný stav, matica funkcií |
| [CLEANROOM.md](CLEANROOM.md), [LICENSING.md](LICENSING.md), [TRADEMARK.md](TRADEMARK.md), [CONTRIBUTING.md](CONTRIBUTING.md) | pôvod, licencie, pravidlá názvu, pravidlá prispievania |

## Zhrnutie licencií

* **MPL-2.0** pre knižnice `osatura-core`, `osatura-capi`, `osatura-wasm`, `osatura-gpu` a pre `scripts/`: môžete ich zlinkovať do vlastného programu, otvoreného či uzavretého; zmeny týchto súborov sa musia zverejniť pod MPL.
* **AGPL-3.0-or-later** pre `osatura-cli` (príkazový riadok a štúdio) a `osatura-gui` (okno okolo neho). Ak ho upravíte a umožníte iným s ním pracovať cez sieť, oddiel 13 vyžaduje, aby ste im ponúkli svoj zdrojový kód: `osatura studio --source-url URL` zverejní, kde sa nachádza; ponuku nesú `/source` a `osatura --version`.
* **CC-BY-4.0** pre dokumentáciu a syntetické zdroje (vrátane syntetického modelu detektora tváre).
* **Vaše projekty a vykreslenia zostávajú vaše.**
* Názov a logo nie sú pokryté týmito licenciami ([TRADEMARK.md](TRADEMARK.md)). Patentový stav nebol posúdený ([docs/PATENT_NOTES.md](docs/PATENT_NOTES.md)). Komerčná alebo duálna licencia pre prispený kód nie je možná bez licenčnej zmluvy prispievateľa a žiadna neexistuje.
* Crates tretích strán: 363 v inventári z 24. okt. 2026 (všetky platformy a ciele dohromady, čo zahŕňa crates okennej aplikácie len pre Windows / macOS / Linux; konkrétna binárka obsahuje podmnožinu), všetky permisívne okrem šiestich crates so slabým copyleftom MPL-2.0: `smartstring` za voliteľnou funkciou `scripting` a piatich (`cssparser`, `cssparser-macros`, `dtoa-short`, `selectors`, `option-ext`), ktoré môže zatiahnuť len okenná aplikácia `osatura-gui` ([docs/THIRD_PARTY.md](docs/THIRD_PARTY.md)). ffmpeg sa nikdy nedodáva.

Pozri [COPYRIGHT](COPYRIGHT), [LICENSES/](LICENSES/) a [LICENSING.md](LICENSING.md). Nič z toho nie je právne poradenstvo; posúdenie právnikom stále chýba.

## Prispievanie

Príspevky sú vítané pod licenciou tej časti, ktorú menia. Prečítajte si [CONTRIBUTING.md](CONTRIBUTING.md) (každý commit potrebuje riadok `Signed-off-by`, DCO 1.1), [CLEANROOM.md](CLEANROOM.md) (implementujte len z verejných zdrojov; nekopírujte z proprietárneho ani nekompatibilne licencovaného kódu) a [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md) (konvencie, kontrolný zoznam pre nový modul, testy). Dobré prvé príspevky: oprava z [docs/LIMITATIONS.md](docs/LIMITATIONS.md), skutočné vykonanie kontrolného zoznamu WebAssembly, test spustiteľných súborov pre Windows / macOS na skutočnej pracovnej ploche, benchmark na skutočnom GPU.

Bezpečnostné problémy: neotvárajte verejný issue; postupujte podľa [docs/SECURITY.md](docs/SECURITY.md) oddiel 10.

## Podpora

OSATURA vyvíja Alexandru-Ionuț Chiuță (Alexio). Ak je pre vás užitočná, môžete prácu podporiť:

* Buy Me a Coffee: <https://buymeacoffee.com/echo.of.the.strings>
* Patreon: <https://patreon.com/c/alexio_tf>

Kontakt na správcu (vypisuje ho aj `osatura --version`): alexio@trom.tf.

## Poďakovanie

* Autorom verejných článkov a učebníc, ktoré algoritmy sledujú, uvedeným po moduloch v [CLEANROOM.md](CLEANROOM.md) (Bézierova a splajnová matematika, inverzná kinematika, lineárny skinning so zmiešavaním, súradnice strednej hodnoty, aproximácia kriviek a ďalšie).
* Otvoreným špecifikáciám, ktoré OSATURA číta a zapisuje: SVG, OpenRaster, OCA, Lottie/dotLottie, glTF, APNG, WebM, OpenEXR, BVH, PNG, GIF.
* Crates Rustu, na ktorých stojí, uvedeným s ich licenciami v [docs/THIRD_PARTY.md](docs/THIRD_PARTY.md), najmä `tiny-skia`, `serde`, `png`, `zip`, `rhai` a `wgpu`.
* Všetkým, ktorí projekt podporujú prostredníctvom vyššie uvedených odkazov.
