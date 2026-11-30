<!-- SPDX-License-Identifier: CC-BY-4.0 -->
<!-- Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio) -->
# OSATURA

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · **ייִדיש** · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

**Languages:** [English](https://github.com/chiuta/osatura/blob/main/README.md) · [Română](https://github.com/chiuta/osatura/blob/main/README.ro.md) · [Français](https://github.com/chiuta/osatura/blob/main/README.fr.md) · [Italiano](https://github.com/chiuta/osatura/blob/main/README.it.md) · [Español](https://github.com/chiuta/osatura/blob/main/README.es.md) · [Português](https://github.com/chiuta/osatura/blob/main/README.pt.md) · [Deutsch](https://github.com/chiuta/osatura/blob/main/README.de.md) · [Magyar](https://github.com/chiuta/osatura/blob/main/README.hu.md)

**אַ 2D וועקטאָר־ריגינג־ און אַנימאַציע־מאָטאָר אין Rust: ביינער, IK, סקינינג, דעפאָרמירער, אַ סטעיט־מאַשין־לויף־סבֿיבֿה, אַ באַפֿעל־שורה־געצייגקאַסטן, אַ בלעטערער־סטודיע און איינבעטבאַרע ביבליאָטעקן, אַלץ אין איין ארבעט־געביט.**

![אַ כאַראַקטער פֿון דער זייט מיט אַ קאָפּ, אויער, פֿערדשוואַנץ, שטאַם, הענט מיט פֿינגער, פֿיס און פֿוסטריט, וואָס גייט אויפֿן אָרט אויף אַן ערד וואָס שאָרכט פֿאַרבײַ; דער אמתער אויסגאַנג פֿון osatura export אויפֿן איינגעבויטן דעמאָ־פּראָיעקט](docs/img/walk.gif)

*וואָס עס שאַפֿט: דער איינגעבויטער גייענדיקער מענטש, עקספּאָרטירט מיט `osatura demo-person` און `osatura export` (דער גאַנצער פּראָיעקט איז איין JSON־טעקע). פּרובירט עס אין צוויי מינוט אַרום: [docs/GETTING_STARTED.md](docs/GETTING_STARTED.md).*

**[פּאָליטיק פֿון קאָד־אונטערשריפֿט](CODE_SIGNING_POLICY.md)** · [פּריוואַטקייט](PRIVACY.md) · [אַראָפּלאָדן](#download)

## קורצער אינהאַלט און פֿילאָסאָפֿיע

OSATURA לאָזט אייך בויען אַ כאַראַקטער אָדער אַ סצענע פֿון וועקטאָר־פֿאָרמען און בילדער, זיי אויסשטאַטן מיט ביינער און באַגרענעצונגען, זיי אַנימירן מיט שליסלען, קליפּס און פֿיזיק, און זיי עקספּאָרטירן ווי GIF, ווידעאָ, Lottie, glTF, אַן אומאָפּהענגיקער HTML־פּלייער אָדער אַ ינטעראַקטיווע לויף־סבֿיבֿה. עס באַשטייט פֿון קליינע, דעטערמיניסטישע טיילן: דער זעלבער פּראָיעקט און דער זעלבער זוימען גיבן די זעלבע פּיקסעלן, יעדעס געצייג לייענט און שרײַבט אַ דאָקומענטירטן JSON־פּראָיעקט, און יעדער באַפֿעל ארבעט פֿון אַ טערמינאַל, אַזוי אַז אַנימאַציע קען ווערן געשריבן ווי אַ סקריפּט, איבערגעקוקט, פֿאַרגליכן און געטעסטעט ווי מקור־קאָד.

פּרינציפּן וואָס פֿאָרמירן דעם פּראָיעקט:

* **אומאָפּהענגיקע אימפּלעמענטאַציע.** געשריבן לויט עפֿנטלעכע ספּעציפֿיקאַציעס, אַרבעטן און לערנבוך־מאַטעמאַטיק. די פֿיטשער־רשימות פֿון קאָנקורענטן זענען באַראַטן געווארן בלויז פֿאַר דעם *אומפֿאַנג*; קיין פֿרעמדער מקור־קאָד איז נישט קאָפּירט געוואָרן, און דער פּראָיעקט לייענט נישט און שרײַבט נישט קיין פּראָפּריעטאַרן פֿאָרמאַט. עס איז נישט קיין שטרענגער „ריינער צימער“־פּראָצעס (קלין־רום) (זע [CLEANROOM.md](CLEANROOM.md), אײַנגערעכנט זײַן אַנטפּלעקונג פֿון דער פֿאָרשונג) און עס איז נישט פֿאַרבונדן מיט Moho אָדער מיט קיין אַנדער קאָמערציעלן פּראָדוקט, נישט אָפּגעלייטעט פֿון אים און נישט קאָמפּאַטיבל מיט אים. דער קאָד איז אין גרויסן טייל געשריבן געוואָרן מיט הילף פֿון אַן AI־מאָדעל.
* **ערלעכער סטאַטוס.** יעדע פֿיטשער ווערט באַשריבן צוזאַמען מיט דעם וואָס זי טוט *נישט* ([docs/LIMITATIONS.md](docs/LIMITATIONS.md), [ROADMAP.md](ROADMAP.md) אָפּטיילונג 9).
* **זיכער לויט פֿאָרמעסדיקער באַשטימונג.** קיין פּאַניק ביי אינפּוט, קאָנטראָלעס פֿאַר ענדלעכע ווערטן, רעסורס־גרענעצן, אַטאָמישע שרײַבונגען, רעסורס־פּאַטס באַגרענעצט צום פּראָיעקט־סעקל ([docs/SECURITY.md](docs/SECURITY.md)).
* **אָפֿענע פֿאָרמאַטן פֿריִער.** OpenRaster, OCA, SVG, Lottie, glTF, APNG, WebM, EXR; קיין פּראָפּריעטאַרע טעקע־פֿאָרמאַטן לויט פּלאַן.
* **קליינער אָפּדרוק פֿון אָפּהענגיקייטן** מיט אַ ליצענץ־פּאָליטיק וואָס ווערט געפּרוּווט דורך טעסטס און `cargo deny`.

## סטאַטוס

*נאָמען: דער פּראָיעקט האָט געהייסן ARMATURA ביז דעם 24סטן אָקט 2026 און איז איבערגענעמען געוואָרן OSATURA נאָך אַ זוך פֿון סחורה־צייכנס ([docs/LIMITATIONS.md](docs/LIMITATIONS.md) L-78). דער ריפּאָזיטאָריע און די וועב־אַדרעס זענען אויך איבערגענעמען געוואָרן (אַלטע ריפּאָזיטאָריע־לינקס שיקן ווײַטער).*

> **אַלפֿא. לעצטער פּובליקירטער פֿאָרויס־ריליס: `v0.1.0-alpha.5`.** די עקסעקוטאַבלס פֿאַר Windows x86-64, macOS arm64 און Linux x86-64 און דער WebAssembly־מאָדול ווערן געבויט דורך GitHub Actions און צוגעפֿאַסט צו אַ *פֿאַרטיקן* (draft) פֿאָרויס־ריליס אויף <https://github.com/chiuta/osatura/releases> (אַ דראַפֿט איז בלויז זעבאַר פֿאַרן אייגנטימער ביז ער פּובליקירט עס מיט דער האַנט). אַלע קרייטס (crates) זענען נאָך ווערסיע `0.1.0`; „v0.5 / v0.6 / v0.7“ זענען *פֿיטשער־שטאַפּלען* אין דער געשיכטע, נישט ריליס־נומערן ([CHANGELOG.md](CHANGELOG.md)).
>
> | פֿאַרעכטיקט | נישט פֿאַרעכטיקט |
> |---|---|
> | **לאָקאַל (Linux x86-64, 24סטן אָקט 2026):** 1343 טעסטס פֿון `cargo test --workspace --exclude osatura-gpu --exclude osatura-gui` פּלוס 19 דאָק־טעסטס גייען דורך (דער GPU־קרייט דאַרף אַן אַדאַפּטער און דער פֿענצטער־קרייט אַ דעסקטאַפּ; פֿריִער איז די צאָל מיט׳ן GPU־קרייט געווען 1368). **אויף GitHub Actions (24סטן אָקט 2026, toolchain 1.97.0):** די טעסט־סוויט און `clippy -D warnings` גייען דורך אויף Linux, macOS (arm64) און Windows; `cargo deny` און `reuse lint` גייען דורך; דער WebAssembly־מאָדול ווערט געבויט פֿאַר `wasm32-unknown-unknown` און דער טעסט פֿון דער אַרומהילונג גייט דורך קעגן דעם אמתן מאָדול אונטער Node 20; די ריליס־בינאַרן גייען דורך אַ רויך־טעסט (`--version`, `demo`, `check`, `render`) און `osatura-studio --selftest` לויפֿט אויף Windows און macOS. פֿינף רויך־טעסטס פֿון דער סטודיע אין headless Chromium גייען דורך לאָקאַל (CI לאָזט זיי נישט לויפֿן); דער CLI, די Rust־פֿאַסאַד און דער C ABI (אויך אונטער ASan/UBSan) זענען געלאָפֿן מיט די ביישפּילן אין דער דאָקומענטאַציע | **קיין מענטש האָט נישט גענוצט די עקסעקוטאַבלס אויף אַן אמתן Windows־ אָדער macOS־דעסקטאַפּ**: דער Windows־דאָפּל־קליק־לאָנטשער און די פֿענצטער־אַפּ `osatura-studio` (WebView2 / WKWebView) זענען בלויז קאָמפּילירט און זעלבסט־געטעסטעט געוואָרן אין CI; די בינאַרן זענען **נישט קאָד־אונטערגעשריבן** (SmartScreen „אומבאַקאַנטער פֿאַרעפֿנטלעכער“, macOS Gatekeeper); די Linux־בינאַר איז געבויט געוואָרן בלויז אויף אַן Ubuntu־runner; **דער WebAssembly־מאָדול איז געלאָפֿן בלויז אין headless Chromium** (Firefox און Safari זענען נישט געפּרוּווט געוואָרן; בערך 73 ms פּער 640x480־פֿריים אָן GPU); די סטודיע איז קיינמאָל נישט גענוצט געוואָרן דורך אַ מענטש אין פּראָדוקציע, אויך נישט אין אַ בלעטערער חוץ Chromium; קיינמאָל איז נישט גענוצט געוואָרן קיין אמתער GPU (בלויז אַ ווייכוואַרג־אַדאַפּטער), וועבקאַמער, פֿאָטאָגראַפֿיע אָדער מאָציע־קאַפּטשער־טעקע; קיין זיכערהייט־אויסדרוק, אַדוואָקאַטן־איבערקוק אָדער פּאַטענט־זוך איז נישט געווען |
>
> לייענט [docs/LIMITATIONS.md](docs/LIMITATIONS.md) (78 נומערירטע באַגרענעצונגען מיט שטרענגקייט און אַ אויסוועג) איידער איר פֿאַרלאָזט זיך אויף עפּעס.

## לעבעדיקער דעמאָ און אַנימאַציע־ביישפּילן

* **לעבעדיקער דעמאָ (אין בלעטערער, געהאָסטעט): געפּלאַנט.** עס איז הײַנט נישטאָ קיין געהאָסטעטער דעמאָ און קיין וועב־אַדרעס צו ווײַזן אויף. ביז דעמאָלט קענט איר פּרוּוון די סטודיע לאָקאַל (`osatura studio demo.json --port 8080`, זע שנעלער אָנהייב) אָדער, ווען עס איז דאָ אַ ריליס, מיט דעם אַרכיוו `osatura-web.tar.gz`; די WebAssembly־דעמאָ־בלאַט איז ביז איצט געלאָדן געוואָרן בלויז אין headless Chromium אָן דער `.wasm`־טעקע ([docs/WASM.md](docs/WASM.md)), דעריבער דערוואַרט נישט קיין פֿאַרעכטיקטע רענדערונג אין בלעטערער.
* **אַנימאַציע־ביישפּילן וואָס עקזיסטירן אין דער דאָזיקער ריפּאָזיטאָריע** (איבערגעקוקט אין דער טעקע־רשימה, נישט ווידער־רענדערט אין דער דאָזיקער איבערקוק):
  * [`docs/img/walk.gif`](docs/img/walk.gif): דער איינגעבויטער גייענדיקער מענטש, אמתער אויסגאַנג פֿון `osatura export` (דאָס בילד אויבן אויף דער דאָזיקער זײַט); [`docs/img/walk-cycle.png`](docs/img/walk-cycle.png): דער זעלבער ציקל ווי אַ בויגן.
  * [`docs/examples/pip.svg`](docs/examples/pip.svg) און [`docs/examples/pip-rig.rhai`](docs/examples/pip-rig.rhai): אַ ציכענונג און דער סקריפּט וואָס ריגט זי און גיט איר אַ גיי־ציקל, גענוצט שריט פֿאַר שריט אין [docs/TUTORIAL_SVG.md](docs/TUTORIAL_SVG.md) (רעזולטאַט: [`docs/img/tutorial-svg-walk.png`](docs/img/tutorial-svg-walk.png)).
  * `osatura demo` (ריג־דעמאָ, 48 פֿריימס) און `osatura demo-fx` (פֿליסיקייט, בולישע אָפּעראַציעס, פּאַרטיקלען) שאַפֿן פּראָיעקט־טעקעס וואָס איר קענט אַליין רענדערן און עקספּאָרטירן.
  * נאָך אַנימירטע ביישפּילן: נאָך נישט צוגעגעבן (געפּלאַנט).

## רײַפֿקייט: וווּ אָנצוהייבן

OSATURA האָט פֿיל מער פֿיטשערס ווי איין מענטש קען פֿאַרעכטיקן. די טאַבעלע זאָגט וווּ דער מחבר לייגט אַרײַן דעם מי פֿריִער. **דאָס איז אַ כּוונה, נישט קיין גאַראַנטיע פֿון קוואַליטעט: קיין אַנימאַטאָר חוץ דעם מחבר האָט נאָך נישט גענוצט קיין שום זאַך דערפֿון** ([docs/LIMITATIONS.md](docs/LIMITATIONS.md)).

| שטאַפּל | וואָס | וואָס עס מיינט |
|---|---|---|
| קערן | פּראָיעקט־פֿאָרמאַט, ביינער, IK, סקינינג, שליסלען און איזינג (easing), רענדערונג, עקספּאָרט קיין GIF, PNG, SVG, Lottie און HTML, די `osatura`־באַפֿעל־שורה, די גרונט פֿון דער סטודיע | ווערט פֿריִער פֿאַרריכט, דעקט מיט די מערסטע טעסטס, הייבט דאָ אָן ([אָנלייטונג](docs/TUTORIAL_SVG.md)) |
| געשטיצט | דעפאָרמירער, פֿיזיק, סטעיט־מאַשינען, SVG־ און OpenRaster־אימפּאָרט, די C־ביבליאָטעק, דער WebAssembly־מאָדול | ארבעט אין טעסטס; ווייניקער אויגן האָבן עס געזען |
| עקספּערימענטאַל | מאָקאַפּ־רעטאַרגעטינג, ליפּ־סינק און רייד, פּנים־דערקענונג, לעבעדיקער אינפּוט, מיטארבעט, ווערסיע־קאָנטראָל, עקספּאָרט מיט גרייס־ציל, דעטאַל־שטאַפּל, GPU־רענדערונג | דערוואַרט שטרוכלען און ענדערונגען; בויט נאָך נישט אויף דעם |

## אַראָפּלאָדן

פֿאַרטיקע אַרכיוון, נאָכדעם ווי דער אייגנטימער פּובליקירט דעם דראַפֿט־ריליס, זענען אויף דער [ריליס־בלאַט](https://github.com/chiuta/osatura/releases) פֿון פּראָיעקט. **[פּאָליטיק פֿון קאָד־אונטערשריפֿט](CODE_SIGNING_POLICY.md)** · [פּריוואַטקייט](PRIVACY.md) (די פּראָגראַמען שיקן גאָרנישט איבערן נעץ סײַדן איר בעט עס) · [אַראָפּנעמען](docs/UNINSTALL.md) · [פֿאַרעכטיקן אַן אַראָפּלאָד](docs/VERIFY_DOWNLOADS.md)

| אַרכיוו | אינהאַלט |
|---|---|
| `osatura-windows-x86_64.zip` | `osatura.exe` (באַפֿעל־שורה + סטודיע־סערווער), `osatura-studio.exe` (פֿענצטער־אַפּ), C־ביבליאָטעק און כעדער, ליצענצן, באַמערקונגען פֿון דריטע זײַטן |
| `osatura-macos-arm64.tar.gz` | `osatura`, `osatura-studio` (בלויז Apple silicon), C־ביבליאָטעק און כעדער, ליצענצן, באַמערקונגען |
| `osatura-linux-x86_64.tar.gz` | `osatura`, C־ביבליאָטעק און כעדער, ליצענצן, באַמערקונגען (קיין פֿענצטער־אַפּ: נוצט `osatura studio` און אַ בלעטערער); דאַרף glibc 2.35+ (Ubuntu 22.04+, Debian 12+, Fedora 36+) |
| `osatura-linux-x86_64-musl.tar.gz` | סטאַטישער `osatura` (musl libc, קיין סיסטעם־ביבליאָטעקן נישט נייטיק) פֿאַר עלטערע דיסטריבוציעס ווי RHEL/Rocky/Alma 8 און 9, Debian 10 און 11, Ubuntu 20.04; קיין C־ביבליאָטעק; בערך 5-50 % לאַנגזאַמער ווי דער glibc־בילד. **נישט אין alpha.4**: עס הייבט זיך אָן מיטן קומענדיקן ריליס |
| `osatura-web.tar.gz` | `osatura_wasm.wasm`, `osatura.js`, דעמאָ `index.html` (געלאָפֿן בלויז אין headless Chromium, זע [docs/WASM.md](docs/WASM.md)) |
| `SHA256SUMS.txt` | פֿאַרגלייכט יעדן אַראָפּלאָד דערמיט |
| `*.sigstore.json` | Sigstore־אונטערשריפֿט פֿון יעדער טעקע ([docs/VERIFY_DOWNLOADS.md](docs/VERIFY_DOWNLOADS.md)) |

* **Windows:** דאָפּל־קליקט `osatura.exe` כּדי צו שאַפֿן `Documents\OSATURA\first-rig.json` (דער גייענדיקער־מענטש־דעמאָ: קאָפּ מיט אויער, הענט מיט פֿינגער, פֿיס מיט פֿוס־פֿינגער) און עפֿענען די סטודיע אין אײַער בלעטערער, אָדער דאָפּל־קליקט `osatura-studio.exe` פֿאַר אַ אייגענעם פֿענצטער. ביידע פּראָגראַמען זענען נאָך נישט מיט Authenticode אונטערגעשריבן ([פּאָליטיק פֿון קאָד־אונטערשריפֿט](CODE_SIGNING_POLICY.md)): אין SmartScreen קלויבט אויס *More info* דערנאָך *Run anyway*. גאָרנישט ווערט אינסטאַלירט: כּדי אַראָפּצונעמען OSATURA לעשט אויס דעם סעקל און די טעקעס אין [docs/UNINSTALL.md](docs/UNINSTALL.md). זע [docs/GETTING_STARTED.md](docs/GETTING_STARTED.md).
* **macOS:** באַשטעטיקט די פּראָגראַם אין *System Settings > Privacy & Security* דעם ערשטן מאָל.
* **מקור־קאָד:** יעדער אַרכיוו נעמט דעם commit פֿון וועלכן ער איז געבויט; די AGPL־טיילן ווערן געגעבן מיט זייער מקור־קאָד־אָנבאָט (`osatura --version`, `/source`).

## פֿיטשערס לויט געביט

פּרטים און גענויע אָפּציעס: [docs/CLI_REFERENCE.md](docs/CLI_REFERENCE.md); וואָס איז טיילווײַז אָדער פֿעלט: [docs/LIMITATIONS.md](docs/LIMITATIONS.md).

* **צייכן־מאָדעל.** וועקטאָר־פּאַטס, פֿילונגען, שטריכן (שטריכלעכע, מיט ענדערלעכער ברײט), לינעאַרע און ראַדיאַלע גראַדיענטן, מאַסקעס, מישונג־מאָדוסן, ווירקונגען פּער שיכט (פֿאַרוואָלקענונג, שאָטן, טינט, פֿילונג), בילד־שיכטן מיט נעץ־דעפֿאָרמאַציע, פֿליסיקע מעטאַבאָלס, פּאָליגאָן־בולישע אָפּעראַציעס, דעטערמיניסטישע פּאַרטיקלען, מולטי־פּלאַן־קאַמערע מיט אָפּגעהיטענע שאָטן, טיפֿקייט פֿון פֿעלד.
* **ריגינג.** ביינער מיט פֿאָרווערטס־קינעמאַטיק; צוויי־בײן־, ווייכע, שטרעקבאַרע און FABRIK IK; גרענעצן, באַגרענעצונגען, פֿעדערן; סקינינג מיט וואָג־געצייג; lattice־, spine־, morph־, wobble־ און cage־דעפאָרמירער; נעץ־שפּור פֿון אַלפֿאַ; דעפֿאָרמירונג־פּיוואָטן און קלעפּ; דרײַווערס (גלײַטער, דזשויסטיקס, זעאונג־טויש); סקין־זעצן; אויטאָ־ריג פֿון שיכט־נעמען; אויג־אָפּשנייד; לייאַוט־קאָנטײנערס און סקראָל־געגנטן.
* **אַנימאַציע.** שליסלען מיט Bézier־/טרעפּ־/פֿעדער־/שפּרינג־איזינג, אויסדרוקן און געטריבענע קאַנאַלן, שאַלטער־שיכטן, takes און אַ שיכטיקער קליפּ־סטאַק, איבערקערן אין לופּ און אויפֿן אָרט, פֿוס־שלאָס, מאַגנעטן, פּאַט־נאָכפֿאָלגן, idle־ און overlap־גענעראַטאָרן, קייט־/האָר־/שטאָף־פֿיזיק, ליפּ־סינק פֿון אַודיאָ אָדער פֿון אַ טראַנסקריפּט, רייד־באַוווּסטע קאָפּ־באַוועגונג, BVH־רעטאַרגעטינג, לעבעדיקער אינפּוט (MIDI, מויז, גיימפּעד, וועבקאַמער־לאַנדמאַרקס וואָס איר גיט), אַודיאָ־שפּורן מיט אָפּשנייד, פֿייד און מישונג.
* **לויף־סבֿיבֿה.** סטעיט־מאַשינען מיט 1-D blend־ביימער, דאַטן־בינדונג, סקראָל־פֿיזיק, דעטאַל־שטאַפּל מיט אַ גרענעץ פֿון טעות, אַ Rhai־סקריפּט־סענדבאָקס, אַן אַגענט־ (MCP־) סערווער איבער פּאַטש־אָפּעראַציעס.
* **אויסגאַנג.** SVG, PNG, PNG־סיקוואַנצן און ספּרייט־בויגנס, GIF, APNG, MP4/WebM (דורך ffmpeg), אומאָפּהענגיקער HTML־פּלייער, Lottie און dotLottie, glTF 2.0 בינאַר, OpenEXR/16־ביט PNG, OCA; עקספּאָרט מיט גרייס־ציל (`export-fit`). אימפּאָרט: SVG, OpenRaster, Lottie, BVH, PNG/GIF/APNG־סיקוואַנצן.
* **קוואַליטעט־געצייג.** `check`, `lint`, סעמאַנטישער `diff`, פּאָזע־פֿאַזינג מיט היץ־מאַפּעס, אַנימאַציע־CI מיט פּערצעפּטועלן פֿאַרגלייך און גאָלדענע פֿריימס ([docs/CI.md](docs/CI.md)), ווערסיע־קאָנטראָל מיט סעמאַנטישער צונויפֿגיסונג (`vcs`), זיכערהייט־קאָנטראָלעס פֿאַר בליצן און באַוועגונג.
* **סטודיע.** בלעטערער־רעדאַקטאָר וואָס דער CLI באַדינט: קאַנוואַס־גיזמאָס, צײַט־שטרײַף, דאָופּ־בויגן און גראַפֿיק־רעדאַקטאָר, אָוווערלייען, באַפֿעל־פּאַליטרע און קירצווערטער, צוריקרופֿן/איבערחזרן, פֿילבאַניצער־רעדאַקטירן אין אמתער צײַט מיט אַן אָפּציאָנעלן טאָוקען און אַ בלײַבנדיקן לאָג ([docs/STUDIO.md](docs/STUDIO.md)).
* **ביבליאָטעקן.** שטאַבילע Rust־פֿאַסאַד ([docs/API.md](docs/API.md)), C ABI ([docs/C_ABI.md](docs/C_ABI.md)), WebAssembly־מאָדול און JavaScript־אַרומהילונג (געבויט און געטעסטעט אונטער Node אין CI, געלאָפֿן בלויז אין headless Chromium; [docs/WASM.md](docs/WASM.md)), אָפּציאָנעלער wgpu־רענדערער.

## שנעלער אָנהייב

פֿאָדערונגען: אַ יונגע שטאַבילע Rust־toolchain (אָדער אַ פֿאַרטיקער אַרכיוו פֿון אָפּטייל [אַראָפּלאָדן](#download): איבערשפּרינגט די `cargo build`־שורה און נוצט דעם אויסגעפּאַקטן `osatura`). `ffmpeg` איז נייטיק בלויז פֿאַר MP4/WebM־עקספּאָרט און פֿאַר mp3/ogg־אַודיאָ; ער ווערט קיינמאָל נישט מיטגעשיקט. יעדער באַפֿעל אונטן איז געלאָפֿן פֿאַר דעם דאָזיקן README (debug־בילד, Linux). ריליס־בילדער (`cargo build --release`) זענען פֿיל שנעלער פֿאַר רענדערן און ווערן גענוצט אויף דער זעלבער אופֿן מיט `target/release`.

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

`voice.wav` איז יעדע מאָנאָ־ אָדער סטערעאָ־WAV־טעקע וואָס איר גיט. די סטודיע הערט בלויז אויף `127.0.0.1` און לאָזט נישט אַרײַן בקשות פֿאַר אַנדערע האָסט־נעמען; כּדי עס צו טיילן, לייענט פֿריִער [docs/SECURITY.md](docs/SECURITY.md).

ניצט די ביבליאָטעקן:

```sh
cargo build -p osatura-capi                      # target/debug/libosatura_capi.so and .a
gcc -std=c99 -o smoke osatura-capi/tests/smoke.c -Ltarget/debug -losatura_capi
LD_LIBRARY_PATH=target/debug ./smoke demo.json    # abi 1, 48 frames, 320x240, rc=0, checksum=...
```

די Rust־פֿאַסאַד איז `osatura_core::prelude` ([docs/API.md](docs/API.md)); נאָך C־ און Python־ביישפּילן זענען אין [docs/C_ABI.md](docs/C_ABI.md).

טעסטס (בערך 14 מינוט אין אַ debug־בילד אויף אַ געמיינזאַמער מאַשין; זע [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md)):

```sh
cargo test --workspace
cargo test --doc -p osatura-core
cargo test -p osatura-cli --test spdx_audit
```

## סטרוקטור פֿון דער ריפּאָזיטאָריע

| פּאַט | אינהאַלט | ליצענץ |
|---|---|---|
| `osatura-core/` | מאָטאָר, פֿאָרמאַטן, געצייג, שטאַבילע פֿאַסאַד `api` | MPL-2.0 |
| `osatura-cli/` | די `osatura`־בינאַר, סטודיע־ און מיטארבעט־סערווער, end-to-end־ און רויך־טעסטס | AGPL-3.0-or-later |
| `osatura-gui/` | `osatura-studio`, די סטודיע אין אייגענעם פֿענצטער (Windows און macOS; אַ שטאָפּער אויף Linux) | AGPL-3.0-or-later |
| `osatura-capi/` | C ABI (`osatura.h`, געמיינזאַמע און סטאַטישע ביבליאָטעק) | MPL-2.0 |
| `osatura-wasm/` | WebAssembly ABI, JavaScript־אַרומהילונג, דעמאָ־בלאַט (געבויט אין CI) | MPL-2.0 |
| `osatura-gpu/` | אָפּציאָנעלער wgpu־רענדערער (נישט קיין פֿאָרמעסדיקער מיטגליד) | MPL-2.0 |
| `docs/` | דאָקומענטאַציע (CC-BY-4.0) און דזשענערירטע טעקעס פֿון דריטע זײַטן | CC-BY-4.0 |
| `.github/workflows/` | CI (`ci.yml`) און ריליס־בילדן (`release.yml`) | MPL-2.0 |
| `scripts/` | `e2e.sh`, `licence-audit.sh` | MPL-2.0 |
| `LICENSES/`, `REUSE.toml`, `deny.toml` | ליצענץ־טעקסטן, ליצענץ־מעטאַדאַטן, אָפּהענגיקייט־פּאָליטיק | - |
| `ROADMAP.md`, `FEATURES.md`, `CLEANROOM.md`, `LICENSING.md`, `TRADEMARK.md`, `CONTRIBUTING.md`, `CHANGELOG.md` | פּראָיעקט־דאָקומענטן | CC-BY-4.0 |

## דאָקומענטאַציע־מאַפּע

הייבט אָן ביי [docs/INDEX.md](docs/INDEX.md) (אַלע דאָקומענטן, ליינער־גרופּעס, לייען־וועגן).

| בלאַט | פֿאַר |
|---|---|
| [docs/GETTING_STARTED.md](docs/GETTING_STARTED.md) | ערשטער פּראָיעקט, רענדערן, עקספּאָרט |
| [docs/CLI_REFERENCE.md](docs/CLI_REFERENCE.md) | יעדער באַפֿעל און אָפּציע |
| [docs/STUDIO.md](docs/STUDIO.md) | דער בלעטערער־רעדאַקטאָר |
| [docs/RIGGING_GUIDE.md](docs/RIGGING_GUIDE.md) | בויען ריגס |
| [docs/ANIMATION_GUIDE.md](docs/ANIMATION_GUIDE.md) | אַנימירן, קליפּס, פֿיזיק, אַודיאָ |
| [docs/PROJECT_FORMAT.md](docs/PROJECT_FORMAT.md) | דער JSON־פּראָיעקט־פֿאָרמאַט |
| [docs/EXPORT_FORMATS.md](docs/EXPORT_FORMATS.md) | וואָס יעדער פֿאָרמאַט טראָגט און וואָס ער לאָזט פֿאַלן |
| [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) | פּלאַן און מאָדולן |
| [docs/GLOSSARY.md](docs/GLOSSARY.md) | טערמינען |
| [docs/FAQ.md](docs/FAQ.md) | אָפֿטע פֿראַגעס |
| [docs/API.md](docs/API.md) | Rust־פֿאַסאַד 1.4 |
| [docs/C_ABI.md](docs/C_ABI.md) | C־אינטערפֿייס |
| [docs/WASM.md](docs/WASM.md) | WebAssembly (געבויט אין CI, געלאָפֿן בלויז אין headless Chromium) |
| [docs/CI.md](docs/CI.md) | אַנימאַציע־CI |
| [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md) | בויען, טעסטן, קאָנווענציעס, ריליס |
| [docs/SECURITY.md](docs/SECURITY.md) | סכּנה־מאָדעל און פֿאַרשטאַרקונג |
| [CODE_SIGNING_POLICY.md](CODE_SIGNING_POLICY.md) · [PRIVACY.md](PRIVACY.md) · [docs/UNINSTALL.md](docs/UNINSTALL.md) | פּאָליטיק פֿון קאָד־אונטערשריפֿט, פּריוואַטקייט, אַראָפּנעמען |
| [docs/LIMITATIONS.md](docs/LIMITATIONS.md) | באַקאַנטע באַגרענעצונגען |
| [docs/PATENT_NOTES.md](docs/PATENT_NOTES.md), [docs/THIRD_PARTY.md](docs/THIRD_PARTY.md), [docs/THIRD_PARTY_NOTICES.md](docs/THIRD_PARTY_NOTICES.md) | פּאַטענטן, ליצענצן פֿון אָפּהענגיקייטן |
| [CHANGELOG.md](CHANGELOG.md), [ROADMAP.md](ROADMAP.md), [FEATURES.md](FEATURES.md) | געשיכטע, פּלאַן און דעטאַלירטער סטאַטוס, פֿיטשער־מאַטריץ |
| [CLEANROOM.md](CLEANROOM.md), [LICENSING.md](LICENSING.md), [TRADEMARK.md](TRADEMARK.md), [CONTRIBUTING.md](CONTRIBUTING.md) | אָפּשטאַמונג, ליצענצן, נאָמען־פּאָליטיק, בײַשטײַער־כּללים |

## ליצענץ־איבערבליק

* **MPL-2.0** פֿאַר די ביבליאָטעקן `osatura-core`, `osatura-capi`, `osatura-wasm`, `osatura-gpu` און פֿאַר `scripts/`: איר מעגט זיי פֿאַרבינדן אין אײַער אייגענער פּראָגראַם, אָפֿענער אָדער פֿאַרמאַכטער; ענדערונגען צו יענע טעקעס מוזן פּובליקירט ווערן אונטער דער MPL.
* **AGPL-3.0-or-later** פֿאַר `osatura-cli` (די באַפֿעל־שורה און די סטודיע) און `osatura-gui` (דער פֿענצטער אַרום איר). אויב איר ענדערט עס און לאָזט אַנדערע דערמיט ווירקן איבערן נעץ, פֿאָדערט אָפּטייל 13 אַז איר זאָלט זיי אָפֿערירן אײַער מקור־קאָד: `osatura studio --source-url URL` פּובליקירט וווּ ער געפֿינט זיך; `/source` און `osatura --version` טראָגן דעם אָנבאָט.
* **CC-BY-4.0** פֿאַר דאָקומענטאַציע און סינטעטישע רעסורסן (אײַנגערעכנט דעם סינטעטישן פּנים־דערקענונג־מאָדעל).
* **אײַערע פּראָיעקטן און רענדערס בלײַבן אייערע.**
* דער נאָמען און דאָס לאָגאָ זענען נישט געדעקט דורך די דאָזיקע ליצענצן ([TRADEMARK.md](TRADEMARK.md)). דער פּאַטענט־סטאַטוס איז נישט אָפּגעשאַצט ([docs/PATENT_NOTES.md](docs/PATENT_NOTES.md)). אַ קאָמערציעלע אָדער דאָפּלטע ליצענץ פֿאַר בײַגעשטײַערטן קאָד איז נישט מעגלעך אָן אַ בײַשטײַערער־ליצענץ־העסקעם, און אַזאַ עקזיסטירט נישט.
* קרייטס פֿון דריטע זײַטן: 363 אין דער אינוואַנטאַר פֿון 24סטן אָקט 2026 (אַלע פּלאַטפֿאָרמעס און צילן צוזאַמען, וואָס שליסט אײַן די קרייטס פֿון דער פֿענצטער־אַפּ בלויז פֿאַר Windows / macOS / Linux; אַ געגעבענע בינאַר האַלט אַ טייל־מנגה), אַלע דערלויבנדיקע חוץ זעקס קרייטס מיט שוואַכן קאָפּיליפֿט MPL-2.0: `smartstring` הינטער דער אָפּציאָנעלער פֿיטשער `scripting`, און פֿינף (`cssparser`, `cssparser-macros`, `dtoa-short`, `selectors`, `option-ext`) וואָס בלויז די פֿענצטער־אַפּ `osatura-gui` קען אַרײַנציִען ([docs/THIRD_PARTY.md](docs/THIRD_PARTY.md)). ffmpeg ווערט קיינמאָל נישט מיטגעשיקט.

זע [COPYRIGHT](COPYRIGHT), [LICENSES/](LICENSES/) און [LICENSING.md](LICENSING.md). גאָרנישט פֿון דעם איז אַן אַדוואָקאַטישער עצה; אַן אַדוואָקאַטן־איבערקוק איז נאָך אויסשטייענדיק.

## בײַשטײַערן

בײַשטײַערונגען זענען וויללקומען אונטער דער ליצענץ פֿון דעם טייל וואָס זיי ענדערן. לייענט [CONTRIBUTING.md](CONTRIBUTING.md) (יעדער commit דאַרף אַ `Signed-off-by`־שורה, DCO 1.1), [CLEANROOM.md](CLEANROOM.md) (אימפּלעמענטירט בלויז פֿון עפֿנטלעכע מקורים; קאָפּירט נישט פֿון פּראָפּריעטאַרן אָדער ניט־קאָמפּאַטיבל ליצענצירטן קאָד) און [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md) (קאָנווענציעס, טשעק־ליסטע פֿאַר אַ נײַעם מאָדול, טעסטס). גוטע ערשטע בײַשטײַערונגען: אַ פֿאַרריכטונג פֿון [docs/LIMITATIONS.md](docs/LIMITATIONS.md), אַן אמתער לויף פֿון דער WebAssembly־טשעק־ליסטע, אַן אמתער דעסקטאַפּ־טעסט פֿון די Windows / macOS־עקסעקוטאַבלס, אַ בענטשמאַרק אויף אַן אמתן GPU.

זיכערהייט־פּראָבלעמען: עפֿנט נישט קיין עפֿנטלעכן issue; פֿאָלגט [docs/SECURITY.md](docs/SECURITY.md) אָפּטייל 10.

## שטיצע

OSATURA ווערט אַנטוויקלט דורך Alexandru-Ionuț Chiuță (Alexio). אויב עס איז אײַך נוציק, קענט איר שטיצן די אַרבעט:

* Buy Me a Coffee: <https://buymeacoffee.com/echo.of.the.strings>
* Patreon: <https://patreon.com/c/alexio_tf>

קאָנטאַקט פֿונעם אונטערהאַלטער (אויך געדרוקט דורך `osatura --version`): alexio@trom.tf.

## דאַנקבאַרקייטן

* די מחברים פֿון די עפֿנטלעכע אַרבעטן און לערנביכער וואָס די אַלגאָריטמען פֿאָלגן, געהייסן לויט מאָדול אין [CLEANROOM.md](CLEANROOM.md) (Bézier־ און ספּליין־מאַטעמאַטיק, פֿאַרקערטע קינעמאַטיק, לינעאַרער בלענד־סקינינג, מיטל־ווערט־קאָאָרדינאַטן, קורוון־אָנפּאַסונג און אַנדערע).
* די אָפֿענע ספּעציפֿיקאַציעס וואָס OSATURA לייענט און שרײַבט: SVG, OpenRaster, OCA, Lottie/dotLottie, glTF, APNG, WebM, OpenEXR, BVH, PNG, GIF.
* די Rust־קרייטס אויף וועלכע עס בויט, אויפֿגעצײלט מיט זייערע ליצענצן אין [docs/THIRD_PARTY.md](docs/THIRD_PARTY.md), בפֿרט `tiny-skia`, `serde`, `png`, `zip`, `rhai` און `wgpu`.
* אַלע וואָס שטיצן דעם פּראָיעקט דורך די לינקס אויבן.
