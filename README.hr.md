<!-- SPDX-License-Identifier: CC-BY-4.0 -->
<!-- Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio) -->
# OSATURA

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · **Hrvatski** · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

**Languages:** [English](https://github.com/chiuta/osatura/blob/main/README.md) · [Română](https://github.com/chiuta/osatura/blob/main/README.ro.md) · [Français](https://github.com/chiuta/osatura/blob/main/README.fr.md) · [Italiano](https://github.com/chiuta/osatura/blob/main/README.it.md) · [Español](https://github.com/chiuta/osatura/blob/main/README.es.md) · [Português](https://github.com/chiuta/osatura/blob/main/README.pt.md) · [Deutsch](https://github.com/chiuta/osatura/blob/main/README.de.md) · [Magyar](https://github.com/chiuta/osatura/blob/main/README.hu.md)

**Alat za 2D vektorski rigging i animaciju u Rustu: kosti, IK, skinning, deformatori, izvršno okruženje sa strojem stanja, alatni okvir naredbenog retka, preglednički studio i ugradive biblioteke, sve u jednom radnom prostoru.**

![Lik viđen sa strane, s glavom, uhom, konjskim repom, trupom, rukama s prstima, nogama i stopalima, koji hoda u mjestu po tlu koje klizi mimo njega; stvarni izlaz naredbe osatura export na ugrađenom demo projektu](docs/img/walk.gif)

*Što stvara: ugrađena osoba koja hoda, izvezena naredbama `osatura demo-person` i `osatura export` (cijeli projekt je jedna JSON datoteka). Isprobajte za dvije minute: [docs/GETTING_STARTED.md](docs/GETTING_STARTED.md).*

**[Pravilnik o potpisivanju koda](CODE_SIGNING_POLICY.md)** · [Privatnost](PRIVACY.md) · [Preuzimanje](#download)

## Sažetak i filozofija

OSATURA vam omogućuje da izgradite lik ili scenu od vektorskih oblika i slika, opremite ih kostima i ograničenjima, animirate ključevima, isječcima i fizikom te ih izvezete kao GIF, video, Lottie, glTF, samostalan HTML player ili interaktivno izvršno okruženje. Sastavljena je od malih, determinističkih dijelova: isti projekt i isto sjeme daju iste piksele, svaki alat čita i piše dokumentirani JSON projekt, a svaka naredba radi iz terminala, pa se animacija može pisati skriptama, pregledavati, uspoređivati i testirati kao izvorni kod.

Načela koja oblikuju projekt:

* **Neovisna implementacija.** Napisana prema javnim specifikacijama, radovima i udžbeničkoj matematici. Popisi značajki konkurenata konzultirani su samo za *opseg*; nije kopiran nikakav tuđi izvorni kod, a projekt ne čita niti piše nijedan vlasnički format. Nije to strogi postupak „čiste sobe” (vidi [CLEANROOM.md](CLEANROOM.md), uključujući objavu istraživanja) i nije povezana s programom Moho ni s bilo kojim drugim komercijalnim proizvodom, nije iz njega izvedena niti je s njim kompatibilna. Kod je većim dijelom napisan uz pomoć AI modela.
* **Iskren status.** Svaka je značajka opisana zajedno s onim što *ne* radi ([docs/LIMITATIONS.md](docs/LIMITATIONS.md), [ROADMAP.md](ROADMAP.md) odjeljak 9).
* **Sigurno prema zadanim postavkama.** Bez panike na ulazu, provjere konačnih vrijednosti, ograničenja resursa, atomarni zapisi, putanje resursa ograničene na mapu projekta ([docs/SECURITY.md](docs/SECURITY.md)).
* **Najprije otvoreni formati.** OpenRaster, OCA, SVG, Lottie, glTF, APNG, WebM, EXR; po zamisli nema vlasničkih formata datoteka.
* **Mali otisak ovisnosti** s politikom licencija koju provjeravaju testovi i `cargo deny`.

## Status

*Naziv: projekt se do 24. 10. 2026. zvao ARMATURA, a nakon pretrage žigova preimenovan je u OSATURA ([docs/LIMITATIONS.md](docs/LIMITATIONS.md) L-78). Preimenovani su i repozitorij i adresa web-mjesta (stare veze na repozitorij preusmjeravaju).*

> **Alfa. Najnovije objavljeno pretizdanje: `v0.1.0-alpha.5`.** Izvršne datoteke za Windows x86-64, macOS arm64 i Linux x86-64 te WebAssembly modul gradi GitHub Actions i prilaže *skicu* pretizdanja na <https://github.com/chiuta/osatura/releases> (skica je vidljiva samo vlasniku dok je ručno ne objavi). Svi paketi (crates) i dalje su verzije `0.1.0`; „v0.5 / v0.6 / v0.7” su *razine značajki* u povijesti, a ne brojevi izdanja ([CHANGELOG.md](CHANGELOG.md)).
>
> | Provjereno | Neprovjereno |
> |---|---|
> | **Lokalno (Linux x86-64, 24. 10. 2026.):** prolazi 1343 testa naredbe `cargo test --workspace --exclude osatura-gpu --exclude osatura-gui` plus 19 doc-testova (GPU paket treba adapter, a prozorski paket radnu površinu; prije toga je broj s uključenim GPU paketom bio 1368). **Na GitHub Actions (24. 10. 2026., toolchain 1.97.0):** testni skup i `clippy -D warnings` prolaze na Linuxu, macOS-u (arm64) i Windowsu; `cargo deny` i `reuse lint` prolaze; WebAssembly modul gradi se za `wasm32-unknown-unknown`, a test omotača prolazi nad pravim modulom pod Node 20; izdane izvršne datoteke prolaze dimni test (`--version`, `demo`, `check`, `render`), a `osatura-studio --selftest` radi na Windowsu i macOS-u. Pet dimnih testova studija u headless Chromiumu prolazi lokalno (CI ih ne pokreće); CLI, Rust fasada i C ABI (također pod ASan/UBSan) pokretani su s primjerima iz dokumentacije | **Nijedna osoba nije koristila izvršne datoteke na pravoj radnoj površini Windowsa ili macOS-a**: Windows pokretač dvoklikom i prozorska aplikacija `osatura-studio` (WebView2 / WKWebView) samo su prevedeni i samotestirani u CI-ju; datoteke **nisu potpisane kodom** (SmartScreen „Nepoznati izdavač”, macOS Gatekeeper); Linux datoteka izgrađena je samo na Ubuntu runneru; **WebAssembly modul pokretan je samo u headless Chromiumu** (Firefox i Safari nisu isprobani; oko 73 ms po okviru 640x480 bez GPU-a); studio nikad nije koristila osoba u produkciji, niti u pregledniku osim Chromiuma; nikada nije korišten pravi GPU (samo softverski adapter), web-kamera, fotografija ni datoteka snimanja pokreta; nema sigurnosne revizije, pregleda odvjetnika ni pretrage patenata |
>
> Pročitajte [docs/LIMITATIONS.md](docs/LIMITATIONS.md) (78 numeriranih ograničenja s ozbiljnošću i zaobilaznim rješenjem) prije nego što se na bilo što oslonite.

## Demo uživo i primjeri animacija

* **Demo uživo (u pregledniku, hostiran): planiran.** Danas nema hostiranog demoa ni web-adrese na koju bi se uputilo. Do tada studio možete isprobati lokalno (`osatura studio demo.json --port 8080`, vidi Brzi početak) ili, kad izdanje postoji, pomoću arhive `osatura-web.tar.gz`; WebAssembly demo-stranica do sada je učitana samo u headless Chromiumu bez datoteke `.wasm` ([docs/WASM.md](docs/WASM.md)), stoga ne očekujte provjeren prikaz u pregledniku.
* **Primjeri animacija koji postoje u ovom repozitoriju** (provjereni u popisu datoteka, nisu iznova renderirani u ovom pregledu):
  * [`docs/img/walk.gif`](docs/img/walk.gif): ugrađena osoba koja hoda, stvarni izlaz naredbe `osatura export` (slika na vrhu ove stranice); [`docs/img/walk-cycle.png`](docs/img/walk-cycle.png): isti ciklus kao tablica sličica.
  * [`docs/examples/pip.svg`](docs/examples/pip.svg) i [`docs/examples/pip-rig.rhai`](docs/examples/pip-rig.rhai): crtež i skripta koja ga opremi kostima i daje mu ciklus hoda, korišteni korak po korak u [docs/TUTORIAL_SVG.md](docs/TUTORIAL_SVG.md) (rezultat: [`docs/img/tutorial-svg-walk.png`](docs/img/tutorial-svg-walk.png)).
  * `osatura demo` (demo opreme, 48 okvira) i `osatura demo-fx` (tekućina, booleovske operacije, čestice) generiraju projektne datoteke koje možete sami renderirati i izvesti.
  * Više animiranih primjera: još nije dodano (planirano).

## Zrelost: odakle početi

OSATURA ima daleko više značajki nego što ih jedna osoba može validirati. Ova tablica kaže gdje autor najprije ulaže trud. **To je namjera, a ne jamstvo kvalitete: nijedan animator osim autora još nije koristio ništa od toga** ([docs/LIMITATIONS.md](docs/LIMITATIONS.md)).

| Razina | Što | Što to znači |
|---|---|---|
| Jezgra | Format projekta, kosti, IK, skinning, ključevi i ublažavanje (easing), renderiranje, izvoz u GIF, PNG, SVG, Lottie i HTML, naredbeni redak `osatura`, osnove studija | Ispravlja se prvo, pokriveno je najviše testova, počnite ovdje ([vodič](docs/TUTORIAL_SVG.md)) |
| Podržano | Deformatori, fizika, strojevi stanja, uvoz SVG-a i OpenRastera, C biblioteka, WebAssembly modul | Radi u testovima; manje je pogleda na tome |
| Eksperimentalno | Retargeting snimanja pokreta, sinkronizacija usana i govor, otkrivanje lica, ulaz uživo, suradnja, kontrola verzija, izvoz ciljane veličine, razina detalja, GPU renderiranje | Očekujte hrapavosti i promjene; još se nemojte oslanjati na to |

## Preuzimanje

Gotove arhive, nakon što vlasnik objavi skicu izdanja, nalaze se na [stranici izdanja](https://github.com/chiuta/osatura/releases) projekta. **[Pravilnik o potpisivanju koda](CODE_SIGNING_POLICY.md)** · [Privatnost](PRIVACY.md) (programi ne šalju ništa mrežom osim ako to ne zatražite) · [Deinstalacija](docs/UNINSTALL.md) · [Provjera preuzimanja](docs/VERIFY_DOWNLOADS.md)

| Arhiva | Sadržaj |
|---|---|
| `osatura-windows-x86_64.zip` | `osatura.exe` (naredbeni redak + poslužitelj studija), `osatura-studio.exe` (prozorska aplikacija), C biblioteka i zaglavlje, licencije, obavijesti trećih strana |
| `osatura-macos-arm64.tar.gz` | `osatura`, `osatura-studio` (samo Apple silicon), C biblioteka i zaglavlje, licencije, obavijesti |
| `osatura-linux-x86_64.tar.gz` | `osatura`, C biblioteka i zaglavlje, licencije, obavijesti (bez prozorske aplikacije: koristite `osatura studio` i preglednik); treba glibc 2.35+ (Ubuntu 22.04+, Debian 12+, Fedora 36+) |
| `osatura-linux-x86_64-musl.tar.gz` | statički `osatura` (musl libc, nisu potrebne sistemske biblioteke) za starije distribucije kao što su RHEL/Rocky/Alma 8 i 9, Debian 10 i 11, Ubuntu 20.04; bez C biblioteke; oko 5-50 % sporiji od glibc izdanja. **Nije u alpha.4**: počinje sa sljedećim izdanjem |
| `osatura-web.tar.gz` | `osatura_wasm.wasm`, `osatura.js`, demo `index.html` (pokretano samo u headless Chromiumu, vidi [docs/WASM.md](docs/WASM.md)) |
| `SHA256SUMS.txt` | provjerite svako preuzimanje prema njemu |
| `*.sigstore.json` | Sigstore potpis svake datoteke ([docs/VERIFY_DOWNLOADS.md](docs/VERIFY_DOWNLOADS.md)) |

* **Windows:** dvaput kliknite `osatura.exe` da biste stvorili `Documents\OSATURA\first-rig.json` (demo osobe koja hoda: glava s uhom, šake s prstima, stopala s nožnim prstima) i otvorili studio u pregledniku, ili dvaput kliknite `osatura-studio.exe` za zaseban prozor. Oba programa još nisu potpisana Authenticodeom ([Pravilnik o potpisivanju koda](CODE_SIGNING_POLICY.md)): u SmartScreenu odaberite *More info*, zatim *Run anyway*. Ništa se ne instalira: da biste uklonili OSATURA, izbrišite mapu i datoteke navedene u [docs/UNINSTALL.md](docs/UNINSTALL.md). Vidi [docs/GETTING_STARTED.md](docs/GETTING_STARTED.md).
* **macOS:** pri prvom pokretanju odobrite program u *System Settings > Privacy & Security*.
* **Izvorni kod:** svaka arhiva navodi commit iz kojeg je izgrađena; AGPL dijelovi isporučuju se s ponudom izvornog koda (`osatura --version`, `/source`).

## Značajke po područjima

Pojedinosti i točne opcije: [docs/CLI_REFERENCE.md](docs/CLI_REFERENCE.md); što je djelomično ili nedostaje: [docs/LIMITATIONS.md](docs/LIMITATIONS.md).

* **Model crtanja.** Vektorske putanje, ispune, obrisi (crtkani, promjenjive debljine), linearni i radijalni gradijenti, maske, načini miješanja, efekti po sloju (zamućenje, sjena, nijansa, ispuna), slojevi slika s deformacijom mreže, tekući metaballs, poligonske booleovske operacije, deterministične čestice, višeravninska kamera sa spremljenim kadrovima, dubinska oštrina.
* **Rigging.** Kosti s izravnom kinematikom (FK); dvokosni, meki, rastezljivi i FABRIK IK; ograničenja, ograničavači, opruge; skinning s alatima za težine; deformatori rešetke (lattice), kralježnice (spine), morfiranja (morph), treperenja (wobble) i kaveza (cage); trasiranje mreže iz alfa kanala; središta deformacije i lijepljenje; upravljači (klizači, joystickovi, zamjena pogleda); skupovi koža; automatska oprema iz naziva slojeva; izrezivanje oka; spremnici rasporeda i regije pomicanja.
* **Animacija.** Ključevi s Bézierovim/stepenastim/opružnim/odskočnim ublažavanjem, izrazi i upravljani kanali, slojevi prekidača, uzimanja (takes) i slojeviti stog isječaka, pretvorba u petlju i u mjestu, zaključavanje stopala, magneti, praćenje putanje, generatori mirovanja i preklapanja, fizika lanca/kose/tkanine, sinkronizacija usana iz zvuka ili transkripta, pokreti glave svjesni govora, BVH retargeting, ulaz uživo (MIDI, miš, gamepad, orijentiri web-kamere koje vi dostavite), zvučni zapisi s rezanjem, utišavanjem i miješanjem.
* **Izvršno okruženje.** Strojevi stanja s 1-D stablima miješanja, povezivanje podataka, fizika pomicanja, razina detalja s granicom pogreške, Rhai skriptni sandbox, agentski (MCP) poslužitelj nad operacijama zakrpa.
* **Izlaz.** SVG, PNG, PNG sekvence i sprite listovi, GIF, APNG, MP4/WebM (putem ffmpeg-a), samostalan HTML player, Lottie i dotLottie, glTF 2.0 binarni, OpenEXR/16-bitni PNG, OCA; izvoz ciljane veličine (`export-fit`). Uvoz: SVG, OpenRaster, Lottie, BVH, PNG/GIF/APNG sekvence.
* **Alati za kvalitetu.** `check`, `lint`, semantički `diff`, fuzzing poza s toplinskim kartama, animacijski CI s perceptivnom usporedbom i zlatnim okvirima ([docs/CI.md](docs/CI.md)), kontrola verzija sa semantičkim spajanjem (`vcs`), sigurnosne provjere treperenja i pokreta.
* **Studio.** Preglednički uređivač koji poslužuje CLI: gizmoi na platnu, vremenska crta, dope sheet i uređivač grafova, preklapanja, paleta naredbi i prečaci, poništavanje/ponavljanje, višekorisničko uređivanje u stvarnom vremenu s neobveznim tokenom i trajnim zapisnikom ([docs/STUDIO.md](docs/STUDIO.md)).
* **Biblioteke.** Stabilna Rust fasada ([docs/API.md](docs/API.md)), C ABI ([docs/C_ABI.md](docs/C_ABI.md)), WebAssembly modul i JavaScript omotač (izgrađeni i testirani pod Nodeom u CI-ju, pokretani samo u headless Chromiumu; [docs/WASM.md](docs/WASM.md)), neobvezni wgpu renderer.

## Brzi početak

Zahtjevi: noviji stabilni Rust toolchain (ili gotova arhiva iz odjeljka [Preuzimanje](#download): preskočite redak `cargo build` i koristite raspakirani `osatura`). `ffmpeg` treba samo za izvoz MP4/WebM i za mp3/ogg zvuk; nikad nije priložen. Svaka naredba u nastavku pokrenuta je za ovaj README (debug izdanje, Linux). Release izdanja (`cargo build --release`) znatno su brža za renderiranje i koriste se na isti način s `target/release`.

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

`voice.wav` je bilo koja mono ili stereo WAV datoteka koju sami osigurate. Studio osluškuje samo na `127.0.0.1` i odbija zahtjeve za druge nazive računala; prije dijeljenja pročitajte [docs/SECURITY.md](docs/SECURITY.md).

Korištenje biblioteka:

```sh
cargo build -p osatura-capi                      # target/debug/libosatura_capi.so and .a
gcc -std=c99 -o smoke osatura-capi/tests/smoke.c -Ltarget/debug -losatura_capi
LD_LIBRARY_PATH=target/debug ./smoke demo.json    # abi 1, 48 frames, 320x240, rc=0, checksum=...
```

Rust fasada je `osatura_core::prelude` ([docs/API.md](docs/API.md)); više primjera u C-u i Pythonu nalazi se u [docs/C_ABI.md](docs/C_ABI.md).

Testovi (oko 14 minuta u debug izdanju na dijeljenom računalu; vidi [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md)):

```sh
cargo test --workspace
cargo test --doc -p osatura-core
cargo test -p osatura-cli --test spdx_audit
```

## Struktura repozitorija

| Putanja | Sadržaj | Licencija |
|---|---|---|
| `osatura-core/` | pogon, formati, alati, stabilna fasada `api` | MPL-2.0 |
| `osatura-cli/` | binarna datoteka `osatura`, studio i poslužitelj za suradnju, end-to-end i dimni testovi | AGPL-3.0-or-later |
| `osatura-gui/` | `osatura-studio`, studio u izvornom prozoru (Windows i macOS; na Linuxu je zamjenski modul) | AGPL-3.0-or-later |
| `osatura-capi/` | C ABI (`osatura.h`, dijeljena i statička biblioteka) | MPL-2.0 |
| `osatura-wasm/` | WebAssembly ABI, JavaScript omotač, demo-stranica (gradi se u CI-ju) | MPL-2.0 |
| `osatura-gpu/` | neobvezni wgpu renderer (nije zadani član) | MPL-2.0 |
| `docs/` | dokumentacija (CC-BY-4.0) i generirane datoteke trećih strana | CC-BY-4.0 |
| `.github/workflows/` | CI (`ci.yml`) i gradnje izdanja (`release.yml`) | MPL-2.0 |
| `scripts/` | `e2e.sh`, `licence-audit.sh` | MPL-2.0 |
| `LICENSES/`, `REUSE.toml`, `deny.toml` | tekstovi licencija, metapodaci licencija, politika ovisnosti | - |
| `ROADMAP.md`, `FEATURES.md`, `CLEANROOM.md`, `LICENSING.md`, `TRADEMARK.md`, `CONTRIBUTING.md`, `CHANGELOG.md` | projektni dokumenti | CC-BY-4.0 |

## Karta dokumentacije

Počnite od [docs/INDEX.md](docs/INDEX.md) (svi dokumenti, publika, putovi čitanja).

| Stranica | Za |
|---|---|
| [docs/GETTING_STARTED.md](docs/GETTING_STARTED.md) | prvi projekt, renderiranje, izvoz |
| [docs/CLI_REFERENCE.md](docs/CLI_REFERENCE.md) | svaka naredba i opcija |
| [docs/STUDIO.md](docs/STUDIO.md) | preglednički uređivač |
| [docs/RIGGING_GUIDE.md](docs/RIGGING_GUIDE.md) | izrada opreme (riga) |
| [docs/ANIMATION_GUIDE.md](docs/ANIMATION_GUIDE.md) | animiranje, isječci, fizika, zvuk |
| [docs/PROJECT_FORMAT.md](docs/PROJECT_FORMAT.md) | JSON format projekta |
| [docs/EXPORT_FORMATS.md](docs/EXPORT_FORMATS.md) | što svaki format nosi, a što odbacuje |
| [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) | dizajn i moduli |
| [docs/GLOSSARY.md](docs/GLOSSARY.md) | pojmovi |
| [docs/FAQ.md](docs/FAQ.md) | česta pitanja |
| [docs/API.md](docs/API.md) | Rust fasada 1.4 |
| [docs/C_ABI.md](docs/C_ABI.md) | C sučelje |
| [docs/WASM.md](docs/WASM.md) | WebAssembly (gradi se u CI-ju, pokretan samo u headless Chromiumu) |
| [docs/CI.md](docs/CI.md) | animacijski CI |
| [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md) | gradnja, testiranje, konvencije, izdanje |
| [docs/SECURITY.md](docs/SECURITY.md) | model prijetnji i očvršćivanje |
| [CODE_SIGNING_POLICY.md](CODE_SIGNING_POLICY.md) · [PRIVACY.md](PRIVACY.md) · [docs/UNINSTALL.md](docs/UNINSTALL.md) | pravilnik o potpisivanju koda, privatnost, deinstalacija |
| [docs/LIMITATIONS.md](docs/LIMITATIONS.md) | poznata ograničenja |
| [docs/PATENT_NOTES.md](docs/PATENT_NOTES.md), [docs/THIRD_PARTY.md](docs/THIRD_PARTY.md), [docs/THIRD_PARTY_NOTICES.md](docs/THIRD_PARTY_NOTICES.md) | patenti, licencije ovisnosti |
| [CHANGELOG.md](CHANGELOG.md), [ROADMAP.md](ROADMAP.md), [FEATURES.md](FEATURES.md) | povijest, plan i detaljan status, matrica značajki |
| [CLEANROOM.md](CLEANROOM.md), [LICENSING.md](LICENSING.md), [TRADEMARK.md](TRADEMARK.md), [CONTRIBUTING.md](CONTRIBUTING.md) | podrijetlo, licencije, pravilnik o nazivu, pravila doprinosa |

## Sažetak licencija

* **MPL-2.0** za biblioteke `osatura-core`, `osatura-capi`, `osatura-wasm`, `osatura-gpu` i za `scripts/`: možete ih povezati u vlastiti program, otvoren ili zatvoren; izmjene tih datoteka moraju se objaviti pod MPL-om.
* **AGPL-3.0-or-later** za `osatura-cli` (naredbeni redak i studio) i `osatura-gui` (prozor oko njega). Ako ga izmijenite i omogućite drugima interakciju s njim putem mreže, odjeljak 13 od vas traži da im ponudite svoj izvorni kod: `osatura studio --source-url URL` objavljuje gdje se nalazi; `/source` i `osatura --version` nose ponudu.
* **CC-BY-4.0** za dokumentaciju i sintetičke resurse (uključujući sintetički model detektora lica).
* **Vaši projekti i renderi ostaju vaši.**
* Naziv i logotip nisu obuhvaćeni ovim licencijama ([TRADEMARK.md](TRADEMARK.md)). Status patenata nije procijenjen ([docs/PATENT_NOTES.md](docs/PATENT_NOTES.md)). Komercijalna ili dvostruka licencija za doprinesen kod nije moguća bez ugovora o licenciji suradnika, a takav ne postoji.
* Paketi trećih strana: 363 u popisu od 24. 10. 2026. (sve platforme i ciljevi zajedno, što uključuje pakete samo za Windows / macOS / Linux iz prozorske aplikacije; pojedina binarna datoteka sadrži podskup), svi permisivni osim šest paketa sa slabim copyleftom MPL-2.0: `smartstring` iza neobvezne značajke `scripting` i pet (`cssparser`, `cssparser-macros`, `dtoa-short`, `selectors`, `option-ext`) koje može povući samo prozorska aplikacija `osatura-gui` ([docs/THIRD_PARTY.md](docs/THIRD_PARTY.md)). ffmpeg nikad nije priložen.

Vidi [COPYRIGHT](COPYRIGHT), [LICENSES/](LICENSES/) i [LICENSING.md](LICENSING.md). Ništa od ovoga nije pravni savjet; pregled odvjetnika još je neobavljen.

## Doprinos

Doprinosi su dobrodošli pod licencijom dijela koji mijenjaju. Pročitajte [CONTRIBUTING.md](CONTRIBUTING.md) (svaki commit treba redak `Signed-off-by`, DCO 1.1), [CLEANROOM.md](CLEANROOM.md) (implementirajte samo iz javnih izvora; ne kopirajte iz vlasničkog ili nekompatibilno licenciranog koda) i [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md) (konvencije, kontrolni popis za novi modul, testovi). Dobri prvi doprinosi: ispravak iz [docs/LIMITATIONS.md](docs/LIMITATIONS.md), stvarno izvođenje kontrolnog popisa za WebAssembly, test izvršnih datoteka za Windows / macOS na pravoj radnoj površini, mjerenje na pravom GPU-u.

Sigurnosni problemi: ne otvarajte javni issue; slijedite [docs/SECURITY.md](docs/SECURITY.md) odjeljak 10.

## Podrška

OSATURA razvija Alexandru-Ionuț Chiuță (Alexio). Ako vam je korisna, možete podržati rad:

* Buy Me a Coffee: <https://buymeacoffee.com/echo.of.the.strings>
* Patreon: <https://patreon.com/c/alexio_tf>

Kontakt održavatelja (ispisuje ga i `osatura --version`): alexio@trom.tf.

## Zahvale

* Autorima javnih radova i udžbenika koje algoritmi slijede, imenovanima po modulu u [CLEANROOM.md](CLEANROOM.md) (Bézierova i spline matematika, inverzna kinematika, linearni skinning mješavinom, koordinate srednje vrijednosti, prilagodba krivulja i drugo).
* Otvorenim specifikacijama koje OSATURA čita i piše: SVG, OpenRaster, OCA, Lottie/dotLottie, glTF, APNG, WebM, OpenEXR, BVH, PNG, GIF.
* Rust paketima na kojima se temelji, navedenima s licencijama u [docs/THIRD_PARTY.md](docs/THIRD_PARTY.md), osobito `tiny-skia`, `serde`, `png`, `zip`, `rhai` i `wgpu`.
* Svima koji podržavaju projekt putem gornjih poveznica.
