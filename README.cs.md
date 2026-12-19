<!-- SPDX-License-Identifier: CC-BY-4.0 -->
<!-- Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio) -->
# OSATURA

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · **Čeština** · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

**Languages:** [English](https://github.com/chiuta/osatura/blob/main/README.md) · [Română](https://github.com/chiuta/osatura/blob/main/README.ro.md) · [Français](https://github.com/chiuta/osatura/blob/main/README.fr.md) · [Italiano](https://github.com/chiuta/osatura/blob/main/README.it.md) · [Español](https://github.com/chiuta/osatura/blob/main/README.es.md) · [Português](https://github.com/chiuta/osatura/blob/main/README.pt.md) · [Deutsch](https://github.com/chiuta/osatura/blob/main/README.de.md) · [Magyar](https://github.com/chiuta/osatura/blob/main/README.hu.md)

**Engine pro 2D vektorový rigging a animaci v Rustu: kosti, IK, skinning, deformátory, běhové prostředí se stavovým automatem, sada nástrojů pro příkazový řádek, studio v prohlížeči a vestavitelné knihovny, to vše v jednom workspace.**

![Postava z boku s hlavou, uchem, culíkem, trupem, pažemi s prsty, nohama a chodidly, která kráčí na místě po pohybující se zemi; skutečný výstup příkazu osatura export na vestavěném demo projektu](docs/img/walk.gif)

*Co umí vytvořit: vestavěná kráčející postava, exportovaná příkazy `osatura demo-person` a `osatura export` (celý projekt je jeden soubor JSON). Vyzkoušejte to za dvě minuty: [docs/GETTING_STARTED.md](docs/GETTING_STARTED.md).*

**[Zásady podepisování kódu](CODE_SIGNING_POLICY.md)** · [Soukromí](PRIVACY.md) · [Stažení](#download)

## Shrnutí a filozofie

OSATURA umožňuje vytvořit postavu nebo scénu z vektorových tvarů a obrázků, opatřit ji kostmi a omezeními (constraints), animovat ji pomocí klíčů, klipů a fyziky a vyexportovat ji jako GIF, video, Lottie, glTF, samostatný HTML přehrávač nebo interaktivní runtime. Skládá se z malých deterministických částí: stejný projekt a stejné seed dávají stejné pixely, každý nástroj čte a zapisuje zdokumentovaný projekt ve formátu JSON a každý příkaz funguje z terminálu, takže animaci lze skriptovat, revidovat, porovnávat (diff) a testovat jako zdrojový kód.

Zásady, které projekt utvářejí:

* **Nezávislá implementace.** Napsáno podle veřejných specifikací, odborných článků a učebnicové matematiky. Seznamy funkcí konkurence byly použity pouze pro určení *rozsahu*; žádný cizí zdrojový kód nebyl zkopírován a projekt nečte ani nezapisuje žádný proprietární formát. Nejde o striktní proces clean-room (viz [CLEANROOM.md](CLEANROOM.md), včetně zveřejnění rešerše) a projekt není spojen s programem Moho ani žádným jiným komerčním produktem, není z něj odvozen ani s ním kompatibilní. Kód byl z velké části napsán s pomocí modelu umělé inteligence.
* **Upřímný stav.** Každá funkce je popsána spolu s tím, co *nedělá* ([docs/LIMITATIONS.md](docs/LIMITATIONS.md), [ROADMAP.md](ROADMAP.md) oddíl 9).
* **Bezpečné ve výchozím nastavení.** Žádné panics na vstupu, kontroly konečných hodnot, limity zdrojů, atomické zápisy, cesty k assetům omezené na složku projektu ([docs/SECURITY.md](docs/SECURITY.md)).
* **Nejprve otevřené formáty.** OpenRaster, OCA, SVG, Lottie, glTF, APNG, WebM, EXR; záměrně žádné proprietární formáty souborů.
* **Malý počet závislostí** s licenční politikou kontrolovanou testy a `cargo deny`.

## Stav

*Název: projekt se do 24. října 2026 jmenoval ARMATURA a po průzkumu ochranných známek byl přejmenován na OSATURA ([docs/LIMITATIONS.md](docs/LIMITATIONS.md) L-78). Přejmenován byl také repozitář a adresa webu (staré odkazy na repozitář přesměrovávají).*

> **Alfa. Poslední zveřejněné předběžné vydání: `v0.1.0-alpha.5`.** Spustitelné soubory pro Windows x86-64, macOS arm64 a Linux x86-64 a modul WebAssembly sestavuje GitHub Actions a připojuje je k *návrhu* předběžného vydání (draft) na <https://github.com/chiuta/osatura/releases> (návrh je viditelný jen vlastníkovi, dokud jej ručně nezveřejní). Všechny crates mají stále verzi `0.1.0`; „v0.5 / v0.6 / v0.7“ jsou v historii *úrovně funkcí*, nikoli čísla vydání ([CHANGELOG.md](CHANGELOG.md)).
>
> | Ověřeno | Neověřeno |
> |---|---|
> | **Lokálně (Linux x86-64, 24. října 2026):** 1343 testů `cargo test --workspace --exclude osatura-gpu --exclude osatura-gui` plus 19 doc-testů projde (crate pro GPU potřebuje adaptér a crate pro okna desktop; před tím byl počet včetně crate pro GPU 1368). **Na GitHub Actions (24. října 2026, toolchain 1.97.0):** sada testů a `clippy -D warnings` projdou na Linuxu, macOS (arm64) a Windows; `cargo deny` a `reuse lint` projdou; modul WebAssembly se sestaví pro `wasm32-unknown-unknown` a test wrapperu projde proti skutečnému modulu pod Node 20; vydané binárky projdou smoke testem (`--version`, `demo`, `check`, `render`) a `osatura-studio --selftest` běží na Windows a macOS. Pět smoke testů studia v headless Chromiu lokálně projde (CI je nespouští); CLI, fasáda v Rustu a C ABI (také pod ASan/UBSan) byly spuštěny s příklady z dokumentace | **Žádný člověk nepoužil spustitelné soubory na skutečném desktopu s Windows nebo macOS**: spouštěč pro dvojklik ve Windows a okenní aplikace `osatura-studio` (WebView2 / WKWebView) byly v CI jen zkompilovány a otestovány selftestem; binárky **nejsou podepsané kódem** (SmartScreen „Neznámý vydavatel“, macOS Gatekeeper); linuxová binárka byla sestavena jen na runneru s Ubuntu; **modul WebAssembly byl spuštěn jen v headless Chromiu** (Firefox a Safari nebyly zkoušeny; asi 73 ms na snímek 640x480 bez GPU); studio nikdy nepoužil člověk v produkci ani v jiném prohlížeči než Chromium; nikdy nebyla použita skutečná GPU (pouze softwarový adaptér), webkamera, fotografie ani soubor se záznamem pohybu (motion capture); žádný bezpečnostní audit, revize právníkem ani patentová rešerše |
>
> Než se na cokoli spolehnete, přečtěte si [docs/LIMITATIONS.md](docs/LIMITATIONS.md) (78 očíslovaných omezení se závažností a obejitím).

## Živé demo a příklady animací

* **Živé demo (v prohlížeči, hostované): plánováno.** Dnes neexistuje žádné hostované demo ani webová adresa, na kterou by bylo možné odkázat. Do té doby můžete studio vyzkoušet lokálně (`osatura studio demo.json --port 8080`, viz Rychlý start) nebo, až vydání existuje, pomocí archivu `osatura-web.tar.gz`; demo stránka WebAssembly byla zatím načtena jen v headless Chromiu bez souboru `.wasm` ([docs/WASM.md](docs/WASM.md)), takže nečekejte ověřené vykreslování v prohlížeči.
* **Příklady animací, které v tomto repozitáři existují** (ověřeno v seznamu souborů, při této revizi znovu nevykresleno):
  * [`docs/img/walk.gif`](docs/img/walk.gif): vestavěná kráčející postava, skutečný výstup `osatura export` (obrázek na začátku této stránky); [`docs/img/walk-cycle.png`](docs/img/walk-cycle.png): stejný cyklus jako sheet.
  * [`docs/examples/pip.svg`](docs/examples/pip.svg) a [`docs/examples/pip-rig.rhai`](docs/examples/pip-rig.rhai): kresba a skript, který ji opatří rigem a chůzovým cyklem, použité krok za krokem v [docs/TUTORIAL_SVG.md](docs/TUTORIAL_SVG.md) (výsledek: [`docs/img/tutorial-svg-walk.png`](docs/img/tutorial-svg-walk.png)).
  * `osatura demo` (demo rigu, 48 snímků) a `osatura demo-fx` (tekutina, booleovské operace, částice) generují projektové soubory, které si můžete sami vykreslit a exportovat.
  * Další animované příklady: zatím nepřidány (plánováno).

## Vyspělost: kde začít

OSATURA má mnohem více funkcí, než kolik může ověřit jediný člověk. Tato tabulka říká, kam autor soustředí úsilí nejdříve. **Je to záměr, nikoli záruka kvality: dosud nic z toho nepoužil žádný jiný animátor než autor** ([docs/LIMITATIONS.md](docs/LIMITATIONS.md)).

| Úroveň | Co | Co to znamená |
|---|---|---|
| Jádro | Formát projektu, kosti, IK, skinning, klíče a easing, vykreslování, export do GIF, PNG, SVG, Lottie a HTML, příkazový řádek `osatura`, základy studia | Opravováno jako první, pokryto nejvíce testy, začněte zde ([tutoriál](docs/TUTORIAL_SVG.md)) |
| Podporováno | Deformátory, fyzika, stavové automaty, import SVG a OpenRaster, knihovna v C, modul WebAssembly | Funguje v testech; méně pohledů na něj |
| Experimentální | Retargeting mocapu, lip-sync a řeč, detekce obličeje, živý vstup, spolupráce, správa verzí, export na cílovou velikost, úroveň detailu, vykreslování na GPU | Počítejte s nedostatky a změnami; zatím na tom nestavte |

## Stažení

Předsestavené archivy, jakmile vlastník zveřejní návrh vydání, jsou na [stránce Releases](https://github.com/chiuta/osatura/releases) projektu. **[Zásady podepisování kódu](CODE_SIGNING_POLICY.md)** · [Soukromí](PRIVACY.md) (programy nic neposílají po síti, pokud o to nepožádáte) · [Odinstalace](docs/UNINSTALL.md) · [Ověření stažení](docs/VERIFY_DOWNLOADS.md)

| Archiv | Obsah |
|---|---|
| `osatura-windows-x86_64.zip` | `osatura.exe` (příkazový řádek + server studia), `osatura-studio.exe` (okenní aplikace), knihovna v C a hlavičkový soubor, licence, upozornění třetích stran |
| `osatura-macos-arm64.tar.gz` | `osatura`, `osatura-studio` (pouze Apple silicon), knihovna v C a hlavičkový soubor, licence, upozornění |
| `osatura-linux-x86_64.tar.gz` | `osatura`, knihovna v C a hlavičkový soubor, licence, upozornění (bez okenní aplikace: použijte `osatura studio` a prohlížeč); vyžaduje glibc 2.35+ (Ubuntu 22.04+, Debian 12+, Fedora 36+) |
| `osatura-linux-x86_64-musl.tar.gz` | statický `osatura` (musl libc, nejsou třeba systémové knihovny) pro starší distribuce jako RHEL/Rocky/Alma 8 a 9, Debian 10 a 11, Ubuntu 20.04; bez knihovny v C; asi o 5–50 % pomalejší než sestavení s glibc. **Není v alpha.4**: začne se objevovat s příštím vydáním |
| `osatura-web.tar.gz` | `osatura_wasm.wasm`, `osatura.js`, demo `index.html` (spuštěno jen v headless Chromiu, viz [docs/WASM.md](docs/WASM.md)) |
| `SHA256SUMS.txt` | každé stažení s ním porovnejte |
| `*.sigstore.json` | podpis Sigstore každého souboru ([docs/VERIFY_DOWNLOADS.md](docs/VERIFY_DOWNLOADS.md)) |

* **Windows:** dvojklikem na `osatura.exe` vytvoříte `Documents\OSATURA\first-rig.json` (demo kráčející postavy: hlava s uchem, ruce s prsty, nohy s prsty u nohou) a otevřete studio v prohlížeči, nebo dvojklikem na `osatura-studio.exe` otevřete vlastní okno. Oba programy zatím nejsou podepsány Authenticode ([Zásady podepisování kódu](CODE_SIGNING_POLICY.md)): ve SmartScreenu zvolte *Další informace* a poté *Přesto spustit*. Nic se neinstaluje: chcete-li OSATURA odstranit, smažte složku a soubory uvedené v [docs/UNINSTALL.md](docs/UNINSTALL.md). Viz [docs/GETTING_STARTED.md](docs/GETTING_STARTED.md).
* **macOS:** při prvním spuštění program schvalte v *Nastavení systému > Soukromí a zabezpečení*.
* **Zdroj:** každý archiv uvádí commit, ze kterého byl sestaven; části pod AGPL jsou poskytovány s nabídkou zdrojového kódu (`osatura --version`, `/source`).

## Funkce podle oblastí

Podrobnosti a přesné volby: [docs/CLI_REFERENCE.md](docs/CLI_REFERENCE.md); co je částečné nebo chybí: [docs/LIMITATIONS.md](docs/LIMITATIONS.md).

* **Model kreslení.** Vektorové cesty, výplně, tahy (čárkované, s proměnnou šířkou), lineární a radiální přechody, masky, režimy prolnutí, efekty na jednotlivých vrstvách (rozostření, stín, tónování, výplň), obrazové vrstvy s mesh warpem, tekuté metaballs, booleovské operace s polygony, deterministické částice, multiplane kamera s uloženými záběry, hloubka ostrosti.
* **Rigging.** Kosti s přímou kinematikou; dvoukostní, měkké, natahovací a FABRIK IK; limity, constraints, pružiny; skinning s nástroji pro váhy; deformátory lattice, spine, morph, wobble a cage; trasování meshe z alfa kanálu; pivoty warpu a glue; ovladače (drivers: posuvníky, joysticky, přepínání pohledů); sady skinů; auto-rig podle názvů vrstev; ořez očí; layoutové kontejnery a posuvné oblasti.
* **Animace.** Klíče s easingem Bézier/step/spring/bounce, výrazy a řízené kanály, přepínací vrstvy, takes a vrstvený zásobník klipů, převod na smyčku a na animaci na místě, zámek chodidla, magnety, sledování cesty, generátory idle a překryvu, fyzika řetězů/vlasů/látky, lip-sync ze zvuku nebo přepisu, pohyb hlavy reagující na řeč, retargeting BVH, živý vstup (MIDI, myš, gamepad, landmarky z webkamery, které dodáte), zvukové stopy s ořezem, prolínáním a mixem.
* **Runtime.** Stavové automaty s 1-D blend trees, datová vazba, fyzika posouvání, úroveň detailu s mezní chybou, sandbox pro skriptování Rhai, agentní server (MCP) nad operacemi patch.
* **Výstup.** SVG, PNG, sekvence PNG a sprite sheety, GIF, APNG, MP4/WebM (přes ffmpeg), samostatný HTML přehrávač, Lottie a dotLottie, binární glTF 2.0, OpenEXR/16bitové PNG, OCA; export na cílovou velikost (`export-fit`). Import: SVG, OpenRaster, Lottie, BVH, sekvence PNG/GIF/APNG.
* **Nástroje kvality.** `check`, `lint`, sémantický `diff`, fuzzing póz s tepelnými mapami, animační CI s percepčním diffem a zlatými snímky (golden frames) ([docs/CI.md](docs/CI.md)), správa verzí se sémantickým merge (`vcs`), bezpečnostní kontroly blikání a pohybu.
* **Studio.** Editor v prohlížeči poskytovaný příkazovým řádkem: gizma na plátně, časová osa, dope sheet a editor grafů, překryvy, paleta příkazů a zkratky, undo/redo, víceuživatelská úprava v reálném čase s volitelným tokenem a trvalým logem ([docs/STUDIO.md](docs/STUDIO.md)).
* **Knihovny.** Stabilní fasáda v Rustu ([docs/API.md](docs/API.md)), C ABI ([docs/C_ABI.md](docs/C_ABI.md)), modul WebAssembly a wrapper v JavaScriptu (sestavováno a testováno pod Node v CI, spuštěno jen v headless Chromiu; [docs/WASM.md](docs/WASM.md)), volitelný renderer wgpu.

## Rychlý start

Požadavky: aktuální stabilní toolchain Rustu (nebo předsestavený archiv z oddílu [Stažení](#download): přeskočte řádek `cargo build` a použijte rozbalený `osatura`). `ffmpeg` je potřeba jen pro export MP4/WebM a pro zvuk mp3/ogg; nikdy se nedodává v balíčku. Každý příkaz níže byl pro tento README spuštěn (debug sestavení, Linux). Release sestavení (`cargo build --release`) jsou při vykreslování mnohem rychlejší a používají se stejně s `target/release`.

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

`voice.wav` je libovolný mono nebo stereo soubor WAV, který poskytnete. Studio naslouchá pouze na `127.0.0.1` a odmítá požadavky pro jiné názvy hostitelů; než je začnete sdílet, přečtěte si [docs/SECURITY.md](docs/SECURITY.md).

Použití knihoven:

```sh
cargo build -p osatura-capi                      # target/debug/libosatura_capi.so and .a
gcc -std=c99 -o smoke osatura-capi/tests/smoke.c -Ltarget/debug -losatura_capi
LD_LIBRARY_PATH=target/debug ./smoke demo.json    # abi 1, 48 frames, 320x240, rc=0, checksum=...
```

Fasáda v Rustu je `osatura_core::prelude` ([docs/API.md](docs/API.md)); další příklady v C a Pythonu jsou v [docs/C_ABI.md](docs/C_ABI.md).

Testy (asi 14 minut v debug sestavení na sdíleném stroji; viz [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md)):

```sh
cargo test --workspace
cargo test --doc -p osatura-core
cargo test -p osatura-cli --test spdx_audit
```

## Struktura repozitáře

| Cesta | Obsah | Licence |
|---|---|---|
| `osatura-core/` | engine, formáty, nástroje, stabilní fasáda `api` | MPL-2.0 |
| `osatura-cli/` | binárka `osatura`, server studia a spolupráce, end-to-end a smoke testy | AGPL-3.0-or-later |
| `osatura-gui/` | `osatura-studio`, studio v nativním okně (Windows a macOS; na Linuxu zástupná implementace) | AGPL-3.0-or-later |
| `osatura-capi/` | C ABI (`osatura.h`, sdílená a statická knihovna) | MPL-2.0 |
| `osatura-wasm/` | ABI WebAssembly, wrapper v JavaScriptu, demo stránka (sestavováno v CI) | MPL-2.0 |
| `osatura-gpu/` | volitelný renderer wgpu (není výchozím členem) | MPL-2.0 |
| `docs/` | dokumentace (CC-BY-4.0) a generované soubory třetích stran | CC-BY-4.0 |
| `.github/workflows/` | CI (`ci.yml`) a sestavení vydání (`release.yml`) | MPL-2.0 |
| `scripts/` | `e2e.sh`, `licence-audit.sh` | MPL-2.0 |
| `LICENSES/`, `REUSE.toml`, `deny.toml` | texty licencí, metadata licencí, politika závislostí | - |
| `ROADMAP.md`, `FEATURES.md`, `CLEANROOM.md`, `LICENSING.md`, `TRADEMARK.md`, `CONTRIBUTING.md`, `CHANGELOG.md` | projektové dokumenty | CC-BY-4.0 |

## Mapa dokumentace

Začněte v [docs/INDEX.md](docs/INDEX.md) (všechny dokumenty, cílové skupiny, cesty čtením).

| Stránka | Pro |
|---|---|
| [docs/GETTING_STARTED.md](docs/GETTING_STARTED.md) | první projekt, vykreslení, export |
| [docs/CLI_REFERENCE.md](docs/CLI_REFERENCE.md) | každý příkaz a volba |
| [docs/STUDIO.md](docs/STUDIO.md) | editor v prohlížeči |
| [docs/RIGGING_GUIDE.md](docs/RIGGING_GUIDE.md) | tvorba rigů |
| [docs/ANIMATION_GUIDE.md](docs/ANIMATION_GUIDE.md) | animace, klipy, fyzika, zvuk |
| [docs/PROJECT_FORMAT.md](docs/PROJECT_FORMAT.md) | formát projektu JSON |
| [docs/EXPORT_FORMATS.md](docs/EXPORT_FORMATS.md) | co každý formát nese a co zahazuje |
| [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) | návrh a moduly |
| [docs/GLOSSARY.md](docs/GLOSSARY.md) | pojmy |
| [docs/FAQ.md](docs/FAQ.md) | časté otázky |
| [docs/API.md](docs/API.md) | fasáda v Rustu 1.4 |
| [docs/C_ABI.md](docs/C_ABI.md) | rozhraní C |
| [docs/WASM.md](docs/WASM.md) | WebAssembly (sestavováno v CI, spuštěno jen v headless Chromiu) |
| [docs/CI.md](docs/CI.md) | animační CI |
| [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md) | sestavení, testy, konvence, vydání |
| [docs/SECURITY.md](docs/SECURITY.md) | model hrozeb a zabezpečení |
| [CODE_SIGNING_POLICY.md](CODE_SIGNING_POLICY.md) · [PRIVACY.md](PRIVACY.md) · [docs/UNINSTALL.md](docs/UNINSTALL.md) | zásady podepisování kódu, soukromí, odinstalace |
| [docs/LIMITATIONS.md](docs/LIMITATIONS.md) | známá omezení |
| [docs/PATENT_NOTES.md](docs/PATENT_NOTES.md), [docs/THIRD_PARTY.md](docs/THIRD_PARTY.md), [docs/THIRD_PARTY_NOTICES.md](docs/THIRD_PARTY_NOTICES.md) | patenty, licence závislostí |
| [CHANGELOG.md](CHANGELOG.md), [ROADMAP.md](ROADMAP.md), [FEATURES.md](FEATURES.md) | historie, plán a podrobný stav, matice funkcí |
| [CLEANROOM.md](CLEANROOM.md), [LICENSING.md](LICENSING.md), [TRADEMARK.md](TRADEMARK.md), [CONTRIBUTING.md](CONTRIBUTING.md) | původ, licence, zásady pro název, pravidla přispívání |

## Shrnutí licencí

* **MPL-2.0** pro knihovny `osatura-core`, `osatura-capi`, `osatura-wasm`, `osatura-gpu` a pro `scripts/`: můžete je přilinkovat do vlastního programu, otevřeného i uzavřeného; změny těchto souborů musí být zveřejněny pod MPL.
* **AGPL-3.0-or-later** pro `osatura-cli` (příkazový řádek a studio) a `osatura-gui` (okno kolem něj). Pokud jej upravíte a umožníte ostatním s ním pracovat přes síť, oddíl 13 vyžaduje, abyste jim nabídli svůj zdrojový kód: `osatura studio --source-url URL` zveřejní, kde se nachází; `/source` a `osatura --version` obsahují nabídku.
* **CC-BY-4.0** pro dokumentaci a syntetické assety (včetně syntetického modelu detektoru obličeje).
* **Vaše projekty a vykreslené výstupy zůstávají vaše.**
* Název a logo na ně se tyto licence nevztahují ([TRADEMARK.md](TRADEMARK.md)). Patentový status nebyl posouzen ([docs/PATENT_NOTES.md](docs/PATENT_NOTES.md)). Komerční nebo duální licence pro přispěný kód není možná bez smlouvy o licenci přispěvatele (contributor licence agreement) a žádná neexistuje.
* Crates třetích stran: 363 v inventuře z 24. října 2026 (všechny platformy a cíle dohromady, což zahrnuje crates okenní aplikace pouze pro Windows / macOS / Linux; konkrétní binárka obsahuje podmnožinu), všechny permisivní kromě šesti crates se slabým copyleftem MPL-2.0: `smartstring` za volitelnou funkcí `scripting` a pět (`cssparser`, `cssparser-macros`, `dtoa-short`, `selectors`, `option-ext`), které může zavléct jen okenní aplikace `osatura-gui` ([docs/THIRD_PARTY.md](docs/THIRD_PARTY.md)). ffmpeg se nikdy nedodává v balíčku.

Viz [COPYRIGHT](COPYRIGHT), [LICENSES/](LICENSES/) a [LICENSING.md](LICENSING.md). Nic z toho není právní poradenství; revize právníkem stále chybí.

## Přispívání

Příspěvky jsou vítány pod licencí té části, kterou mění. Přečtěte si [CONTRIBUTING.md](CONTRIBUTING.md) (každý commit potřebuje řádek `Signed-off-by`, DCO 1.1), [CLEANROOM.md](CLEANROOM.md) (implementujte jen z veřejných zdrojů; nekopírujte z proprietárního nebo nekompatibilně licencovaného kódu) a [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md) (konvence, kontrolní seznam pro nový modul, testy). Dobré první příspěvky: oprava z [docs/LIMITATIONS.md](docs/LIMITATIONS.md), skutečné provedení kontrolního seznamu pro WebAssembly, test spustitelných souborů pro Windows / macOS na skutečném desktopu, benchmark na skutečné GPU.

Bezpečnostní problémy: neotevírejte veřejný issue; postupujte podle [docs/SECURITY.md](docs/SECURITY.md) oddíl 10.

## Podpora

OSATURA vyvíjí Alexandru-Ionuț Chiuță (Alexio). Pokud vám je užitečná, můžete práci podpořit:

* Buy Me a Coffee: <https://buymeacoffee.com/echo.of.the.strings>
* Patreon: <https://patreon.com/c/alexio_tf>

Kontakt na správce (vypisuje jej také `osatura --version`): alexio@trom.tf.

## Poděkování

* Autorům veřejných odborných článků a učebnic, podle nichž algoritmy postupují, jmenovaným u každého modulu v [CLEANROOM.md](CLEANROOM.md) (matematika Bézierových křivek a splinů, inverzní kinematika, lineární blend skinning, souřadnice střední hodnoty (mean-value coordinates), proložení křivek a další).
* Otevřeným specifikacím, které OSATURA čte a zapisuje: SVG, OpenRaster, OCA, Lottie/dotLottie, glTF, APNG, WebM, OpenEXR, BVH, PNG, GIF.
* Crates Rustu, na nichž staví, uvedeným s jejich licencemi v [docs/THIRD_PARTY.md](docs/THIRD_PARTY.md), zejména `tiny-skia`, `serde`, `png`, `zip`, `rhai` a `wgpu`.
* Všem, kdo projekt podporují prostřednictvím výše uvedených odkazů.
