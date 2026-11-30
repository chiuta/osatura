<!-- SPDX-License-Identifier: CC-BY-4.0 -->
<!-- Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio) -->
# OSATURA

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · **Türkçe** · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

**Languages:** [English](https://github.com/chiuta/osatura/blob/main/README.md) · [Română](https://github.com/chiuta/osatura/blob/main/README.ro.md) · [Français](https://github.com/chiuta/osatura/blob/main/README.fr.md) · [Italiano](https://github.com/chiuta/osatura/blob/main/README.it.md) · [Español](https://github.com/chiuta/osatura/blob/main/README.es.md) · [Português](https://github.com/chiuta/osatura/blob/main/README.pt.md) · [Deutsch](https://github.com/chiuta/osatura/blob/main/README.de.md) · [Magyar](https://github.com/chiuta/osatura/blob/main/README.hu.md)

**Rust ile yazılmış bir 2B vektör iskelet (rigging) ve animasyon motoru: kemikler, IK, kaplama (skinning), deformatörler, bir durum makinesi çalışma zamanı, bir komut satırı araç takımı, bir tarayıcı stüdyosu ve gömülebilir kütüphaneler; hepsi tek bir çalışma alanında.**

![Başı, kulağı, atkuyruğu, gövdesi, parmaklı kolları, bacakları ve ayakları olan, yana dönük bir karakter; yanından kayan bir zeminde olduğu yerde yürüyor; yerleşik demo projesinde osatura export komutunun gerçek çıktısı](docs/img/walk.gif)

*Ne üretir: yerleşik yürüyen kişi, `osatura demo-person` ve `osatura export` ile dışa aktarılmış (projenin tamamı tek bir JSON dosyasıdır). İki dakikada deneyin: [docs/GETTING_STARTED.md](docs/GETTING_STARTED.md).*

**[Kod imzalama politikası](CODE_SIGNING_POLICY.md)** · [Gizlilik](PRIVACY.md) · [İndir](#download)

## Özet ve felsefe

OSATURA, vektör şekillerden ve görüntülerden bir karakter ya da sahne kurmanıza, onu kemikler ve kısıtlarla iskeletlemenize, anahtar kareler, klipler ve fizikle canlandırmanıza ve GIF, video, Lottie, glTF, kendi kendine yeten bir HTML oynatıcı ya da etkileşimli bir çalışma zamanı olarak dışarı vermenize olanak tanır. Küçük, deterministik parçalardan oluşur: aynı proje ve aynı tohum (seed) aynı pikselleri verir, her araç belgelenmiş bir JSON projesini okur ve yazar, her komut bir terminalden çalışır; böylece animasyon kaynak kod gibi betiklenebilir, gözden geçirilebilir, karşılaştırılabilir (diff) ve test edilebilir.

Projeyi şekillendiren ilkeler:

* **Bağımsız uygulama.** Kamuya açık şartnamelerden, makalelerden ve ders kitabı matematiğinden yazılmıştır. Rakiplerin özellik listelerine yalnızca *kapsam* için bakılmıştır; üçüncü taraf kaynak kodu kopyalanmamıştır ve proje herhangi bir tescilli biçimi ne okur ne de yazar. Bu katı bir temiz oda (clean-room) süreci değildir ([CLEANROOM.md](CLEANROOM.md), araştırma açıklaması dahil) ve Moho ya da başka bir ticari ürünle bağlantılı, onlardan türetilmiş veya onlarla uyumlu değildir. Kodun büyük bölümü bir yapay zekâ modeliyle yazılmıştır.
* **Dürüst durum.** Her özellik, *yapmadığı* şeylerle birlikte açıklanır ([docs/LIMITATIONS.md](docs/LIMITATIONS.md), [ROADMAP.md](ROADMAP.md) bölüm 9).
* **Varsayılan olarak güvenli.** Girdide panik yok, sonlu değer denetimleri, kaynak sınırları, atomik yazmalar, varlık yolları proje klasörüyle sınırlı ([docs/SECURITY.md](docs/SECURITY.md)).
* **Önce açık biçimler.** OpenRaster, OCA, SVG, Lottie, glTF, APNG, WebM, EXR; tasarım gereği tescilli dosya biçimi yok.
* **Küçük bağımlılık ayak izi**; lisans politikası testler ve `cargo deny` ile denetlenir.

## Durum

*Ad: proje 24 Eki 2026'ya kadar ARMATURA olarak adlandırılıyordu ve bir marka araştırmasından sonra OSATURA olarak yeniden adlandırıldı ([docs/LIMITATIONS.md](docs/LIMITATIONS.md) L-78). Depo ve site adresi de yeniden adlandırıldı (eski depo bağlantıları yönlendirilir).*

> **Alfa. Yayımlanmış son ön sürüm: `v0.1.0-alpha.5`.** Windows x86-64, macOS arm64 ve Linux x86-64 için çalıştırılabilir dosyalar ile WebAssembly modülü GitHub Actions tarafından derlenir ve <https://github.com/chiuta/osatura/releases> adresindeki bir *taslak* ön sürüme eklenir (taslak, elle yayımlanana kadar yalnızca sahibi tarafından görülebilir). Tüm crate'ler hâlâ `0.1.0` sürümündedir; geçmişteki "v0.5 / v0.6 / v0.7" sürüm numaraları değil, *özellik düzeyleridir* ([CHANGELOG.md](CHANGELOG.md)).
>
> | Doğrulanan | Doğrulanmayan |
> |---|---|
> | **Yerel (Linux x86-64, 24 Eki 2026):** `cargo test --workspace --exclude osatura-gpu --exclude osatura-gui` komutunun 1343 testi ve 19 doc-test geçer (GPU crate'i bir bağdaştırıcı, pencere crate'i bir masaüstü gerektirir; bundan önce GPU crate'i dahil sayı 1368'di). **GitHub Actions'ta (24 Eki 2026, araç zinciri 1.97.0):** test paketi ve `clippy -D warnings` Linux, macOS (arm64) ve Windows'ta geçer; `cargo deny` ve `reuse lint` geçer; WebAssembly modülü `wasm32-unknown-unknown` için derlenir ve sarmalayıcının testi Node 20 altında gerçek modüle karşı geçer; yayın ikili dosyaları bir duman testini (`--version`, `demo`, `check`, `render`) geçer ve `osatura-studio --selftest` Windows ve macOS'ta çalışır. Stüdyonun başsız Chromium ile beş duman testi yerelde geçer (CI bunları çalıştırmaz); CLI, Rust cephesi (facade) ve C ABI (ASan/UBSan altında da) belgelerdeki örneklerle çalıştırıldı | **Çalıştırılabilir dosyaları gerçek bir Windows ya da macOS masaüstünde hiç kimse kullanmadı**: Windows çift tıklama başlatıcısı ve `osatura-studio` pencere uygulaması (WebView2 / WKWebView) CI'da yalnızca derlendi ve kendi kendine test edildi; ikili dosyalar **kod imzalı değil** (SmartScreen "Bilinmeyen yayıncı", macOS Gatekeeper); Linux ikilisi yalnızca bir Ubuntu çalıştırıcısında derlendi; **WebAssembly modülü yalnızca başsız Chromium'da çalıştırıldı** (Firefox ve Safari denenmedi; GPU olmadan 640x480 kare başına yaklaşık 73 ms); stüdyo üretimde hiçbir kişi tarafından kullanılmadı ve Chromium dışındaki bir tarayıcıda da kullanılmadı; gerçek bir GPU (yalnızca yazılım bağdaştırıcısı), web kamerası, fotoğraf ya da hareket yakalama dosyası hiç kullanılmadı; güvenlik denetimi, avukat incelemesi ya da patent taraması yok |
>
> Herhangi bir şeye bel bağlamadan önce [docs/LIMITATIONS.md](docs/LIMITATIONS.md) dosyasını okuyun (önem derecesi ve geçici çözümle 78 numaralı sınır).

## Canlı demo ve animasyon örnekleri

* **Canlı demo (tarayıcıda, barındırılan): planlanıyor.** Bugün barındırılan bir demo ve işaret edilecek bir web adresi yoktur. O zamana kadar stüdyoyu yerelde deneyebilirsiniz (`osatura studio demo.json --port 8080`, bkz. Hızlı başlangıç) ya da bir sürüm çıktığında `osatura-web.tar.gz` arşiviyle deneyebilirsiniz; WebAssembly demo sayfası şimdiye kadar yalnızca `.wasm` dosyası olmadan başsız Chromium'da yüklenmiştir ([docs/WASM.md](docs/WASM.md)), bu nedenle tarayıcıda doğrulanmış bir görüntüleme beklemeyin.
* **Bu depoda bulunan animasyon örnekleri** (dosya listesinde denetlendi, bu incelemede yeniden işlenmedi):
  * [`docs/img/walk.gif`](docs/img/walk.gif): yerleşik yürüyen kişi, `osatura export` komutunun gerçek çıktısı (bu sayfanın başındaki görüntü); [`docs/img/walk-cycle.png`](docs/img/walk-cycle.png): aynı döngü bir sayfa olarak.
  * [`docs/examples/pip.svg`](docs/examples/pip.svg) ve [`docs/examples/pip-rig.rhai`](docs/examples/pip-rig.rhai): bir çizim ve onu iskeletleyip yürüme döngüsü veren betik; [docs/TUTORIAL_SVG.md](docs/TUTORIAL_SVG.md) içinde adım adım kullanılır (sonuç: [`docs/img/tutorial-svg-walk.png`](docs/img/tutorial-svg-walk.png)).
  * `osatura demo` (iskelet demosu, 48 kare) ve `osatura demo-fx` (sıvı, boolean işlemleri, parçacıklar) kendiniz işleyip dışa aktarabileceğiniz proje dosyaları üretir.
  * Daha fazla animasyonlu örnek: henüz eklenmedi (planlanıyor).

## Olgunluk: nereden başlamalı

OSATURA, tek bir kişinin doğrulayabileceğinden çok daha fazla özelliğe sahiptir. Bu tablo, yazarın çabayı önce nereye verdiğini söyler. **Bu bir niyettir, kalite garantisi değildir: yazar dışında hiçbir animatör bunların hiçbirini henüz kullanmadı** ([docs/LIMITATIONS.md](docs/LIMITATIONS.md)).

| Katman | Ne | Ne anlama gelir |
|---|---|---|
| Çekirdek | Proje biçimi, kemikler, IK, kaplama, anahtarlar ve yumuşatma (easing), işleme, GIF, PNG, SVG, Lottie ve HTML'e dışa aktarma, `osatura` komut satırı, stüdyonun temelleri | Önce düzeltilir, en çok testle kapsanır, buradan başlayın ([eğitim](docs/TUTORIAL_SVG.md)) |
| Desteklenen | Deformatörler, fizik, durum makineleri, SVG ve OpenRaster içe aktarma, C kütüphanesi, WebAssembly modülü | Testlerde çalışır; üzerinde daha az göz var |
| Deneysel | Mocap yeniden hedefleme, dudak eşleme ve konuşma, yüz algılama, canlı girdi, iş birliği, sürüm denetimi, boyut hedefli dışa aktarma, ayrıntı düzeyi, GPU ile işleme | Pürüzler ve değişiklikler bekleyin; henüz üzerine bir şey inşa etmeyin |

## İndir

Sahibi taslak sürümü yayımladıktan sonra, hazır arşivler projenin [Sürümler sayfasında](https://github.com/chiuta/osatura/releases) bulunur. **[Kod imzalama politikası](CODE_SIGNING_POLICY.md)** · [Gizlilik](PRIVACY.md) (programlar siz istemedikçe ağ üzerinden hiçbir şey göndermez) · [Kaldırma](docs/UNINSTALL.md) · [Bir indirmeyi doğrulama](docs/VERIFY_DOWNLOADS.md)

| Arşiv | İçerik |
|---|---|
| `osatura-windows-x86_64.zip` | `osatura.exe` (komut satırı + stüdyo sunucusu), `osatura-studio.exe` (pencere uygulaması), C kütüphanesi ve başlığı, lisanslar, üçüncü taraf bildirimleri |
| `osatura-macos-arm64.tar.gz` | `osatura`, `osatura-studio` (yalnızca Apple silikon), C kütüphanesi ve başlığı, lisanslar, bildirimler |
| `osatura-linux-x86_64.tar.gz` | `osatura`, C kütüphanesi ve başlığı, lisanslar, bildirimler (pencere uygulaması yok: `osatura studio` ve bir tarayıcı kullanın); glibc 2.35+ gerekir (Ubuntu 22.04+, Debian 12+, Fedora 36+) |
| `osatura-linux-x86_64-musl.tar.gz` | RHEL/Rocky/Alma 8 ve 9, Debian 10 ve 11, Ubuntu 20.04 gibi eski dağıtımlar için statik `osatura` (musl libc, sistem kütüphanesi gerekmez); C kütüphanesi yok; glibc derlemesinden yaklaşık %5-50 daha yavaş. **alpha.4'te yok**: bir sonraki sürümle başlar |
| `osatura-web.tar.gz` | `osatura_wasm.wasm`, `osatura.js`, demo `index.html` (yalnızca başsız Chromium'da çalıştırıldı, bkz. [docs/WASM.md](docs/WASM.md)) |
| `SHA256SUMS.txt` | her indirmeyi bununla denetleyin |
| `*.sigstore.json` | Her dosyanın Sigstore imzası ([docs/VERIFY_DOWNLOADS.md](docs/VERIFY_DOWNLOADS.md)) |

* **Windows:** `Documents\OSATURA\first-rig.json` dosyasını (yürüyen kişi demosu: kulaklı baş, parmaklı eller, ayak parmaklı ayaklar) oluşturmak ve stüdyoyu tarayıcınızda açmak için `osatura.exe` dosyasına çift tıklayın ya da kendi penceresi için `osatura-studio.exe` dosyasına çift tıklayın. Her iki program da henüz Authenticode ile imzalanmamıştır ([Kod imzalama politikası](CODE_SIGNING_POLICY.md)): SmartScreen'de *Daha fazla bilgi*, ardından *Yine de çalıştır* seçeneğini seçin. Hiçbir şey kurulmaz: OSATURA'yı kaldırmak için klasörü ve [docs/UNINSTALL.md](docs/UNINSTALL.md) içindeki dosyaları silin. Bkz. [docs/GETTING_STARTED.md](docs/GETTING_STARTED.md).
* **macOS:** programı ilk seferde *Sistem Ayarları > Gizlilik ve Güvenlik* bölümünde onaylayın.
* **Kaynak:** her arşiv, derlendiği commit'i belirtir; AGPL kapsamındaki parçalar kaynak teklifiyle birlikte sunulur (`osatura --version`, `/source`).

## Alanlara göre özellikler

Ayrıntılar ve tam seçenekler: [docs/CLI_REFERENCE.md](docs/CLI_REFERENCE.md); kısmi olan veya eksik olan: [docs/LIMITATIONS.md](docs/LIMITATIONS.md).

* **Çizim modeli.** Vektör yolları, dolgular, konturlar (kesikli çizgiler, değişken genişlik), doğrusal ve dairesel renk geçişleri, maskeler, karışım kipleri, katman başına efektler (bulanıklık, gölge, ton, dolgu), ağ bükmeli (mesh warp) görüntü katmanları, sıvı metaball'lar, çokgen boolean işlemleri, deterministik parçacıklar, kayıtlı çekimlerle çok düzlemli kamera, alan derinliği.
* **İskeletleme (rigging).** İleri kinematikli kemikler; iki kemikli, yumuşak, esneyen ve FABRIK IK; sınırlar, kısıtlar, yaylar; ağırlık araçlarıyla kaplama; kafes (lattice), omurga, morf, sallanma (wobble) ve kafes-kutu (cage) deformatörleri; alfadan ağ izleme; bükme pivotları ve yapıştırma; sürücüler (kaydırıcılar, joystick'ler, görünüm değişimi); kostüm (skin) setleri; katman adlarından otomatik iskeletleme; göz kırpma (clipping); yerleşim kapsayıcıları ve kaydırma bölgeleri.
* **Animasyon.** Bézier/basamak/yay/zıplama yumuşatmalı anahtarlar, ifadeler ve sürülen kanallar, geçiş katmanları, çekimler (takes) ve katmanlı bir klip yığını, döngü ve yerinde dönüştürme, ayak kilidi, mıknatıslar, yol izleme, bekleme (idle) ve çakışma (overlap) üreteçleri, zincir/saç/kumaş fiziği, sesten ya da bir metin dökümünden dudak eşleme, konuşmaya duyarlı baş hareketi, BVH yeniden hedefleme, canlı girdi (MIDI, fare, oyun kumandası, sizin sağladığınız web kamerası işaret noktaları), kırpma, kararma ve karıştırmalı ses izleri.
* **Çalışma zamanı.** 1B karışım ağaçlı durum makineleri, veri bağlama, kaydırma fiziği, hata sınırlı ayrıntı düzeyi, bir Rhai betik korumalı alanı (sandbox), yama işlemleri üzerinden bir aracı (MCP) sunucusu.
* **Çıktı.** SVG, PNG, PNG dizileri ve sprite sayfaları, GIF, APNG, MP4/WebM (ffmpeg aracılığıyla), kendi kendine yeten HTML oynatıcı, Lottie ve dotLottie, glTF 2.0 ikili, OpenEXR/16 bit PNG, OCA; boyut hedefli dışa aktarma (`export-fit`). İçe aktarma: SVG, OpenRaster, Lottie, BVH, PNG/GIF/APNG dizileri.
* **Kalite araçları.** `check`, `lint`, anlamsal `diff`, ısı haritalı poz fuzzing'i, algısal fark ve altın (golden) karelerle animasyon CI'ı ([docs/CI.md](docs/CI.md)), anlamsal birleştirmeli sürüm denetimi (`vcs`), yanıp sönme ve hareket için güvenlik denetimleri.
* **Stüdyo.** CLI tarafından sunulan tarayıcı düzenleyicisi: tuval gizmo'ları, zaman çizelgesi, dope sheet ve grafik düzenleyici, bindirmeler, komut paleti ve kısayollar, geri al/yinele, isteğe bağlı bir belirteç ve kalıcı bir günlükle gerçek zamanlı çok kullanıcılı düzenleme ([docs/STUDIO.md](docs/STUDIO.md)).
* **Kütüphaneler.** Kararlı Rust cephesi ([docs/API.md](docs/API.md)), C ABI ([docs/C_ABI.md](docs/C_ABI.md)), WebAssembly modülü ve JavaScript sarmalayıcısı (CI'da Node altında derlenip test edilir, yalnızca başsız Chromium'da çalıştırıldı; [docs/WASM.md](docs/WASM.md)), isteğe bağlı wgpu işleyicisi.

## Hızlı başlangıç

Gereksinimler: güncel bir kararlı Rust araç zinciri (ya da [İndir](#download) bölümünden hazır bir arşiv: `cargo build` satırını atlayın ve açılmış `osatura` dosyasını kullanın). `ffmpeg` yalnızca MP4/WebM dışa aktarma ve mp3/ogg ses için gereklidir; hiçbir zaman pakete dahil edilmez. Aşağıdaki her komut bu README için çalıştırıldı (hata ayıklama derlemesi, Linux). Sürüm derlemeleri (`cargo build --release`) işleme için çok daha hızlıdır ve `target/release` ile aynı şekilde kullanılır.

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

`voice.wav`, sizin sağladığınız herhangi bir mono ya da stereo WAV dosyasıdır. Stüdyo yalnızca `127.0.0.1` adresini dinler ve diğer ana bilgisayar adları için gelen istekleri reddeder; paylaşmak için önce [docs/SECURITY.md](docs/SECURITY.md) dosyasını okuyun.

Kütüphaneleri kullanın:

```sh
cargo build -p osatura-capi                      # target/debug/libosatura_capi.so and .a
gcc -std=c99 -o smoke osatura-capi/tests/smoke.c -Ltarget/debug -losatura_capi
LD_LIBRARY_PATH=target/debug ./smoke demo.json    # abi 1, 48 frames, 320x240, rc=0, checksum=...
```

Rust cephesi `osatura_core::prelude` modülüdür ([docs/API.md](docs/API.md)); daha fazla C ve Python örneği [docs/C_ABI.md](docs/C_ABI.md) içindedir.

Testler (paylaşımlı bir makinede hata ayıklama derlemesinde yaklaşık 14 dakika; bkz. [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md)):

```sh
cargo test --workspace
cargo test --doc -p osatura-core
cargo test -p osatura-cli --test spdx_audit
```

## Depo yapısı

| Yol | İçerik | Lisans |
|---|---|---|
| `osatura-core/` | motor, biçimler, araçlar, kararlı cephe `api` | MPL-2.0 |
| `osatura-cli/` | `osatura` ikilisi, stüdyo ve iş birliği sunucusu, uçtan uca ve duman testleri | AGPL-3.0-or-later |
| `osatura-gui/` | `osatura-studio`, yerel bir pencerede stüdyo (Windows ve macOS; Linux'ta bir taslak) | AGPL-3.0-or-later |
| `osatura-capi/` | C ABI (`osatura.h`, paylaşımlı ve statik kütüphane) | MPL-2.0 |
| `osatura-wasm/` | WebAssembly ABI, JavaScript sarmalayıcısı, demo sayfası (CI'da derlenir) | MPL-2.0 |
| `osatura-gpu/` | isteğe bağlı wgpu işleyicisi (varsayılan üye değil) | MPL-2.0 |
| `docs/` | belgeler (CC-BY-4.0) ve üretilmiş üçüncü taraf dosyaları | CC-BY-4.0 |
| `.github/workflows/` | CI (`ci.yml`) ve sürüm derlemeleri (`release.yml`) | MPL-2.0 |
| `scripts/` | `e2e.sh`, `licence-audit.sh` | MPL-2.0 |
| `LICENSES/`, `REUSE.toml`, `deny.toml` | lisans metinleri, lisans üst verisi, bağımlılık politikası | - |
| `ROADMAP.md`, `FEATURES.md`, `CLEANROOM.md`, `LICENSING.md`, `TRADEMARK.md`, `CONTRIBUTING.md`, `CHANGELOG.md` | proje belgeleri | CC-BY-4.0 |

## Belge haritası

[docs/INDEX.md](docs/INDEX.md) ile başlayın (tüm belgeler, hedef kitleler, okuma yolları).

| Sayfa | Kimin için |
|---|---|
| [docs/GETTING_STARTED.md](docs/GETTING_STARTED.md) | ilk proje, işleme, dışa aktarma |
| [docs/CLI_REFERENCE.md](docs/CLI_REFERENCE.md) | her komut ve seçenek |
| [docs/STUDIO.md](docs/STUDIO.md) | tarayıcı düzenleyicisi |
| [docs/RIGGING_GUIDE.md](docs/RIGGING_GUIDE.md) | iskelet kurma |
| [docs/ANIMATION_GUIDE.md](docs/ANIMATION_GUIDE.md) | canlandırma, klipler, fizik, ses |
| [docs/PROJECT_FORMAT.md](docs/PROJECT_FORMAT.md) | JSON proje biçimi |
| [docs/EXPORT_FORMATS.md](docs/EXPORT_FORMATS.md) | her biçimin neyi taşıdığı ve neyi düşürdüğü |
| [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) | tasarım ve modüller |
| [docs/GLOSSARY.md](docs/GLOSSARY.md) | terimler |
| [docs/FAQ.md](docs/FAQ.md) | sık sorulan sorular |
| [docs/API.md](docs/API.md) | Rust cephesi 1.4 |
| [docs/C_ABI.md](docs/C_ABI.md) | C arayüzü |
| [docs/WASM.md](docs/WASM.md) | WebAssembly (CI'da derlenir, yalnızca başsız Chromium'da çalıştırıldı) |
| [docs/CI.md](docs/CI.md) | animasyon CI'ı |
| [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md) | derleme, test, kurallar, sürüm |
| [docs/SECURITY.md](docs/SECURITY.md) | tehdit modeli ve sertleştirme |
| [CODE_SIGNING_POLICY.md](CODE_SIGNING_POLICY.md) · [PRIVACY.md](PRIVACY.md) · [docs/UNINSTALL.md](docs/UNINSTALL.md) | kod imzalama politikası, gizlilik, kaldırma |
| [docs/LIMITATIONS.md](docs/LIMITATIONS.md) | bilinen sınırlar |
| [docs/PATENT_NOTES.md](docs/PATENT_NOTES.md), [docs/THIRD_PARTY.md](docs/THIRD_PARTY.md), [docs/THIRD_PARTY_NOTICES.md](docs/THIRD_PARTY_NOTICES.md) | patentler, bağımlılık lisansları |
| [CHANGELOG.md](CHANGELOG.md), [ROADMAP.md](ROADMAP.md), [FEATURES.md](FEATURES.md) | geçmiş, plan ve ayrıntılı durum, özellik matrisi |
| [CLEANROOM.md](CLEANROOM.md), [LICENSING.md](LICENSING.md), [TRADEMARK.md](TRADEMARK.md), [CONTRIBUTING.md](CONTRIBUTING.md) | köken, lisanslar, ad politikası, katkı kuralları |

## Lisans özeti

* **MPL-2.0**: `osatura-core`, `osatura-capi`, `osatura-wasm`, `osatura-gpu` kütüphaneleri ve `scripts/` için: bunları kendi programınıza, açık ya da kapalı, bağlayabilirsiniz; bu dosyalarda yapılan değişiklikler MPL altında yayımlanmalıdır.
* **AGPL-3.0-or-later**: `osatura-cli` (komut satırı ve stüdyo) ve `osatura-gui` (onun etrafındaki pencere) için. Onu değiştirirseniz ve başkalarının bir ağ üzerinden onunla etkileşim kurmasına izin verirseniz, 13. madde onlara kaynağınızı sunmanızı gerektirir: `osatura studio --source-url URL` kaynağın nerede olduğunu yayımlar; `/source` ve `osatura --version` teklifi taşır.
* **CC-BY-4.0**: belgeler ve sentetik varlıklar için (dahil edilen sentetik yüz algılayıcı modeli de dahil).
* **Projeleriniz ve işlemeleriniz (render) sizin kalır.**
* Ad ve logo bu lisansların kapsamında değildir ([TRADEMARK.md](TRADEMARK.md)). Patent durumu değerlendirilmemiştir ([docs/PATENT_NOTES.md](docs/PATENT_NOTES.md)). Katkıda bulunulan kod için ticari ya da çift lisans, bir katkıcı lisans sözleşmesi olmadan mümkün değildir ve böyle bir sözleşme yoktur.
* Üçüncü taraf crate'ler: 24 Eki 2026 envanterinde 363 (tüm platformlar ve hedefler birlikte, pencere uygulamasının yalnızca Windows / macOS / Linux crate'leri dahil; belirli bir ikili dosya bir alt kümeyi içerir), altı zayıf copyleft MPL-2.0 crate'i dışında hepsi izin vericidir (permissive): isteğe bağlı `scripting` özelliğinin arkasındaki `smartstring` ve yalnızca `osatura-gui` pencere uygulamasının çekebileceği beş crate (`cssparser`, `cssparser-macros`, `dtoa-short`, `selectors`, `option-ext`) ([docs/THIRD_PARTY.md](docs/THIRD_PARTY.md)). ffmpeg hiçbir zaman pakete dahil edilmez.

Bkz. [COPYRIGHT](COPYRIGHT), [LICENSES/](LICENSES/) ve [LICENSING.md](LICENSING.md). Bunların hiçbiri hukuki tavsiye değildir; bir avukat incelemesi hâlâ beklemektedir.

## Katkıda bulunma

Katkılar, değiştirdikleri parçanın lisansı altında memnuniyetle karşılanır. [CONTRIBUTING.md](CONTRIBUTING.md) (her commit bir `Signed-off-by` satırı gerektirir, DCO 1.1), [CLEANROOM.md](CLEANROOM.md) (yalnızca kamuya açık kaynaklardan uygulayın; tescilli ya da uyumsuz lisanslı koddan kopyalamayın) ve [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md) (kurallar, yeni bir modül için denetim listesi, testler) belgelerini okuyun. İyi ilk katkılar: [docs/LIMITATIONS.md](docs/LIMITATIONS.md) içinden bir düzeltme, WebAssembly denetim listesinin gerçek bir çalıştırması, Windows / macOS çalıştırılabilir dosyalarının gerçek bir masaüstü testi, gerçek bir GPU kıyaslaması.

Güvenlik sorunları: herkese açık bir sorun (issue) açmayın; [docs/SECURITY.md](docs/SECURITY.md) bölüm 10'u izleyin.

## Destek

OSATURA, Alexandru-Ionuț Chiuță (Alexio) tarafından geliştirilmektedir. Size yararlıysa çalışmayı destekleyebilirsiniz:

* Buy Me a Coffee: <https://buymeacoffee.com/echo.of.the.strings>
* Patreon: <https://patreon.com/c/alexio_tf>

Bakımcı iletişimi (`osatura --version` tarafından da yazdırılır): alexio@trom.tf.

## Teşekkürler

* Algoritmaların izlediği kamuya açık makalelerin ve ders kitaplarının yazarları, modül başına [CLEANROOM.md](CLEANROOM.md) içinde adlandırılmıştır (Bézier ve spline matematiği, ters kinematik, doğrusal karışımlı kaplama, ortalama değer koordinatları, eğri uydurma ve diğerleri).
* OSATURA'nın okuduğu ve yazdığı açık şartnameler: SVG, OpenRaster, OCA, Lottie/dotLottie, glTF, APNG, WebM, OpenEXR, BVH, PNG, GIF.
* Üzerine inşa edildiği Rust crate'leri, lisanslarıyla birlikte [docs/THIRD_PARTY.md](docs/THIRD_PARTY.md) içinde listelenmiştir; özellikle `tiny-skia`, `serde`, `png`, `zip`, `rhai` ve `wgpu`.
* Yukarıdaki bağlantılar aracılığıyla projeyi destekleyen herkes.
