<!-- SPDX-License-Identifier: CC-BY-4.0 -->
<!-- Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio) -->
# OSATURA

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · **Polski** · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

**Languages:** [English](https://github.com/chiuta/osatura/blob/main/README.md) · [Română](https://github.com/chiuta/osatura/blob/main/README.ro.md) · [Français](https://github.com/chiuta/osatura/blob/main/README.fr.md) · [Italiano](https://github.com/chiuta/osatura/blob/main/README.it.md) · [Español](https://github.com/chiuta/osatura/blob/main/README.es.md) · [Português](https://github.com/chiuta/osatura/blob/main/README.pt.md) · [Deutsch](https://github.com/chiuta/osatura/blob/main/README.de.md) · [Magyar](https://github.com/chiuta/osatura/blob/main/README.hu.md)

**Silnik do wektorowego riggingu i animacji 2D w Ruście: kości, IK, skinning, deformery, środowisko uruchomieniowe z maszyną stanów, zestaw narzędzi wiersza poleceń, studio w przeglądarce i osadzalne biblioteki, wszystko w jednym workspace.**

![Postać widziana z boku z głową, uchem, kucykiem, tułowiem, rękami z palcami, nogami i stopami, idąca w miejscu po przesuwającym się podłożu; rzeczywisty wynik polecenia osatura export na wbudowanym projekcie demonstracyjnym](docs/img/walk.gif)

*Co potrafi stworzyć: wbudowana idąca postać, wyeksportowana poleceniami `osatura demo-person` i `osatura export` (cały projekt to jeden plik JSON). Wypróbuj w dwie minuty: [docs/GETTING_STARTED.md](docs/GETTING_STARTED.md).*

**[Zasady podpisywania kodu](CODE_SIGNING_POLICY.md)** · [Prywatność](PRIVACY.md) · [Pobieranie](#download)

## Podsumowanie i filozofia

OSATURA pozwala zbudować postać lub scenę z kształtów wektorowych i obrazów, wyposażyć ją w kości i ograniczenia (constraints), animować za pomocą kluczy, klipów i fizyki oraz wyeksportować jako GIF, wideo, Lottie, glTF, samodzielny odtwarzacz HTML lub interaktywne środowisko uruchomieniowe. Składa się z małych, deterministycznych elementów: ten sam projekt i ten sam seed dają te same piksele, każde narzędzie czyta i zapisuje udokumentowany projekt JSON, a każde polecenie działa z terminala, więc animację można skryptować, recenzować, porównywać (diff) i testować jak kod źródłowy.

Zasady kształtujące projekt:

* **Niezależna implementacja.** Napisana na podstawie publicznych specyfikacji, artykułów naukowych i podręcznikowej matematyki. Listy funkcji konkurencji posłużyły wyłącznie do określenia *zakresu*; nie skopiowano żadnego cudzego kodu źródłowego, a projekt nie czyta ani nie zapisuje żadnego zastrzeżonego formatu. Nie jest to ścisły proces clean-room (zob. [CLEANROOM.md](CLEANROOM.md), wraz z ujawnieniem przeprowadzonych badań) i projekt nie jest powiązany z programem Moho ani żadnym innym produktem komercyjnym, nie wywodzi się z niego ani nie jest z nim zgodny. Kod został w dużej mierze napisany z pomocą modelu AI.
* **Szczery status.** Każda funkcja jest opisana razem z tym, czego *nie* robi ([docs/LIMITATIONS.md](docs/LIMITATIONS.md), [ROADMAP.md](ROADMAP.md) sekcja 9).
* **Bezpieczne domyślnie.** Brak paniki na danych wejściowych, kontrole wartości skończonych, limity zasobów, zapisy atomowe, ścieżki zasobów ograniczone do folderu projektu ([docs/SECURITY.md](docs/SECURITY.md)).
* **Najpierw otwarte formaty.** OpenRaster, OCA, SVG, Lottie, glTF, APNG, WebM, EXR; z założenia brak zastrzeżonych formatów plików.
* **Mała liczba zależności** z polityką licencyjną sprawdzaną przez testy i `cargo deny`.

## Status

*Nazwa: do 24 października 2026 projekt nazywał się ARMATURA i został przemianowany na OSATURA po sprawdzeniu znaków towarowych ([docs/LIMITATIONS.md](docs/LIMITATIONS.md) L-78). Repozytorium i adres strony również zmieniono (stare linki do repozytorium przekierowują).*

> **Alfa. Ostatnie opublikowane wydanie wstępne: `v0.1.0-alpha.5`.** Pliki wykonywalne dla Windows x86-64, macOS arm64 i Linux x86-64 oraz moduł WebAssembly są budowane przez GitHub Actions i dołączane do *szkicu* wydania wstępnego (draft) na <https://github.com/chiuta/osatura/releases> (szkic jest widoczny tylko dla właściciela, dopóki nie zostanie opublikowany ręcznie). Wszystkie crates nadal mają wersję `0.1.0`; „v0.5 / v0.6 / v0.7” to w historii *poziomy funkcji*, a nie numery wydań ([CHANGELOG.md](CHANGELOG.md)).
>
> | Zweryfikowano | Niezweryfikowano |
> |---|---|
> | **Lokalnie (Linux x86-64, 24 października 2026):** 1343 testy `cargo test --workspace --exclude osatura-gpu --exclude osatura-gui` oraz 19 doc-testów przechodzi (crate GPU wymaga adaptera, a crate okienkowy pulpitu; wcześniej liczba z crate GPU wynosiła 1368). **Na GitHub Actions (24 października 2026, toolchain 1.97.0):** zestaw testów i `clippy -D warnings` przechodzą na Linuksie, macOS (arm64) i Windows; `cargo deny` i `reuse lint` przechodzą; moduł WebAssembly buduje się dla `wasm32-unknown-unknown`, a test wrappera przechodzi na prawdziwym module pod Node 20; binaria wydania przechodzą smoke test (`--version`, `demo`, `check`, `render`), a `osatura-studio --selftest` działa na Windows i macOS. Pięć smoke testów studia w headless Chromium przechodzi lokalnie (CI ich nie uruchamia); CLI, fasada Rusta i C ABI (także pod ASan/UBSan) zostały uruchomione z przykładami z dokumentacji | **Żaden człowiek nie używał plików wykonywalnych na prawdziwym pulpicie Windows ani macOS**: launcher uruchamiany dwukrotnym kliknięciem w Windows i aplikacja okienkowa `osatura-studio` (WebView2 / WKWebView) zostały w CI tylko skompilowane i sprawdzone selftestem; binaria **nie są podpisane kodem** (SmartScreen „Nieznany wydawca”, macOS Gatekeeper); binarium dla Linuksa zbudowano tylko na runnerze z Ubuntu; **moduł WebAssembly uruchomiono tylko w headless Chromium** (Firefoksa i Safari nie próbowano; około 73 ms na klatkę 640x480 bez GPU); studia nigdy nie używał człowiek w produkcji ani w przeglądarce innej niż Chromium; nigdy nie użyto prawdziwego GPU (tylko adaptera programowego), kamery internetowej, fotografii ani pliku motion capture; brak audytu bezpieczeństwa, przeglądu prawnika i badania patentowego |
>
> Zanim na czymkolwiek zaczniesz polegać, przeczytaj [docs/LIMITATIONS.md](docs/LIMITATIONS.md) (78 ponumerowanych ograniczeń z wagą i obejściem).

## Demo na żywo i przykłady animacji

* **Demo na żywo (w przeglądarce, hostowane): planowane.** Obecnie nie ma hostowanego dema ani adresu internetowego, na który można by wskazać. Do tego czasu studio można wypróbować lokalnie (`osatura studio demo.json --port 8080`, zob. Szybki start) lub, gdy wydanie będzie istnieć, za pomocą archiwum `osatura-web.tar.gz`; strona demo WebAssembly została dotąd załadowana tylko w headless Chromium bez pliku `.wasm` ([docs/WASM.md](docs/WASM.md)), więc nie oczekuj zweryfikowanego renderowania w przeglądarce.
* **Przykłady animacji istniejące w tym repozytorium** (sprawdzone na liście plików, nie renderowane ponownie podczas tego przeglądu):
  * [`docs/img/walk.gif`](docs/img/walk.gif): wbudowana idąca postać, rzeczywisty wynik `osatura export` (obraz na początku tej strony); [`docs/img/walk-cycle.png`](docs/img/walk-cycle.png): ten sam cykl jako arkusz.
  * [`docs/examples/pip.svg`](docs/examples/pip.svg) i [`docs/examples/pip-rig.rhai`](docs/examples/pip-rig.rhai): rysunek oraz skrypt, który wyposaża go w rig i cykl chodu, użyte krok po kroku w [docs/TUTORIAL_SVG.md](docs/TUTORIAL_SVG.md) (wynik: [`docs/img/tutorial-svg-walk.png`](docs/img/tutorial-svg-walk.png)).
  * `osatura demo` (demo riga, 48 klatek) i `osatura demo-fx` (ciecz, operacje boolowskie, cząsteczki) generują pliki projektów, które możesz samodzielnie wyrenderować i wyeksportować.
  * Więcej animowanych przykładów: jeszcze nie dodano (planowane).

## Dojrzałość: od czego zacząć

OSATURA ma znacznie więcej funkcji, niż jedna osoba jest w stanie zweryfikować. Ta tabela mówi, gdzie autor kieruje wysiłek w pierwszej kolejności. **To zamiar, a nie gwarancja jakości: żaden animator poza autorem nie używał jeszcze niczego z tego** ([docs/LIMITATIONS.md](docs/LIMITATIONS.md)).

| Poziom | Co | Co to oznacza |
|---|---|---|
| Rdzeń | Format projektu, kości, IK, skinning, klucze i easing, renderowanie, eksport do GIF, PNG, SVG, Lottie i HTML, wiersz poleceń `osatura`, podstawy studia | Naprawiane najpierw, objęte największą liczbą testów, zacznij tutaj ([samouczek](docs/TUTORIAL_SVG.md)) |
| Wspierane | Deformery, fizyka, maszyny stanów, import SVG i OpenRaster, biblioteka C, moduł WebAssembly | Działa w testach; mniej osób na to patrzy |
| Eksperymentalne | Retargeting mocapu, lip-sync i mowa, wykrywanie twarzy, wejście na żywo, współpraca, kontrola wersji, eksport do docelowego rozmiaru, poziom szczegółowości, renderowanie na GPU | Spodziewaj się niedoskonałości i zmian; nie buduj jeszcze na tym |

## Pobieranie

Gotowe archiwa, gdy właściciel opublikuje szkic wydania, są na [stronie Releases](https://github.com/chiuta/osatura/releases) projektu. **[Zasady podpisywania kodu](CODE_SIGNING_POLICY.md)** · [Prywatność](PRIVACY.md) (programy nic nie wysyłają przez sieć, dopóki o to nie poprosisz) · [Odinstalowanie](docs/UNINSTALL.md) · [Weryfikacja pobranego pliku](docs/VERIFY_DOWNLOADS.md)

| Archiwum | Zawartość |
|---|---|
| `osatura-windows-x86_64.zip` | `osatura.exe` (wiersz poleceń + serwer studia), `osatura-studio.exe` (aplikacja okienkowa), biblioteka C i nagłówek, licencje, informacje o komponentach zewnętrznych |
| `osatura-macos-arm64.tar.gz` | `osatura`, `osatura-studio` (tylko Apple silicon), biblioteka C i nagłówek, licencje, informacje |
| `osatura-linux-x86_64.tar.gz` | `osatura`, biblioteka C i nagłówek, licencje, informacje (bez aplikacji okienkowej: użyj `osatura studio` i przeglądarki); wymaga glibc 2.35+ (Ubuntu 22.04+, Debian 12+, Fedora 36+) |
| `osatura-linux-x86_64-musl.tar.gz` | statyczny `osatura` (musl libc, bez bibliotek systemowych) dla starszych dystrybucji, takich jak RHEL/Rocky/Alma 8 i 9, Debian 10 i 11, Ubuntu 20.04; bez biblioteki C; o około 5-50 % wolniejszy niż wersja z glibc. **Nie ma go w alpha.4**: pojawi się od następnego wydania |
| `osatura-web.tar.gz` | `osatura_wasm.wasm`, `osatura.js`, demo `index.html` (uruchamiane tylko w headless Chromium, zob. [docs/WASM.md](docs/WASM.md)) |
| `SHA256SUMS.txt` | sprawdź z nim każde pobranie |
| `*.sigstore.json` | podpis Sigstore każdego pliku ([docs/VERIFY_DOWNLOADS.md](docs/VERIFY_DOWNLOADS.md)) |

* **Windows:** kliknij dwukrotnie `osatura.exe`, aby utworzyć `Documents\OSATURA\first-rig.json` (demo idącej postaci: głowa z uchem, dłonie z palcami, stopy z palcami) i otworzyć studio w przeglądarce, albo kliknij dwukrotnie `osatura-studio.exe`, aby uzyskać własne okno. Oba programy nie są jeszcze podpisane Authenticode ([Zasady podpisywania kodu](CODE_SIGNING_POLICY.md)): w SmartScreen wybierz *Więcej informacji*, a następnie *Uruchom mimo to*. Nic się nie instaluje: aby usunąć OSATURA, usuń folder i pliki wymienione w [docs/UNINSTALL.md](docs/UNINSTALL.md). Zob. [docs/GETTING_STARTED.md](docs/GETTING_STARTED.md).
* **macOS:** przy pierwszym uruchomieniu zatwierdź program w *Ustawienia systemowe > Prywatność i ochrona*.
* **Źródło:** każde archiwum podaje commit, z którego zostało zbudowane; części na licencji AGPL są udostępniane wraz z ofertą kodu źródłowego (`osatura --version`, `/source`).

## Funkcje według obszarów

Szczegóły i dokładne opcje: [docs/CLI_REFERENCE.md](docs/CLI_REFERENCE.md); co jest częściowe lub brakuje: [docs/LIMITATIONS.md](docs/LIMITATIONS.md).

* **Model rysowania.** Ścieżki wektorowe, wypełnienia, obrysy (kreskowane, o zmiennej szerokości), gradienty liniowe i radialne, maski, tryby mieszania, efekty na poziomie warstwy (rozmycie, cień, tonowanie, wypełnienie), warstwy obrazów z mesh warp, ciekłe metaballs, operacje boolowskie na wielokątach, deterministyczne cząsteczki, kamera multiplane z zapisanymi ujęciami, głębia ostrości.
* **Rigging.** Kości z kinematyką prostą; IK dwukościowe, miękkie, rozciągliwe i FABRIK; limity, constraints, sprężyny; skinning z narzędziami do wag; deformery lattice, spine, morph, wobble i cage; trasowanie meshu z kanału alfa; pivoty warpu i glue; sterowniki (drivers: suwaki, joysticki, przełączanie widoków); zestawy skinów; auto-rig z nazw warstw; przycinanie oczu; kontenery układu i obszary przewijania.
* **Animacja.** Klucze z easingiem Bézier/step/spring/bounce, wyrażenia i kanały sterowane, warstwy przełączające, takes i warstwowy stos klipów, konwersja na pętlę i animację w miejscu, blokada stopy, magnesy, podążanie po ścieżce, generatory idle i overlap, fizyka łańcuchów/włosów/tkaniny, lip-sync z dźwięku lub transkrypcji, ruch głowy reagujący na mowę, retargeting BVH, wejście na żywo (MIDI, mysz, gamepad, landmarki z kamery, które dostarczasz), ścieżki dźwiękowe z przycinaniem, wyciszaniem i miksowaniem.
* **Runtime.** Maszyny stanów z drzewami mieszania 1-D (blend trees), wiązanie danych, fizyka przewijania, poziom szczegółowości z ograniczeniem błędu, piaskownica skryptowa Rhai, serwer agenta (MCP) działający na operacjach patch.
* **Wyjście.** SVG, PNG, sekwencje PNG i sprite sheety, GIF, APNG, MP4/WebM (przez ffmpeg), samodzielny odtwarzacz HTML, Lottie i dotLottie, binarny glTF 2.0, OpenEXR/16-bitowy PNG, OCA; eksport do docelowego rozmiaru (`export-fit`). Import: SVG, OpenRaster, Lottie, BVH, sekwencje PNG/GIF/APNG.
* **Narzędzia jakości.** `check`, `lint`, semantyczny `diff`, fuzzing póz z mapami cieplnymi, animacyjne CI z diffem percepcyjnym i złotymi klatkami (golden frames) ([docs/CI.md](docs/CI.md)), kontrola wersji z semantycznym merge (`vcs`), kontrole bezpieczeństwa dotyczące migotania i ruchu.
* **Studio.** Edytor w przeglądarce udostępniany przez CLI: gizma na kanwie, oś czasu, dope sheet i edytor wykresów, nakładki, paleta poleceń i skróty, undo/redo, edycja wielu użytkowników w czasie rzeczywistym z opcjonalnym tokenem i trwałym logiem ([docs/STUDIO.md](docs/STUDIO.md)).
* **Biblioteki.** Stabilna fasada Rusta ([docs/API.md](docs/API.md)), C ABI ([docs/C_ABI.md](docs/C_ABI.md)), moduł WebAssembly i wrapper JavaScript (budowane i testowane pod Node w CI, uruchamiane tylko w headless Chromium; [docs/WASM.md](docs/WASM.md)), opcjonalny renderer wgpu.

## Szybki start

Wymagania: aktualny stabilny toolchain Rusta (lub gotowe archiwum z sekcji [Pobieranie](#download): pomiń wiersz `cargo build` i użyj rozpakowanego `osatura`). `ffmpeg` jest potrzebny tylko do eksportu MP4/WebM i dla dźwięku mp3/ogg; nigdy nie jest dołączany. Każde poniższe polecenie zostało uruchomione na potrzeby tego README (kompilacja debug, Linux). Kompilacje release (`cargo build --release`) są znacznie szybsze w renderowaniu i używa się ich tak samo z `target/release`.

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

`voice.wav` to dowolny plik WAV mono lub stereo, który dostarczasz. Studio nasłuchuje wyłącznie na `127.0.0.1` i odrzuca żądania dla innych nazw hostów; zanim zaczniesz je udostępniać, przeczytaj [docs/SECURITY.md](docs/SECURITY.md).

Użycie bibliotek:

```sh
cargo build -p osatura-capi                      # target/debug/libosatura_capi.so and .a
gcc -std=c99 -o smoke osatura-capi/tests/smoke.c -Ltarget/debug -losatura_capi
LD_LIBRARY_PATH=target/debug ./smoke demo.json    # abi 1, 48 frames, 320x240, rc=0, checksum=...
```

Fasadą Rusta jest `osatura_core::prelude` ([docs/API.md](docs/API.md)); więcej przykładów w C i Pythonie jest w [docs/C_ABI.md](docs/C_ABI.md).

Testy (około 14 minut w kompilacji debug na współdzielonej maszynie; zob. [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md)):

```sh
cargo test --workspace
cargo test --doc -p osatura-core
cargo test -p osatura-cli --test spdx_audit
```

## Struktura repozytorium

| Ścieżka | Zawartość | Licencja |
|---|---|---|
| `osatura-core/` | silnik, formaty, narzędzia, stabilna fasada `api` | MPL-2.0 |
| `osatura-cli/` | binarium `osatura`, serwer studia i współpracy, testy end-to-end i smoke | AGPL-3.0-or-later |
| `osatura-gui/` | `osatura-studio`, studio w natywnym oknie (Windows i macOS; namiastka na Linuksie) | AGPL-3.0-or-later |
| `osatura-capi/` | C ABI (`osatura.h`, biblioteka współdzielona i statyczna) | MPL-2.0 |
| `osatura-wasm/` | ABI WebAssembly, wrapper JavaScript, strona demo (budowane w CI) | MPL-2.0 |
| `osatura-gpu/` | opcjonalny renderer wgpu (nie jest domyślnym członkiem) | MPL-2.0 |
| `docs/` | dokumentacja (CC-BY-4.0) i generowane pliki podmiotów trzecich | CC-BY-4.0 |
| `.github/workflows/` | CI (`ci.yml`) i budowanie wydań (`release.yml`) | MPL-2.0 |
| `scripts/` | `e2e.sh`, `licence-audit.sh` | MPL-2.0 |
| `LICENSES/`, `REUSE.toml`, `deny.toml` | teksty licencji, metadane licencyjne, polityka zależności | - |
| `ROADMAP.md`, `FEATURES.md`, `CLEANROOM.md`, `LICENSING.md`, `TRADEMARK.md`, `CONTRIBUTING.md`, `CHANGELOG.md` | dokumenty projektu | CC-BY-4.0 |

## Mapa dokumentacji

Zacznij od [docs/INDEX.md](docs/INDEX.md) (wszystkie dokumenty, odbiorcy, ścieżki czytania).

| Strona | Dla |
|---|---|
| [docs/GETTING_STARTED.md](docs/GETTING_STARTED.md) | pierwszy projekt, renderowanie, eksport |
| [docs/CLI_REFERENCE.md](docs/CLI_REFERENCE.md) | każde polecenie i opcja |
| [docs/STUDIO.md](docs/STUDIO.md) | edytor w przeglądarce |
| [docs/RIGGING_GUIDE.md](docs/RIGGING_GUIDE.md) | budowanie rigów |
| [docs/ANIMATION_GUIDE.md](docs/ANIMATION_GUIDE.md) | animowanie, klipy, fizyka, dźwięk |
| [docs/PROJECT_FORMAT.md](docs/PROJECT_FORMAT.md) | format projektu JSON |
| [docs/EXPORT_FORMATS.md](docs/EXPORT_FORMATS.md) | co każdy format przenosi, a co pomija |
| [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) | projekt i moduły |
| [docs/GLOSSARY.md](docs/GLOSSARY.md) | terminy |
| [docs/FAQ.md](docs/FAQ.md) | częste pytania |
| [docs/API.md](docs/API.md) | fasada Rusta 1.4 |
| [docs/C_ABI.md](docs/C_ABI.md) | interfejs C |
| [docs/WASM.md](docs/WASM.md) | WebAssembly (budowane w CI, uruchamiane tylko w headless Chromium) |
| [docs/CI.md](docs/CI.md) | animacyjne CI |
| [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md) | budowanie, testy, konwencje, wydanie |
| [docs/SECURITY.md](docs/SECURITY.md) | model zagrożeń i utwardzanie |
| [CODE_SIGNING_POLICY.md](CODE_SIGNING_POLICY.md) · [PRIVACY.md](PRIVACY.md) · [docs/UNINSTALL.md](docs/UNINSTALL.md) | zasady podpisywania kodu, prywatność, odinstalowanie |
| [docs/LIMITATIONS.md](docs/LIMITATIONS.md) | znane ograniczenia |
| [docs/PATENT_NOTES.md](docs/PATENT_NOTES.md), [docs/THIRD_PARTY.md](docs/THIRD_PARTY.md), [docs/THIRD_PARTY_NOTICES.md](docs/THIRD_PARTY_NOTICES.md) | patenty, licencje zależności |
| [CHANGELOG.md](CHANGELOG.md), [ROADMAP.md](ROADMAP.md), [FEATURES.md](FEATURES.md) | historia, plan i szczegółowy status, macierz funkcji |
| [CLEANROOM.md](CLEANROOM.md), [LICENSING.md](LICENSING.md), [TRADEMARK.md](TRADEMARK.md), [CONTRIBUTING.md](CONTRIBUTING.md) | pochodzenie, licencje, zasady dotyczące nazwy, zasady współtworzenia |

## Podsumowanie licencji

* **MPL-2.0** dla bibliotek `osatura-core`, `osatura-capi`, `osatura-wasm`, `osatura-gpu` oraz dla `scripts/`: możesz je zlinkować z własnym programem, otwartym lub zamkniętym; zmiany w tych plikach muszą być opublikowane na licencji MPL.
* **AGPL-3.0-or-later** dla `osatura-cli` (wiersz poleceń i studio) oraz `osatura-gui` (okno wokół niego). Jeśli go zmodyfikujesz i umożliwisz innym interakcję z nim przez sieć, sekcja 13 wymaga, abyś zaoferował im swój kod źródłowy: `osatura studio --source-url URL` publikuje, gdzie się on znajduje; `/source` i `osatura --version` zawierają ofertę.
* **CC-BY-4.0** dla dokumentacji i syntetycznych zasobów (w tym syntetycznego modelu detektora twarzy).
* **Twoje projekty i wyrenderowane wyniki pozostają twoje.**
* Nazwa i logo nie są objęte tymi licencjami ([TRADEMARK.md](TRADEMARK.md)). Status patentowy nie został oceniony ([docs/PATENT_NOTES.md](docs/PATENT_NOTES.md)). Komercyjna lub podwójna licencja na wniesiony kod nie jest możliwa bez umowy licencyjnej współtwórcy (contributor licence agreement), a taka nie istnieje.
* Crates podmiotów trzecich: 363 w inwentarzu z 24 października 2026 (wszystkie platformy i cele razem, co obejmuje crates aplikacji okienkowej tylko dla Windows / macOS / Linux; konkretne binarium zawiera podzbiór), wszystkie permisywne poza sześcioma crates ze słabym copyleftem MPL-2.0: `smartstring` za opcjonalną funkcją `scripting` oraz pięć (`cssparser`, `cssparser-macros`, `dtoa-short`, `selectors`, `option-ext`), które może wciągnąć tylko aplikacja okienkowa `osatura-gui` ([docs/THIRD_PARTY.md](docs/THIRD_PARTY.md)). ffmpeg nigdy nie jest dołączany.

Zob. [COPYRIGHT](COPYRIGHT), [LICENSES/](LICENSES/) i [LICENSING.md](LICENSING.md). Nic z tego nie jest poradą prawną; przegląd prawnika jest nadal oczekiwany.

## Współtworzenie

Wkład jest mile widziany na licencji tej części, którą zmienia. Przeczytaj [CONTRIBUTING.md](CONTRIBUTING.md) (każdy commit wymaga wiersza `Signed-off-by`, DCO 1.1), [CLEANROOM.md](CLEANROOM.md) (implementuj wyłącznie z publicznych źródeł; nie kopiuj z kodu zastrzeżonego ani na niezgodnej licencji) oraz [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md) (konwencje, lista kontrolna dla nowego modułu, testy). Dobre pierwsze wkłady: poprawka z [docs/LIMITATIONS.md](docs/LIMITATIONS.md), rzeczywiste przejście listy kontrolnej WebAssembly, test plików wykonywalnych dla Windows / macOS na prawdziwym pulpicie, benchmark na prawdziwym GPU.

Problemy z bezpieczeństwem: nie otwieraj publicznego zgłoszenia (issue); postępuj zgodnie z [docs/SECURITY.md](docs/SECURITY.md) sekcja 10.

## Wsparcie

OSATURA jest rozwijana przez Alexandru-Ionuț Chiuță (Alexio). Jeśli jest dla ciebie przydatna, możesz wesprzeć tę pracę:

* Buy Me a Coffee: <https://buymeacoffee.com/echo.of.the.strings>
* Patreon: <https://patreon.com/c/alexio_tf>

Kontakt z opiekunem (wypisywany również przez `osatura --version`): alexio@trom.tf.

## Podziękowania

* Autorom publicznych artykułów naukowych i podręczników, za którymi podążają algorytmy, wymienionym przy każdym module w [CLEANROOM.md](CLEANROOM.md) (matematyka krzywych Béziera i splajnów, kinematyka odwrotna, liniowy blend skinning, współrzędne wartości średniej (mean-value coordinates), dopasowanie krzywych i inne).
* Otwartym specyfikacjom, które OSATURA czyta i zapisuje: SVG, OpenRaster, OCA, Lottie/dotLottie, glTF, APNG, WebM, OpenEXR, BVH, PNG, GIF.
* Crates Rusta, na których się opiera, wymienionym wraz z licencjami w [docs/THIRD_PARTY.md](docs/THIRD_PARTY.md), w szczególności `tiny-skia`, `serde`, `png`, `zip`, `rhai` i `wgpu`.
* Wszystkim, którzy wspierają projekt za pośrednictwem powyższych linków.
