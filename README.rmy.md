<!-- SPDX-License-Identifier: CC-BY-4.0 -->
<!-- Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio) -->
# OSATURA

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · **Romani čhib** · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

**Languages:** [English](https://github.com/chiuta/osatura/blob/main/README.md) · [Română](https://github.com/chiuta/osatura/blob/main/README.ro.md) · [Français](https://github.com/chiuta/osatura/blob/main/README.fr.md) · [Italiano](https://github.com/chiuta/osatura/blob/main/README.it.md) · [Español](https://github.com/chiuta/osatura/blob/main/README.es.md) · [Português](https://github.com/chiuta/osatura/blob/main/README.pt.md) · [Deutsch](https://github.com/chiuta/osatura/blob/main/README.de.md) · [Magyar](https://github.com/chiuta/osatura/blob/main/README.hu.md)

**Jek motoro anglo Rust vash o 2D vectorno rigging thaj animacia: kokala, IK, skinning, deformatora, jek runtime vash mashinurja kaj sikavena o stadiji, jek kutija e instrumentongi andar i rig e komandenqiri, jek studio ando browseri thaj biblioteki so šaj te ankeres ando aver programi, sa ando jek buti-than.**

![Jek karakteri katar o kotor, le šeresa, kanesa, kozhnicasa, truposa, vastenca le angushtenca, punrenca thaj pashtrenca, so phirel pe than pe jek phuv so phirel angla leste; o čačuno rezultati e `osatura export` pe demo-projekti so si ando programi](docs/img/walk.gif)

*So kerel: o manush so phirel, kerdo ando programi, eksportimo e `osatura demo-person` thaj `osatura export` (sa o projekti si jek JSON file). Probisar les ande dui minuturja: [docs/GETTING_STARTED.md](docs/GETTING_STARTED.md).*

**[Politika vash o semnari e kodosko](CODE_SIGNING_POLICY.md)** · [Privatnost](PRIVACY.md) · [Download](#download)

## Rezumat thaj filozofia

OSATURA mukhel tut te kereš jek karakteri vaj jek scena katar vectorna formi thaj fotografiji, te del les kokala thaj ogranichenja, te animiriš les e klučenca, klipurjenca thaj fizikasa, thaj te anes les avri sar GIF, video, Lottie, glTF, jek player HTML so si pes-pesko vaj jek interaktivno runtime. Si kerdo katar cikne, determinističke kotora: o isto projekti thaj o ista semence den o isto pikselja, sakova instrumenti genel thaj ramol jek dokumentimo JSON projekti, thaj sakova komanda kerel buti andar o terminali, vaj animacia šaj te ovel ramdi sar skripta, dikhli, pe diferencia sikavdi thaj probisardi sar o kodo.

Principurja so kerena o projekti:

* **Nezavisno implementacia.** Ramdi katar publikone specifikacie, lila thaj matematika katar o školakre lila. O listi e funkcienqiri e konkurentongiri sas dikhle numa vash o *obim*; khanči trito kodo na sas kopirimo, thaj o projekti na genel thaj na ramol khanči proprietarno format. Naj strikto clean-room proceso (dikh [CLEANROOM.md](CLEANROOM.md), le disclosure e researchoski), thaj naj ligime, našle vaj kompatibilno e Moho vaj kavai aver komercialno produkti. O kodo sas but ramdo e jek AI modelesa.
* **Čačuno status.** Sakova funkcia si zhutardi sa e leske so *na* kerel ([docs/LIMITATIONS.md](docs/LIMITATIONS.md), [ROADMAP.md](ROADMAP.md) sekcia 9).
* **Siguro sar standardo.** Chi panika pe ulaz, kontrola vash o ikalde valori, ogranichenja e resursenqe, atomično ramosarde, o drumurja e resursenqe si ogranićime ando phandlo e projektosko ([docs/SECURITY.md](docs/SECURITY.md)).
* **Pervo phende formati.** OpenRaster, OCA, SVG, Lottie, glTF, APNG, WebM, EXR; chi proprietarna file-formati, sar planirimo.
* **Cikno numaro dependencienqo** e politikasa vash e licenci so kontroliril la o testurja thaj `cargo deny`.

## Status

*Nav: o projekti zhanglo ARMATURA dži ko 24 okt. 2026 thaj sas pherdo nav OSATURA palal jek rodipe e marki. ([docs/LIMITATIONS.md](docs/LIMITATIONS.md) L-78). O repozitori thaj i adresa e sajtosqi si pherde nav ake (e purane linkurja ko repozitori bichalen aver).*

> **Alfa. O ultimo publikimo pre-release: `v0.1.0-alpha.5`.** O ikalde fajlurja vash Windows x86-64, macOS arm64 thaj Linux x86-64 thaj o WebAssembly modulo si kerde katar GitHub Actions thaj si phandle pe jek *draft* pre-release ko <https://github.com/chiuta/osatura/releases> (o draft dikhel numa o patrono dži ka publikuil les e vastesa). Sa o crates si ake pe verzia `0.1.0`; "v0.5 / v0.6 / v0.7" si *nivelurja e funkcienqe* ando istoria, na numerurja e release-onqe ([CHANGELOG.md](CHANGELOG.md)).
>
> | Verifikimo | Na verifikimo |
> |---|---|
> | **Lokalno (Linux x86-64, 24 okt. 2026):** 1343 testurja e `cargo test --workspace --exclude osatura-gpu --exclude osatura-gui` thaj 19 doc-testurja luzharde (o GPU crate mangel jek adapteri, thaj o crate e fereshtako jek desktop; angleder o numaro e GPU crate-esa sas 1368). **Pe GitHub Actions (24 okt. 2026, toolchain 1.97.0):** o set e testurjengo thaj `clippy -D warnings` luzharen pe Linux, macOS (arm64) thaj Windows; `cargo deny` thaj `reuse lint` luzharen; o WebAssembly modulo kerdol pe `wasm32-unknown-unknown`, thaj o test e wrapper-esko luzharel pe o čačuno modulo tala Node 20; o release binarja luzharen jek smoke test (`--version`, `demo`, `check`, `render`) thaj `osatura-studio --selftest` chalol pe Windows thaj macOS. Panč smoke testurja e studioske ando headless Chromium luzharen lokalno (CI na chalavel len); o CLI, o Rust facade thaj o C ABI (te tala ASan/UBSan) sas chalade e primerenca andar i dokumentacia | **Khonik manush na hasnisardas o ikalde fajlurja pe čačuno Windows vaj macOS desktop**: o Windows double-click launcheri thaj o `osatura-studio` window app (WebView2 / WKWebView) sas numa kompilime thaj self-testime ando CI; o binarja **na si semnime e kodosa** (SmartScreen "Unknown publisher", macOS Gatekeeper); o Linux binari sas kerdo numa pe jek Ubuntu runner; **o WebAssembly modulo sas chalado numa ando headless Chromium** (Firefox thaj Safari na sas probisarde; dži ko 73 ms vash jek frame 640x480 bi GPU); o studio khonik manush na hasnisardas les ando čačuno buti, nashti ando browseri avereso sar Chromium; khonikor na sas hasnisardo čačuno GPU (numa softverno adapteri), webcam, fotografia vaj motion-capture file; chi audit e siguranciake, chi kontrola katar advokato, chi rodipe e patentenqo |
>
> Genel [docs/LIMITATIONS.md](docs/LIMITATIONS.md) (78 numerime ogranićenja e gravitatiasa thaj e workaround-esa) angla te pheres pe khanči.

## Živo demo thaj primerurja e animaciakere

* **Živo demo (ando browseri, hostimo): planirimo.** Adaleske na si hostimo demo thaj na si web-adresa te sikaves. Dži atunči šaj te probiriš o studio lokalno (`osatura studio demo.json --port 8080`, dikh o Lačho start) vaj, kana ka ovel release, e arhiva `osatura-web.tar.gz`; i demo-pagina e WebAssembly-esi sas ake dži akana ladini numa ando headless Chromium bi o fajli `.wasm` ([docs/WASM.md](docs/WASM.md)), te na rodes jek verifikimo renderiribe ando browseri.
* **Primerurja e animaciakere so si ando adava repozitori** (dikhle ando lil e fajlurjengo, na renderime nevo ando adava review):
  * [`docs/img/walk.gif`](docs/img/walk.gif): o manush so phirel, kerdo ando programi, čačuno rezultati e `osatura export` (i fotografia ando šero e adale pagina); [`docs/img/walk-cycle.png`](docs/img/walk-cycle.png): o isto ciklusi sar jek list.
  * [`docs/examples/pip.svg`](docs/examples/pip.svg) thaj [`docs/examples/pip-rig.rhai`](docs/examples/pip-rig.rhai): jek crtežo thaj o skripta so del leske rig thaj jek phirdo ciklusi, hasnime kotor-pe-kotor ando [docs/TUTORIAL_SVG.md](docs/TUTORIAL_SVG.md) (rezultati: [`docs/img/tutorial-svg-walk.png`](docs/img/tutorial-svg-walk.png)).
  * `osatura demo` (rig demo, 48 frame-urja) thaj `osatura demo-fx` (tečno, booleana, thavdi) kerenas projekt-fajlurja so šaj te renderiš thaj te eksportiriš korkoro.
  * Aver animime primerurja: ake na si ande (planirimo).

## Zrelost: katar te začines

OSATURA si les but buteder funkcie sar so šaj te verifikuil jek manush. Adava tabela sikavel kaj o autori čhivel o zor pervo. **Si jek nameren, na jek garancia vash o kvaliteti: khonik animatori avereso sar o autori na hasnisardas khanči katar adava ake** ([docs/LIMITATIONS.md](docs/LIMITATIONS.md)).

| Nivelo | So | So značil |
|---|---|---|
| Jekhipe | Formati e projektosko, kokala, IK, skinning, klučurja thaj easing, renderiribe, eksporti ando GIF, PNG, SVG, Lottie thaj HTML, i komandno rig `osatura`, o bazi e studioski | Pervo thardo, e buteder testurjenca, začin katar akaja (o [sikavipe](docs/TUTORIAL_SVG.md)) |
| Zhutardo | Deformatora, fizika, mashinurja so sikavena o stadiji, import andar SVG thaj OpenRaster, i biblioteka C, o WebAssembly modulo | Kerel buti ando testurja; nesave jakha pe leste |
| Eksperimentalno | Mocap retargeting, lip-sync thaj lava, rodipe e muj, živo ulaz, kolaboracia, kontrola e verziaqiri, eksporti e ciljo-veličinasa, nivelo e detaljosko, GPU renderiribe | Rodes te aves e shorđe thaj e paruvimata; ma kere pe leste ake |

## Download

E gata arhive, kana o patrono ka publikuil o draft release, si pe [Releases pagina](https://github.com/chiuta/osatura/releases) e projektoski. **[Politika vash o semnari e kodosko](CODE_SIGNING_POLICY.md)** · [Privatnost](PRIVACY.md) (o programa chi bichalen khanči pe mreža te na mangesa tu) · [Uninstall](docs/UNINSTALL.md) · [Verifikisar jek download](docs/VERIFY_DOWNLOADS.md)

| Arhiva | So si ande |
|---|---|
| `osatura-windows-x86_64.zip` | `osatura.exe` (komandno rig + studio server), `osatura-studio.exe` (window app), C biblioteka thaj header, licence, notice-urja e trite |
| `osatura-macos-arm64.tar.gz` | `osatura`, `osatura-studio` (numa Apple-silicon), C biblioteka thaj header, licence, notice-urja |
| `osatura-linux-x86_64.tar.gz` | `osatura`, C biblioteka thaj header, licence, notice-urja (bi window app: hasnisar `osatura studio` thaj jek browseri); mangel glibc 2.35+ (Ubuntu 22.04+, Debian 12+, Fedora 36+) |
| `osatura-linux-x86_64-musl.tar.gz` | statično `osatura` (musl libc, na mangel sistemski biblioteki) vash e phurane distribucie sar RHEL/Rocky/Alma 8 thaj 9, Debian 10 thaj 11, Ubuntu 20.04; bi C biblioteka; dži ko 5-50 % po-spori sar o glibc build. **Na si ando alpha.4**: ačhel le agjutne release-esa |
| `osatura-web.tar.gz` | `osatura_wasm.wasm`, `osatura.js`, demo `index.html` (chalade numa ando headless Chromium, dikh [docs/WASM.md](docs/WASM.md)) |
| `SHA256SUMS.txt` | kontrolisar sakova download pe leste |
| `*.sigstore.json` | Sigstore semnari e sakova fajlosko ([docs/VERIFY_DOWNLOADS.md](docs/VERIFY_DOWNLOADS.md)) |

* **Windows:** dukh dujvar pe `osatura.exe` te keres `Documents\OSATURA\first-rig.json` (o demo e manušeske so phirel: šero e kanesa, vasta e angushtenca, punrja e punrengere angushtenca) thaj te putres o studio ando browseri, vaj dukh dujvar pe `osatura-studio.exe` vash jek aver prozori. Duj programa na si ake semnime Authenticode ([Politika vash o semnari e kodosko](CODE_SIGNING_POLICY.md)): ando SmartScreen alosar *More info* pala adava *Run anyway*. Khanči na instalirinel pes: te hudares o OSATURA, mekh o phandlo thaj o fajlurja katar [docs/UNINSTALL.md](docs/UNINSTALL.md). Dikh [docs/GETTING_STARTED.md](docs/GETTING_STARTED.md).
* **macOS:** aprobisar o programa ando *System Settings > Privacy & Security* o pervo drom.
* **Source:** sakova arhiva phenel o commit katar kaj si kerdi; o kotora AGPL si dine e source-ostar offer (`osatura --version`, `/source`).

## Funkcie pe zona

Detaljurja thaj čače opcie: [docs/CLI_REFERENCE.md](docs/CLI_REFERENCE.md); so si ciknes vaj naj: [docs/LIMITATIONS.md](docs/LIMITATIONS.md).

* **Model e crtimaski.** Vectorna drumurja, pherimata, strokes (dashes, variabilno pharipe), linearna thaj radialna gradienti, maski, blend modurja, efekti pe sakova sloj (blur, sinka, tint, fill), fotografie sloji e mesh warp-esa, tečna metaballs, polygon booleana, determinističke thavdi, multiplan kamera e garade shotenca, dubina e žutosko.
* **Rigging.** Kokala e forward kinematics; duj-kokaleski, mekhli, stretch thaj FABRIK IK; limiti, ogranichenja, springs; skinning e instrumentenca vash o phare; lattice, spine, morph, wobble thaj cage deformatora; mesh tracing katar alfa; warp pivots thaj glue; drivers (slajderi, joysticks, view swap); skin sets; auto-rig katar o nava e slojengo; eye clipping; layout kontejnera thaj scroll zone.
* **Animacia.** Klučurja e Bézier/step/spring/bounce easing, ekspresii thaj vodime kanali, switch sloji, takes thaj jek slojime stack e klipurjengo, loop thaj in-place konverzia, foot lock, magnets, phirdo pe drumi, idle thaj overlap generatora, fizika e chainengi/balengi/pandzhaki, lip-sync katar zvuko vaj transkripto, mutasi e šerosqi so džanel e lava, BVH retargeting, živo ulaz (MIDI, mišo, gamepad, webcam landmarks so den tu), audio trake e trimosa, fade thaj mix.
* **Runtime.** Mashinurja so sikavena o stadiji e 1-D blend trees, data binding, scroll fizika, nivelo e detaljosko e granica e greshako, Rhai skripting sandbox, jek agent (MCP) server upral patch operacie.
* **Ikalde.** SVG, PNG, PNG sekvence thaj sprite sheets, GIF, APNG, MP4/WebM (prekal ffmpeg), player HTML so si pes-pesko, Lottie thaj dotLottie, glTF 2.0 binary, OpenEXR/16-bit PNG, OCA; eksporti e ciljo-veličinasa (`export-fit`). Import: SVG, OpenRaster, Lottie, BVH, PNG/GIF/APNG sekvence.
* **Instrumenti vash o kvaliteti.** `check`, `lint`, semantično `diff`, pose fuzzing e heat maps, animacia CI e perceptivno diff thaj golden frame-urja ([docs/CI.md](docs/CI.md)), kontrola e verziaqiri e semantično spajimasa (`vcs`), kontrole vash o siguranca pe blicnimata thaj o mišaripe.
* **Studio.** Browser editori so del les o CLI: gizmos pe canvas, timeline, dope sheet thaj graf-editori, overlays, paleta e komandenqi thaj shortcuts, undo/redo, korkoro-vaxti but-chalimaske editiribe e opcionalno tokenesa thaj jek garado žurnali ([docs/STUDIO.md](docs/STUDIO.md)).
* **Biblioteki.** Stabilno Rust facade ([docs/API.md](docs/API.md)), C ABI ([docs/C_ABI.md](docs/C_ABI.md)), WebAssembly modulo thaj JavaScript wrapper (kerdo thaj testimo tala Node ando CI, chalado numa ando headless Chromium; [docs/WASM.md](docs/WASM.md)), opcionalno wgpu renderer.

## Lačho start

Mangipe: jek neva stabilno Rust toolchain (vaj jek gata arhiva katar o kotor [Download](#download): na kher o rig `cargo build` thaj hasnisar o `osatura` so si kholdo). `ffmpeg` si mangdo numa vash o eksporti MP4/WebM thaj vash audio mp3/ogg; chi si ande ande. Sakova komanda tala si chalado vash adava README (debug build, Linux). O release builds (`cargo build --release`) si but po-zurale vash renderiribe thaj hasnisarde sar o isto e `target/release`.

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

`voice.wav` si sakova mono vaj stereo WAV fajli so den tu. O studio šunel numa pe `127.0.0.1` thaj na lel mangipe vash aver nava e hostoske; te kerdes les maškar aver, genel pervo [docs/SECURITY.md](docs/SECURITY.md).

Hasnisar e biblioteki:

```sh
cargo build -p osatura-capi                      # target/debug/libosatura_capi.so and .a
gcc -std=c99 -o smoke osatura-capi/tests/smoke.c -Ltarget/debug -losatura_capi
LD_LIBRARY_PATH=target/debug ./smoke demo.json    # abi 1, 48 frames, 320x240, rc=0, checksum=...
```

O Rust facade si `osatura_core::prelude` ([docs/API.md](docs/API.md)); buteder C thaj Python primerurja si ando [docs/C_ABI.md](docs/C_ABI.md).

Testurja (dži ko 14 minuturja ando debug build pe jek maškarutni mašina; dikh [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md)):

```sh
cargo test --workspace
cargo test --doc -p osatura-core
cargo test -p osatura-cli --test spdx_audit
```

## Struktura e repozitorioski

| Drom | So si ande | Licenca |
|---|---|---|
| `osatura-core/` | motoro, formati, instrumenti, stabilno facade `api` | MPL-2.0 |
| `osatura-cli/` | o binari `osatura`, studio thaj kolaboracia server, end-to-end thaj smoke testurja | AGPL-3.0-or-later |
| `osatura-gui/` | `osatura-studio`, o studio ando jek korkoro prozori (Windows thaj macOS; stub pe Linux) | AGPL-3.0-or-later |
| `osatura-capi/` | C ABI (`osatura.h`, shared thaj static biblioteka) | MPL-2.0 |
| `osatura-wasm/` | WebAssembly ABI, JavaScript wrapper, demo pagina (kerdi ando CI) | MPL-2.0 |
| `osatura-gpu/` | opcionalno wgpu renderer (na si default member) | MPL-2.0 |
| `docs/` | dokumentacia (CC-BY-4.0) thaj generirime fajlurja e tritenqe | CC-BY-4.0 |
| `.github/workflows/` | CI (`ci.yml`) thaj release builds (`release.yml`) | MPL-2.0 |
| `scripts/` | `e2e.sh`, `licence-audit.sh` | MPL-2.0 |
| `LICENSES/`, `REUSE.toml`, `deny.toml` | teksti e licencengo, metadata e licencengi, politika vash e dependencie | - |
| `ROADMAP.md`, `FEATURES.md`, `CLEANROOM.md`, `LICENSING.md`, `TRADEMARK.md`, `CONTRIBUTING.md`, `CHANGELOG.md` | dokumenturja e projektoske | CC-BY-4.0 |

## Mapa e dokumentaciaki

Začin katar [docs/INDEX.md](docs/INDEX.md) (sa o dokumenturja, o genarde, o drumurja e genimaske).

| Pagina | Vash kaske |
|---|---|
| [docs/GETTING_STARTED.md](docs/GETTING_STARTED.md) | o pervo projekti, renderiribe, eksporti |
| [docs/CLI_REFERENCE.md](docs/CLI_REFERENCE.md) | sakova komanda thaj opcia |
| [docs/STUDIO.md](docs/STUDIO.md) | o browser editori |
| [docs/RIGGING_GUIDE.md](docs/RIGGING_GUIDE.md) | kerdipe e rigengo |
| [docs/ANIMATION_GUIDE.md](docs/ANIMATION_GUIDE.md) | animiribe, klipurja, fizika, audio |
| [docs/PROJECT_FORMAT.md](docs/PROJECT_FORMAT.md) | o JSON formati e projektosko |
| [docs/EXPORT_FORMATS.md](docs/EXPORT_FORMATS.md) | so lel thaj so mekhel sakova formati |
| [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) | dizajni thaj moduli |
| [docs/GLOSSARY.md](docs/GLOSSARY.md) | termini |
| [docs/FAQ.md](docs/FAQ.md) | phuchimata so si but |
| [docs/API.md](docs/API.md) | Rust facade 1.4 |
| [docs/C_ABI.md](docs/C_ABI.md) | C interface |
| [docs/WASM.md](docs/WASM.md) | WebAssembly (kerdo ando CI, chalado numa ando headless Chromium) |
| [docs/CI.md](docs/CI.md) | animacia CI |
| [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md) | build, test, konvencie, release |
| [docs/SECURITY.md](docs/SECURITY.md) | threat model thaj hardening |
| [CODE_SIGNING_POLICY.md](CODE_SIGNING_POLICY.md) · [PRIVACY.md](PRIVACY.md) · [docs/UNINSTALL.md](docs/UNINSTALL.md) | politika vash o semnari e kodosko, privatnost, uninstall |
| [docs/LIMITATIONS.md](docs/LIMITATIONS.md) | džanle ogranićenja |
| [docs/PATENT_NOTES.md](docs/PATENT_NOTES.md), [docs/THIRD_PARTY.md](docs/THIRD_PARTY.md), [docs/THIRD_PARTY_NOTICES.md](docs/THIRD_PARTY_NOTICES.md) | patentura, licence e dependencienqe |
| [CHANGELOG.md](CHANGELOG.md), [ROADMAP.md](ROADMAP.md), [FEATURES.md](FEATURES.md) | istoria, plani thaj detaljno status, matrica e funkcienqiri |
| [CLEANROOM.md](CLEANROOM.md), [LICENSING.md](LICENSING.md), [TRADEMARK.md](TRADEMARK.md), [CONTRIBUTING.md](CONTRIBUTING.md) | proveniencia, licence, politika e nava, regule vash e kontribucie |

## Rezumat e licencengo

* **MPL-2.0** vash e biblioteki `osatura-core`, `osatura-capi`, `osatura-wasm`, `osatura-gpu` thaj vash `scripts/`: šaj te phandes len ande tiro korkoro programa, putardo vaj phandlo; e paruvimata ande adala fajlurja si te ovel publikime tala MPL.
* **AGPL-3.0-or-later** vash `osatura-cli` (i komandno rig thaj o studio) thaj `osatura-gui` (o prozori pal leste). Te paruves les thaj mukhes averen te hasnisaren les prekal i mreža, i sekcia 13 mangel te das lenge tiro source: `osatura studio --source-url URL` publikuil kaj si; `/source` thaj `osatura --version` len o offer.
* **CC-BY-4.0** vash dokumentacia thaj sintetična resursi (kuo sintetično model e rodipe e mujengo ande).
* **Tire projektja thaj renderi ačhen tire.**
* O nav thaj o logo na si ande adala licence ([TRADEMARK.md](TRADEMARK.md)). O patent status na si dikhlo ([docs/PATENT_NOTES.md](docs/PATENT_NOTES.md)). Jek komercialno vaj duplo licenca vash o kodo so ankerde averen naj šajipe bi jek contributor licence agreement, thaj naj nijek.
* Crates e tritenqe: 363 ando inventari katar 24 okt. 2026 (sa e platforme thaj ciljurja jekhetane, so lel ande e crates e window app-eske numa vash Windows / macOS / Linux; jek binari lel jek kotor); sa si permisivna licenca ke shov slabo-copyleft MPL-2.0 crates: `smartstring` pala o opcionalno `scripting` feature, thaj panč (`cssparser`, `cssparser-macros`, `dtoa-short`, `selectors`, `option-ext`) so šaj te ande numa o window app `osatura-gui` ([docs/THIRD_PARTY.md](docs/THIRD_PARTY.md)). ffmpeg chi si ande ande.

Dikh [COPYRIGHT](COPYRIGHT), [LICENSES/](LICENSES/) thaj [LICENSING.md](LICENSING.md). Khanči katar adava naj legalno zhutipe; i kontrola katar advokato si ake te ovel kerdi.

## Kontribucie

Kontribucie si lačhe tala i licenca e kotoreski so paruvel la. Genel [CONTRIBUTING.md](CONTRIBUTING.md) (sakova commit mangel jek rig `Signed-off-by`, DCO 1.1), [CLEANROOM.md](CLEANROOM.md) (kher numa katar publikone izvora; ma kopiri katar proprietarno vaj nekompatibilno licencirimo kodo) thaj [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md) (konvencie, kontrolno list vash jek neva modulo, testurja). Lačhe pervo kontribucie: jek paruvipe katar [docs/LIMITATIONS.md](docs/LIMITATIONS.md), jek čačuno chalaripe e WebAssembly kontrolno listosko, jek test pe čačuno desktop e Windows / macOS ikaldengo, jek benchmark pe čačuno GPU.

Siguranca problemi: ma putar jek publikono issue; kher sar si ando [docs/SECURITY.md](docs/SECURITY.md) sekcia 10.

## Zhutipe

OSATURA si kerdo katar Alexandru-Ionuț Chiuță (Alexio). Te si les tuke pachi, šaj te zhutis e buti:

* Buy Me a Coffee: <https://buymeacoffee.com/echo.of.the.strings>
* Patreon: <https://patreon.com/c/alexio_tf>

Kontakti e maintainereski (te ikalel les te `osatura --version`): alexio@trom.tf.

## Mishto vash e zhutinde

* E autorenqe e publikone lilengre thaj e školakre lilengre pale save džan o algoritmi, anavime pe modulo ando [CLEANROOM.md](CLEANROOM.md) (matematika e Bézier thaj spline, inverzno kinematika, linear-blend skinning, mean-value koordinati, fitting e kurbengo thaj aver).
* E putarde specifikacie so genel thaj ramol o OSATURA: SVG, OpenRaster, OCA, Lottie/dotLottie, glTF, APNG, WebM, OpenEXR, BVH, PNG, GIF.
* E Rust crates pe save si ramdo, anavime e licencenca ando [docs/THIRD_PARTY.md](docs/THIRD_PARTY.md), pervo `tiny-skia`, `serde`, `png`, `zip`, `rhai` thaj `wgpu`.
* Sakones so zhutil o projekti prekal e linkurja upral.
