<!-- SPDX-License-Identifier: CC-BY-4.0 -->
<!-- Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio) -->
# OSATURA

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · **Qırımtatarca** · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

**Languages:** [English](https://github.com/chiuta/osatura/blob/main/README.md) · [Română](https://github.com/chiuta/osatura/blob/main/README.ro.md) · [Français](https://github.com/chiuta/osatura/blob/main/README.fr.md) · [Italiano](https://github.com/chiuta/osatura/blob/main/README.it.md) · [Español](https://github.com/chiuta/osatura/blob/main/README.es.md) · [Português](https://github.com/chiuta/osatura/blob/main/README.pt.md) · [Deutsch](https://github.com/chiuta/osatura/blob/main/README.de.md) · [Magyar](https://github.com/chiuta/osatura/blob/main/README.hu.md)

**Rust tilinde yazılğan 2B vektor iskelet (rigging) ve animatsiya motoru: sümükler, IK, qaplama (skinning), deformatorlar, bir vaziyet makinesi çalışma zamanı, bir komanda satırı aletler toplamı, bir brauzer stüdiyası ve içine qoyulıp olğan kütüphaneler; hepsi bir çalışma sahasında.**

![Başı, qulağı, at quyruğı, gövdesi, barmaqlı qolları, ayaqları ve tabanları olğan, yanından baqılğan bir qarakter; yanından aqıp keçken zeminde yerinde yürüy; ierleşik demo proyektinde osatura export komandasınıñ aqiqiy çıqtısı](docs/img/walk.gif)

*Ne yapa: ierleşik yürigen adam, `osatura demo-person` ve `osatura export` ile çıqarılğan (proyektniñ ekseri bir JSON dosyasıdır). Eki daqiqada sınap baqıñız: [docs/GETTING_STARTED.md](docs/GETTING_STARTED.md).*

**[Kod imzalav siyaseti](CODE_SIGNING_POLICY.md)** · [Mahremiyet](PRIVACY.md) · [Ndir](#download)

## Hulâsa ve felsefe

OSATURA vektor şekillerden ve resimlerden bir qarakter yaki saane qurmağa, onı sümükler ve çekleyiciler ile iskeletlemege, açar kadrlar, kliplar ve fizika ile canlandırmağa ve GIF, video, Lottie, glTF, öz içinde tam bir HTML oynatıcı yaki etkileşimli bir çalışma zamanı olaraq çıqarmağa imkân bere. O kiçik, deterministik parçalardan ibarettir: aynı proyekt ve aynı tohum (seed) aynı piksellerni bere, er bir alet belgelenğen bir JSON proyektini oqup yaza, er bir komanda terminaldan çalışa; bu sebepten animatsiya kaynaq kod kibi betiklenip, közden keçirilip, deñiştirilip (diff) ve sınalıp ola.

Proyektke şekil bergen prensipler:

* **Serbest tatbiq.** Açıq şartnamelerden, makalelerden ve derslik matematikasından yazılğan. Rakiplerniñ hususiyet cedvelleri yalıñız *kapsam* içün közden keçirildi; üçünci taraf kaynaq kodu köçürilmedi ve proyekt hiç bir mülkiyetli formatnı ne oquy, ne de yaza. Bu qatı temiz oda (clean-room) cereyanı degil ([CLEANROOM.md](CLEANROOM.md), tedqiqat beyanı ile birlikte) ve Moho yaki başqa bir ticaret mahsulı ile bağlı, ondan çıqqan yaki onunla uyumlı degil. Kodnıñ büyük kısmı bir yapay añlayış modeli ile yazıldı.
* **Doğru vaziyet.** Er bir hususiyet, *yapmağan* şeyleri ile birlikte tasvirlengen ([docs/LIMITATIONS.md](docs/LIMITATIONS.md), [ROADMAP.md](ROADMAP.md) 9-nçı bölük).
* **Kendiliginden emin.** Kirişte panika yoq, soñlu qıymet teşkerüvleri, resurs hadleri, atomik yazuvlar, mal yollarınıñ proyekt papkasına bağlı olması ([docs/SECURITY.md](docs/SECURITY.md)).
* **Evvelâ açıq formatlar.** OpenRaster, OCA, SVG, Lottie, glTF, APNG, WebM, EXR; qasıtlı olaraq mülkiyetli dosya formatı yoq.
* **Kiçik bağlılıq izi**; lisenziya siyaseti testler ve `cargo deny` ile teşkerile.

## Vaziyet

*Ad: proyekt 2026 senesi 24 oktâbrge qadar ARMATURA dep atlana edi ve marka tedqiqatından soñ OSATURA dep yañıdan adlandırıldı ([docs/LIMITATIONS.md](docs/LIMITATIONS.md) L-78). Depo ve sayt adresi de yañıdan adlandırıldı (eski depo bağlantıları yöneltile).*

> **Alfa. Neşir etilgen soñki evvelki sürüm: `v0.1.0-alpha.5`.** Windows x86-64, macOS arm64 ve Linux x86-64 içün çalıştırılabilir dosyalar ve WebAssembly modülü GitHub Actions tarafından yığıla ve <https://github.com/chiuta/osatura/releases> adresindeki bir *taslaq* evvelki sürümge qoşula (taslaq, qol ile neşir etilgenge qadar yalıñız sahibi tarafından körüne). Bütün crate'ler alâ da `0.1.0` sürümindedir; tarihtaki "v0.5 / v0.6 / v0.7" sürüm numaraları degil, *hususiyet derecelerdir* ([CHANGELOG.md](CHANGELOG.md)).
>
> | Teşkerilgen | Teşkerilmegen |
> |---|---|
> | **Mahallî (Linux x86-64, 2026 s. 24 oktâbr):** `cargo test --workspace --exclude osatura-gpu --exclude osatura-gui` komandasınıñ 1343 testi ve 19 doc-test keçe (GPU crate'i bir adapter, pencere crate'i bir masaüstü talap ete; bundan evvel GPU crate'i ile birlikte sayı 1368 edi). **GitHub Actions'ta (2026 s. 24 oktâbr, alet zinciri 1.97.0):** test toplamı ve `clippy -D warnings` Linux, macOS (arm64) ve Windows'ta keçe; `cargo deny` ve `reuse lint` keçe; WebAssembly modülü `wasm32-unknown-unknown` içün yığıla ve sarmalayıcınıñ testi Node 20 astında aqiqiy modülge qarşı keçe; neşir ikili dosyaları bir tütün testinden (`--version`, `demo`, `check`, `render`) keçe ve `osatura-studio --selftest` Windows ve macOS'ta çalışa. Stüdiyanıñ başsız Chromium ile beş tütün testi mahallî keçe (CI olarnı çalıştırmay); CLI, Rust cephesi (facade) ve C ABI (ASan/UBSan astında da) belgelerdeki misaller ile çalıştırıldı | **Çalıştırılabilir dosyalarnı aqiqiy bir Windows yaki macOS masaüstünde hiç kimse qullanmadı**: Windows çift basuv başlatıcısı ve `osatura-studio` pencere ilovesi (WebView2 / WKWebView) CI'da yalıñız yığıldı ve öz-özüne sınaldı; ikili dosyalar **kod imzalı degil** (SmartScreen "Belgisiz neşirci", macOS Gatekeeper); Linux ikilisi yalıñız bir Ubuntu çalıştırıcısında yığıldı; **WebAssembly modülü yalıñız başsız Chromium'da çalıştırıldı** (Firefox ve Safari sınalmadı; GPU olmadan 640x480 kadr başına taxminen 73 ms); stüdiya istisalde hiç bir şahıs tarafından qullanılmadı ve Chromium'dan başqa bir brauzerde de qullanılmadı; aqiqiy bir GPU (yalıñız yazılım adapteri), web kamerası, fotoğraf yaki areket tutuv dosyası hiç qullanılmadı; emniyet teşkerüvi, avukat közden keçirüvi yaki patent aramasız yoq |
>
> Bir şeyge bel bağlamazdan evvel [docs/LIMITATIONS.md](docs/LIMITATIONS.md) dosyasını oquñız (ağırlıq derecesi ve çare ile 78 numaralı had).

## Canlı demo ve animatsiya misalleri

* **Canlı demo (brauzerde, yerleştirilgen): planlana.** Bugün yerleştirilgen bir demo ve işaret etilecek bir web adresi yoq. O vaqıtqa qadar stüdiyanı mahallî sınap baqa bilesiñiz (`osatura studio demo.json --port 8080`, Tez başlav bölügine baqıñız) yaki bir sürüm çıqqanda `osatura-web.tar.gz` arşivi ile sınap baqa bilesiñiz; WebAssembly demo saifesi şimdige qadar yalıñız `.wasm` dosyasız başsız Chromium'da yüklengen ([docs/WASM.md](docs/WASM.md)), bunıñ içün brauzerde teşkerilgen bir kösterim kütmeñiz.
* **Bu depoda bar olğan animatsiya misalleri** (dosya cedvelinde teşkerildi, bu közden keçirüvde yañıdan işlenmedi):
  * [`docs/img/walk.gif`](docs/img/walk.gif): ierleşik yürigen adam, `osatura export` komandasınıñ aqiqiy çıqtısı (bu saifeniñ başındaki resim); [`docs/img/walk-cycle.png`](docs/img/walk-cycle.png): aynı devir bir yaprağı olaraq.
  * [`docs/examples/pip.svg`](docs/examples/pip.svg) ve [`docs/examples/pip-rig.rhai`](docs/examples/pip-rig.rhai): bir resim ve onı iskeletlep yürüv devri bergen betik; [docs/TUTORIAL_SVG.md](docs/TUTORIAL_SVG.md) içinde adım-adım qullanıla (netice: [`docs/img/tutorial-svg-walk.png`](docs/img/tutorial-svg-walk.png)).
  * `osatura demo` (iskelet demosı, 48 kadr) ve `osatura demo-fx` (suvuq, boolean amelleri, zerreçikler) özüñiz işleyip çıqara bilgen proyekt dosyaları peyda ete.
  * Daa fazla animatsiyalı misaller: alâ eklenmedi (planlana).

## Olğunlıq: nereden başlamalı

OSATURA, bir şahıs teşkere bilgenden çoq daa fazla hususiyetke malik. Bu cedvel, müellifniñ çabanı evvelâ nereye berginini ayta. **Bu bir niyettir, kalite kefaleti degil: müellifden başqa hiç bir animator bunlarnıñ hiç birini alâ qullanmadı** ([docs/LIMITATIONS.md](docs/LIMITATIONS.md)).

| Basamaq | Ne | Ne añlata |
|---|---|---|
| Özek | Proyekt formatı, sümükler, IK, qaplama, açarlar ve yumuşatuv (easing), işlev, GIF, PNG, SVG, Lottie ve HTML'ge çıqaruv, `osatura` komanda satırı, stüdiyanıñ esasları | Evvelâ tüzetile, eñ çoq test ile qaplana, bundan başlañız ([oquv qılavuzı](docs/TUTORIAL_SVG.md)) |
| Destekleñen | Deformatorlar, fizika, vaziyet makineleri, SVG ve OpenRaster içeri alıv, C kütüphanesi, WebAssembly modülü | Testlerde çalışa; üstünde daa az köz bar |
| Tecribeli | Mocap yañıdan nişanlav, dudaq eşleştirüv ve laf, yüz tapuv, canlı kiriş, işbirligi, sürüm teşkerüvi, ölçü nişanlı çıqaruv, teferruat derecesi, GPU ile işlev | Pürüzler ve deñişikliklerni kütiñiz; alâ üstüne bir şey qurmañız |

## Ndir

Sahibi taslaq sürümni neşir etkenden soñ, azır arşivler proyektniñ [Sürümler saifesinde](https://github.com/chiuta/osatura/releases) buluna. **[Kod imzalav siyaseti](CODE_SIGNING_POLICY.md)** · [Mahremiyet](PRIVACY.md) (programlar siz istemegence şebekede hiç bir şey yibermeyler) · [Çıqarıv](docs/UNINSTALL.md) · [Bir ndirmeni teşkerüv](docs/VERIFY_DOWNLOADS.md)

| Arşiv | Mündericesi |
|---|---|
| `osatura-windows-x86_64.zip` | `osatura.exe` (komanda satırı + stüdiya serveri), `osatura-studio.exe` (pencere ilovesi), C kütüphanesi ve başlıqı, lisenziyalar, üçünci taraf ihbarları |
| `osatura-macos-arm64.tar.gz` | `osatura`, `osatura-studio` (yalıñız Apple silikon), C kütüphanesi ve başlıqı, lisenziyalar, ihbarlar |
| `osatura-linux-x86_64.tar.gz` | `osatura`, C kütüphanesi ve başlıqı, lisenziyalar, ihbarlar (pencere ilovesi yoq: `osatura studio` ve bir brauzer qullanıñız); glibc 2.35+ kerek (Ubuntu 22.04+, Debian 12+, Fedora 36+) |
| `osatura-linux-x86_64-musl.tar.gz` | RHEL/Rocky/Alma 8 ve 9, Debian 10 ve 11, Ubuntu 20.04 kibi eski dağıtımlar içün statik `osatura` (musl libc, sistema kütüphanesi kerek degil); C kütüphanesi yoq; glibc yığmasından taxminen %5-50 daa yavaş. **alpha.4'te yoq**: soñki sürüm ile başlana |
| `osatura-web.tar.gz` | `osatura_wasm.wasm`, `osatura.js`, demo `index.html` (yalıñız başsız Chromium'da çalıştırıldı, [docs/WASM.md](docs/WASM.md) baqıñız) |
| `SHA256SUMS.txt` | er bir ndirmeni bunıñ ile teşkeriñiz |
| `*.sigstore.json` | Er bir dosyanıñ Sigstore imzası ([docs/VERIFY_DOWNLOADS.md](docs/VERIFY_DOWNLOADS.md)) |

* **Windows:** `Documents\OSATURA\first-rig.json` dosyasını (yürigen adam demosı: qulaqlı baş, barmaqlı qollar, ayaq barmaqlı tabanlar) yaratmaq ve stüdiyanı brauzeriñizde açmaq içün `osatura.exe` üzerine çift basıñız yaki öz penceresi içün `osatura-studio.exe` üzerine çift basıñız. Eki program da alâ Authenticode ile imzalanmadı ([Kod imzalav siyaseti](CODE_SIGNING_POLICY.md)): SmartScreen'de *Daa fazla malümat*, soñra *Yine de çalıştır* tañlañız. Hiç bir şey qurulmay: OSATURA'nı çıqarmaq içün papkanı ve [docs/UNINSTALL.md](docs/UNINSTALL.md) içindeki dosyalarnı silip taşlañız. [docs/GETTING_STARTED.md](docs/GETTING_STARTED.md) baqıñız.
* **macOS:** programnı ilk sefer *Sistema Sazlamaları > Mahremiyet ve Emniyet* bölüginde tasdıqlañız.
* **Kaynaq:** er bir arşiv yığılğan commit'ni köstere; AGPL kapsamındaki parçalar kaynaq teklifi ile birlikte berile (`osatura --version`, `/source`).

## Saalar boyunca hususiyetler

Teferruat ve tam tañlavlar: [docs/CLI_REFERENCE.md](docs/CLI_REFERENCE.md); qısmen olğan yaki eksik olğan: [docs/LIMITATIONS.md](docs/LIMITATIONS.md).

* **Resim modeli.** Vektor yolları, toldurmalar, çizgiler (kesik çizgiler, deñişken qalınlıq), toğru ve yuvarlaq renk keçişleri, maskeler, qarıştırma usulları, qatlam başına tesirler (bulanıqlıq, kölge, ton, toldurma), tor bükmeli (mesh warp) resim qatlamları, suvuq metaball'lar, çokköşe boolean amelleri, deterministik zerreçikler, saqlanğan çekimli çok tüzlemli kamera, saa çuqurlığı.
* **İskeletleme (rigging).** İleri kinematikli sümükler; eki sümüklı, yumuşaq, uzağan ve FABRIK IK; had, çekleyiciler, yaylar; ağırlıq aletleri ile qaplama; qafes (lattice), omurğa, morf, sallanuv (wobble) ve qafes-qutu (cage) deformatorları; alfadan tor izlev; bükülüv pivotları ve yapıştıruv; sürüciler (sürgüler, joystik'ler, körünüş deñişimi); kostüm (skin) toplamları; qatlam adlarından özünden iskeletleme; köz qırquv (clipping); yerleşim qaplayıcıları ve sürüştirüv bölgeleri.
* **Animatsiya.** Bézier/basamaq/yay/sekirüv yumuşatuvlı açarlar, ifadeler ve sürülgen kanallar, keçiş qatlamları, çekimler (takes) ve qatlamlı bir klip yığını, devir ve yerinde çevirüv, ayaq qıfılı, mıknatıslar, yol ardından barıv, bekleyüv (idle) ve üst-üste tüşüv (overlap) yaratıcıları, zincir/saç/qumaş fizikası, sesten yaki bir metin dökümünden dudaq eşleştirüv, lafnı añlağan baş areketi, BVH yañıdan nişanlav, canlı kiriş (MIDI, sıçqan, oyun qumandası, siz berğen web kamerası işaret noqtaları), qırquv, soluv ve qarıştıruvlı ses izleri.
* **Çalışma zamanı.** 1B qarıştırma ağaçlı vaziyet makineleri, malümat bağlav, sürüştirüv fizikası, hata hadli teferruat derecesi, bir Rhai betik qorunğan sahası (sandbox), yama amelleri üzerinden bir vekil (MCP) serveri.
* **Çıqtı.** SVG, PNG, PNG ardıllıqları ve sprite saifeleri, GIF, APNG, MP4/WebM (ffmpeg vasıtasıyla), öz içinde tam HTML oynatıcı, Lottie ve dotLottie, glTF 2.0 ikili, OpenEXR/16 bit PNG, OCA; ölçü nişanlı çıqaruv (`export-fit`). İçeri alıv: SVG, OpenRaster, Lottie, BVH, PNG/GIF/APNG ardıllıqları.
* **Kalite aletleri.** `check`, `lint`, manalı `diff`, ısı haritalı poza fuzzing'i, idrakli fark ve altın (golden) kadrlı animatsiya CI'ı ([docs/CI.md](docs/CI.md)), manalı birleştirüvli sürüm teşkerüvi (`vcs`), yanıp-sönüv ve areket içün emniyet teşkerüvleri.
* **Stüdiya.** CLI tarafından berilgen brauzer redaktorı: tuval gizmo'ları, zaman çizgisi, dope sheet ve grafik redaktorı, üstüne qoyulğan qatlamlar, komanda paleti ve qısqa yollar, keri al/tekrarla, ihtiyariy bir belgi ve devamlı bir jurnal ile aqiqiy zamanda çok qullanıcılı redaktelev ([docs/STUDIO.md](docs/STUDIO.md)).
* **Kütüphaneler.** Berqarar Rust cephesi ([docs/API.md](docs/API.md)), C ABI ([docs/C_ABI.md](docs/C_ABI.md)), WebAssembly modülü ve JavaScript sarmalayıcısı (CI'da Node astında yığıla ve sınala, yalıñız başsız Chromium'da çalıştırıldı; [docs/WASM.md](docs/WASM.md)), ihtiyariy wgpu işleyicisi.

## Tez başlav

Talaplar: yañı berqarar bir Rust alet zinciri (yaki [Ndir](#download) bölüginden azır bir arşiv: `cargo build` satırını atlañız ve açılğan `osatura` dosyasını qullanıñız). `ffmpeg` yalıñız MP4/WebM çıqaruv ve mp3/ogg ses içün kerek; hiç bir vaqıt pakete qoşulmay. Aşağıdaki er komanda bu README içün çalıştırıldı (hata ayıqlav yığması, Linux). Neşir yığmaları (`cargo build --release`) işlev içün çoq daa tez ve `target/release` ile aynı şekilde qullanıla.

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

`voice.wav`, siz berğen er angi mono yaki stereo WAV dosyasıdır. Stüdiya yalıñız `127.0.0.1` adresini diñley ve diger sunucı adları içün sorğularnı ret ete; paylaşmaq içün evvelâ [docs/SECURITY.md](docs/SECURITY.md) dosyasını oquñız.

Kütüphanelerni qullanıñız:

```sh
cargo build -p osatura-capi                      # target/debug/libosatura_capi.so and .a
gcc -std=c99 -o smoke osatura-capi/tests/smoke.c -Ltarget/debug -losatura_capi
LD_LIBRARY_PATH=target/debug ./smoke demo.json    # abi 1, 48 frames, 320x240, rc=0, checksum=...
```

Rust cephesi `osatura_core::prelude` modülidir ([docs/API.md](docs/API.md)); daa fazla C ve Python misalleri [docs/C_ABI.md](docs/C_ABI.md) içinde.

Testler (paylaşılğan bir makinede hata ayıqlav yığmasında taxminen 14 daqiqa; [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md) baqıñız):

```sh
cargo test --workspace
cargo test --doc -p osatura-core
cargo test -p osatura-cli --test spdx_audit
```

## Depo qurulışı

| Yol | Mündericesi | Lisenziya |
|---|---|---|
| `osatura-core/` | motor, formatlar, aletler, berqarar cephe `api` | MPL-2.0 |
| `osatura-cli/` | `osatura` ikilisi, stüdiya ve işbirligi serveri, baştan soñğa ve tütün testleri | AGPL-3.0-or-later |
| `osatura-gui/` | `osatura-studio`, yerli bir pencerede stüdiya (Windows ve macOS; Linux'ta bir qaralama) | AGPL-3.0-or-later |
| `osatura-capi/` | C ABI (`osatura.h`, paylaşılğan ve statik kütüphane) | MPL-2.0 |
| `osatura-wasm/` | WebAssembly ABI, JavaScript sarmalayıcısı, demo saifesi (CI'da yığıla) | MPL-2.0 |
| `osatura-gpu/` | ihtiyariy wgpu işleyicisi (adetiy aza degil) | MPL-2.0 |
| `docs/` | belgeler (CC-BY-4.0) ve yaratılğan üçünci taraf dosyaları | CC-BY-4.0 |
| `.github/workflows/` | CI (`ci.yml`) ve neşir yığmaları (`release.yml`) | MPL-2.0 |
| `scripts/` | `e2e.sh`, `licence-audit.sh` | MPL-2.0 |
| `LICENSES/`, `REUSE.toml`, `deny.toml` | lisenziya metinleri, lisenziya üst malümatı, bağlılıq siyaseti | - |
| `ROADMAP.md`, `FEATURES.md`, `CLEANROOM.md`, `LICENSING.md`, `TRADEMARK.md`, `CONTRIBUTING.md`, `CHANGELOG.md` | proyekt belgeleri | CC-BY-4.0 |

## Belge haritası

[docs/INDEX.md](docs/INDEX.md) ile başlañız (bütün belgeler, oquyıcı toplulıqları, oquv yolları).

| Saife | Kim içün |
|---|---|
| [docs/GETTING_STARTED.md](docs/GETTING_STARTED.md) | ilk proyekt, işlev, çıqaruv |
| [docs/CLI_REFERENCE.md](docs/CLI_REFERENCE.md) | er komanda ve tañlav |
| [docs/STUDIO.md](docs/STUDIO.md) | brauzer redaktorı |
| [docs/RIGGING_GUIDE.md](docs/RIGGING_GUIDE.md) | iskelet qurmaq |
| [docs/ANIMATION_GUIDE.md](docs/ANIMATION_GUIDE.md) | canlandırmaq, kliplar, fizika, ses |
| [docs/PROJECT_FORMAT.md](docs/PROJECT_FORMAT.md) | JSON proyekt formatı |
| [docs/EXPORT_FORMATS.md](docs/EXPORT_FORMATS.md) | er formatnıñ ne taşığanı ve neni taşlağanı |
| [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) | layiha ve modüller |
| [docs/GLOSSARY.md](docs/GLOSSARY.md) | istılahlar |
| [docs/FAQ.md](docs/FAQ.md) | sıq berilgen suallar |
| [docs/API.md](docs/API.md) | Rust cephesi 1.4 |
| [docs/C_ABI.md](docs/C_ABI.md) | C arayüzü |
| [docs/WASM.md](docs/WASM.md) | WebAssembly (CI'da yığıla, yalıñız başsız Chromium'da çalıştırıldı) |
| [docs/CI.md](docs/CI.md) | animatsiya CI'ı |
| [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md) | yığmaq, sınamaq, qaideler, neşir |
| [docs/SECURITY.md](docs/SECURITY.md) | tehdit modeli ve pekitüv |
| [CODE_SIGNING_POLICY.md](CODE_SIGNING_POLICY.md) · [PRIVACY.md](PRIVACY.md) · [docs/UNINSTALL.md](docs/UNINSTALL.md) | kod imzalav siyaseti, mahremiyet, çıqarıv |
| [docs/LIMITATIONS.md](docs/LIMITATIONS.md) | belgili hadler |
| [docs/PATENT_NOTES.md](docs/PATENT_NOTES.md), [docs/THIRD_PARTY.md](docs/THIRD_PARTY.md), [docs/THIRD_PARTY_NOTICES.md](docs/THIRD_PARTY_NOTICES.md) | patentler, bağlılıq lisenziyaları |
| [CHANGELOG.md](CHANGELOG.md), [ROADMAP.md](ROADMAP.md), [FEATURES.md](FEATURES.md) | tarih, plan ve teferruatlı vaziyet, hususiyet matritsası |
| [CLEANROOM.md](CLEANROOM.md), [LICENSING.md](LICENSING.md), [TRADEMARK.md](TRADEMARK.md), [CONTRIBUTING.md](CONTRIBUTING.md) | menşe, lisenziyalar, ad siyaseti, qatqı qaideleri |

## Lisenziya hulâsası

* **MPL-2.0**: `osatura-core`, `osatura-capi`, `osatura-wasm`, `osatura-gpu` kütüphaneleri ve `scripts/` içün: olarnı öz programıñızğa, açıq yaki qapalı, bağlay bilesiñiz; bu dosyalardaki deñişiklikler MPL astında neşir etilmeli.
* **AGPL-3.0-or-later**: `osatura-cli` (komanda satırı ve stüdiya) ve `osatura-gui` (onıñ aqrabasındaki pencere) içün. Onı deñiştirseñiz ve başqalarınıñ şebeke üzerinden onıñ ile aqiqiy temasqa kirmesine yol qoysañız, 13-nçi madde olarğa kaynağıñıznı teklif etmegiñizni talap ete: `osatura studio --source-url URL` kaynağıñ nerede olğanını neşir ete; `/source` ve `osatura --version` teklifni taşıylar.
* **CC-BY-4.0**: belgeler ve sintetik malümat içün (qoşulğan sintetik yüz tapıcı modeli de dahil).
* **Proyektleriñiz ve işlevleriñiz (render) siziñ qala.**
* Ad ve logo bu lisenziyalar kapsamında degil ([TRADEMARK.md](TRADEMARK.md)). Patent vaziyeti bayalanmadı ([docs/PATENT_NOTES.md](docs/PATENT_NOTES.md)). Qatqı yapılğan kod içün ticaret yaki çift lisenziya, qatqıcı lisenziya anlaşması olmadan mümkün degil ve beyle bir anlaşma yoq.
* Üçünci taraf crate'ler: 2026 s. 24 oktâbr envanterinde 363 (bütün platformalar ve nişanlar birlikte, pencere ilovesiniñ yalıñız Windows / macOS / Linux crate'leri ile birlikte; belli bir ikili dosya bir alt toplamnı ihtiva ete), altı zayıf copyleft MPL-2.0 crate'inden başqa er biri serbest (permissive): ihtiyariy `scripting` hususiyetiniñ artındaki `smartstring` ve yalıñız `osatura-gui` pencere ilovesi çeke bilgen beş crate (`cssparser`, `cssparser-macros`, `dtoa-short`, `selectors`, `option-ext`) ([docs/THIRD_PARTY.md](docs/THIRD_PARTY.md)). ffmpeg hiç bir vaqıt pakete qoşulmay.

[COPYRIGHT](COPYRIGHT), [LICENSES/](LICENSES/) ve [LICENSING.md](LICENSING.md) baqıñız. Bularnıñ hiç biri uquqiy maslaat degil; avukat közden keçirüvi alâ kütile.

## Qatqı yapmaq

Qatqılar, deñiştirgen parçanıñ lisenziyası astında qabul etile. [CONTRIBUTING.md](CONTRIBUTING.md) (er commit bir `Signed-off-by` satırını talap ete, DCO 1.1), [CLEANROOM.md](CLEANROOM.md) (yalıñız açıq kaynaqlardan tatbiq etiñiz; mülkiyetli yaki uyumsız lisenziyalı koddan köçürmeñiz) ve [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md) (qaideler, yañı modül içün teşkerüv cedveli, testler) belgelerini oquñız. Yahşı ilk qatqılar: [docs/LIMITATIONS.md](docs/LIMITATIONS.md) içinden bir tüzetüv, WebAssembly teşkerüv cedvelini aqiqiy bir çalıştıruv, Windows / macOS çalıştırılabilir dosyalarınıñ aqiqiy masaüstü testi, aqiqiy bir GPU qıyaslavı.

Emniyet meseleleri: açıq bir mesele (issue) açmañız; [docs/SECURITY.md](docs/SECURITY.md) 10-nçı bölügini ardından barıñız.

## Destek

OSATURA, Alexandru-Ionuț Chiuță (Alexio) tarafından österile. Sizge faydalı olsa, işni destekley bilesiñiz:

* Buy Me a Coffee: <https://buymeacoffee.com/echo.of.the.strings>
* Patreon: <https://patreon.com/c/alexio_tf>

Saqlayıcı ile alâqa (`osatura --version` tarafından da basıla): alexio@trom.tf.

## Minnetdarlıq

* Algoritmalarnıñ ardından barğan açıq makalelerniñ ve derslikleriñ müellifleri, modül başına [CLEANROOM.md](CLEANROOM.md) içinde adlandırılğan (Bézier ve spline matematikası, kerli kinematika, toğru qarışımlı qaplama, ortaça qıymet koordinatları, eğri uyduruv ve başqaları).
* OSATURA'nıñ oqığan ve yazğan açıq şartnameleri: SVG, OpenRaster, OCA, Lottie/dotLottie, glTF, APNG, WebM, OpenEXR, BVH, PNG, GIF.
* Üzerine qurulğan Rust crate'leri, lisenziyaları ile birlikte [docs/THIRD_PARTY.md](docs/THIRD_PARTY.md) içinde sıralanğan; ösirce `tiny-skia`, `serde`, `png`, `zip`, `rhai` ve `wgpu`.
* Yuqarıdaki bağlantılar vasıtasıyla proyektni destekleğen er kes.
