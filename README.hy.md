<!-- SPDX-License-Identifier: CC-BY-4.0 -->
<!-- Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio) -->
# OSATURA

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · **Հայերեն** · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

**Languages:** [English](https://github.com/chiuta/osatura/blob/main/README.md) · [Română](https://github.com/chiuta/osatura/blob/main/README.ro.md) · [Français](https://github.com/chiuta/osatura/blob/main/README.fr.md) · [Italiano](https://github.com/chiuta/osatura/blob/main/README.it.md) · [Español](https://github.com/chiuta/osatura/blob/main/README.es.md) · [Português](https://github.com/chiuta/osatura/blob/main/README.pt.md) · [Deutsch](https://github.com/chiuta/osatura/blob/main/README.de.md) · [Magyar](https://github.com/chiuta/osatura/blob/main/README.hu.md)

**2D վեկտորային ռիգինգի և անիմացիայի շարժիչ Rust-ով. ոսկորներ, IK, սկինինգ, դեֆորմատորներ, վիճակների մեքենայով գործարկման միջավայր, հրամանային տողի գործիքակազմ, զննարկչային ստուդիա և ներդրվող գրադարաններ՝ մեկ workspace-ում։**

![Կողքից երևացող կերպար՝ գլխով, ականջով, պոչով, իրանով, մատներով ձեռքերով, ոտքերով և ոտնաթաթերով, որը քայլում է տեղում՝ իր տակով անցնող գետնի վրա. ներկառուցված դեմո նախագծի վրա osatura export հրամանի իրական արդյունքը](docs/img/walk.gif)

*Ինչ է ստեղծում. ներկառուցված քայլող մարդը, արտահանված `osatura demo-person` և `osatura export` հրամաններով (ամբողջ նախագիծը մեկ JSON ֆայլ է)։ Փորձեք երկու րոպեում՝ [docs/GETTING_STARTED.md](docs/GETTING_STARTED.md)։*

**[Կոդի ստորագրման քաղաքականություն](CODE_SIGNING_POLICY.md)** · [Գաղտնիություն](PRIVACY.md) · [Ներբեռնում](#download)

## Ամփոփում և փիլիսոփայություն

OSATURA-ն թույլ է տալիս վեկտորային ձևերից և պատկերներից կառուցել կերպար կամ տեսարան, այն ապահովել ոսկորներով և սահմանափակումներով (constraints), անիմացնել բանալիներով, կլիպերով և ֆիզիկայով, ապա արտահանել որպես GIF, տեսանյութ, Lottie, glTF, ինքնաբավ HTML նվագարկիչ կամ ինտերակտիվ runtime։ Այն կազմված է փոքր, դետերմինիստական մասերից. նույն նախագիծը և նույն seed-ը տալիս են նույն պիքսելները, յուրաքանչյուր գործիք կարդում և գրում է փաստաթղթավորված JSON նախագիծ, և յուրաքանչյուր հրաման աշխատում է տերմինալից, ուստի անիմացիան կարելի է սկրիպտավորել, վերանայել, համեմատել (diff) և թեստավորել ինչպես սկզբնական կոդը։

Նախագիծը ձևավորող սկզբունքները.

* **Անկախ իրականացում։** Գրված է հանրային բնութագրերի, հոդվածների և դասագրքային մաթեմատիկայի հիման վրա։ Մրցակիցների հնարավորությունների ցանկերը դիտարկվել են միայն *շրջանակը* որոշելու համար. երրորդ կողմի ոչ մի սկզբնական կոդ չի պատճենվել, և նախագիծը չի կարդում ու չի գրում որևէ սեփականատիրական ձևաչափ։ Սա խիստ clean-room գործընթաց չէ (տե՛ս [CLEANROOM.md](CLEANROOM.md)՝ ներառյալ հետազոտության բացահայտումը), և այն կապված չէ Moho-ի կամ որևէ այլ առևտրային արտադրանքի հետ, ածանցյալ չէ դրանցից և համատեղելի չէ դրանց հետ։ Կոդը մեծ մասամբ գրվել է արհեստական բանականության մոդելի օգնությամբ։
* **Ազնիվ կարգավիճակ։** Յուրաքանչյուր հնարավորություն նկարագրված է այն բանի հետ մեկտեղ, ինչ այն *չի* անում ([docs/LIMITATIONS.md](docs/LIMITATIONS.md), [ROADMAP.md](ROADMAP.md) բաժին 9)։
* **Լռելյայն անվտանգ։** Մուտքագրման վրա panic-ներ չկան, վերջավոր արժեքների ստուգումներ, ռեսուրսների սահմաններ, ատոմար գրառումներ, ակտիվների ուղիները սահմանափակված են նախագծի թղթապանակով ([docs/SECURITY.md](docs/SECURITY.md))։
* **Նախ բաց ձևաչափեր։** OpenRaster, OCA, SVG, Lottie, glTF, APNG, WebM, EXR. դիտավորյալ սեփականատիրական ֆայլային ձևաչափեր չկան։
* **Փոքր կախվածությունների հետք**՝ լիցենզիայի քաղաքականությամբ, որը ստուգվում է թեստերով և `cargo deny`-ով։

## Կարգավիճակ

*Անվանումը. նախագիծը մինչև 2026 թ. հոկտեմբերի 24-ը կոչվում էր ARMATURA և վերանվանվել է OSATURA ապրանքանիշերի որոնումից հետո ([docs/LIMITATIONS.md](docs/LIMITATIONS.md) L-78)։ Պահոցը և կայքի հասցեն նույնպես վերանվանվել են (պահոցի հին հղումները վերահղվում են)։*

> **Ալֆա։ Վերջին հրապարակված նախնական թողարկումը՝ `v0.1.0-alpha.5`։** Windows x86-64, macOS arm64 և Linux x86-64 կատարվող ֆայլերը և WebAssembly մոդուլը կառուցվում են GitHub Actions-ով և կցվում են նախնական թողարկման *սևագրին* (draft) <https://github.com/chiuta/osatura/releases> հասցեում (սևագիրը տեսանելի է միայն սեփականատիրոջը, մինչև ձեռքով հրապարակվի)։ Բոլոր crate-երը դեռ ունեն `0.1.0` տարբերակը. «v0.5 / v0.6 / v0.7»-ը պատմության մեջ *հնարավորությունների մակարդակներ* են, ոչ թե թողարկման համարներ ([CHANGELOG.md](CHANGELOG.md))։
>
> | Ստուգված | Չստուգված |
> |---|---|
> | **Տեղային (Linux x86-64, 2026 թ. հոկտեմբերի 24).** `cargo test --workspace --exclude osatura-gpu --exclude osatura-gui` հրամանի 1343 թեստը և 19 doc-թեստը անցնում են (GPU crate-ը պահանջում է ադապտեր, իսկ պատուհանային crate-ը՝ աշխատասեղան. մինչ այդ GPU crate-ով հաշվարկը 1368 էր)։ **GitHub Actions-ում (2026 թ. հոկտեմբերի 24, toolchain 1.97.0).** թեստերի փաթեթը և `clippy -D warnings`-ը անցնում են Linux-ում, macOS-ում (arm64) և Windows-ում. `cargo deny`-ը և `reuse lint`-ը անցնում են. WebAssembly մոդուլը կառուցվում է `wasm32-unknown-unknown`-ի համար, և wrapper-ի թեստն անցնում է իրական մոդուլի վրա Node 20-ի ներքո. թողարկման երկուական ֆայլերն անցնում են smoke թեստը (`--version`, `demo`, `check`, `render`), և `osatura-studio --selftest`-ը աշխատում է Windows-ում և macOS-ում։ Ստուդիայի հինգ smoke թեստերը headless Chromium-ում տեղականորեն անցնում են (CI-ը դրանք չի գործարկում). CLI-ն, Rust-ի ֆասադը և C ABI-ը (նաև ASan/UBSan-ի ներքո) գործարկվել են փաստաթղթերի օրինակներով | **Ոչ մի մարդ չի օգտագործել կատարվող ֆայլերը իրական Windows կամ macOS աշխատասեղանի վրա**. Windows-ի կրկնակի սեղմումով գործարկիչը և `osatura-studio` պատուհանային հավելվածը (WebView2 / WKWebView) CI-ում միայն կոմպիլյացվել և ինքնաթեստավորվել են. երկուական ֆայլերը **ստորագրված չեն կոդով** (SmartScreen «Անհայտ հրատարակիչ», macOS Gatekeeper). Linux-ի երկուական ֆայլը կառուցվել է միայն Ubuntu runner-ի վրա. **WebAssembly մոդուլը գործարկվել է միայն headless Chromium-ում** (Firefox-ը և Safari-ն չեն փորձարկվել. մոտ 73 ms՝ 640x480 կադրի համար առանց GPU-ի). ստուդիան երբեք չի օգտագործվել մարդու կողմից արտադրության մեջ, ոչ էլ Chromium-ից տարբեր զննարկչում. երբեք չի օգտագործվել իրական GPU (միայն ծրագրային ադապտեր), վեբ-տեսախցիկ, լուսանկար կամ շարժման գրառման (motion capture) ֆայլ. անվտանգության աուդիտ, իրավաբանի վերանայում կամ արտոնագրային որոնում չի եղել |
>
> Նախքան որևէ բանի վրա հենվելը կարդացեք [docs/LIMITATIONS.md](docs/LIMITATIONS.md) (78 համարակալված սահմանափակում՝ ծանրության աստիճանով և լուծման եղանակով)։

## Կենդանի դեմո և անիմացիայի օրինակներ

* **Կենդանի դեմո (զննարկչում, հոսթինգով). նախատեսված է։** Այսօր հոսթինգով դեմո չկա, և չկա վեբ հասցե, որը կարելի լինի նշել։ Մինչ այդ կարող եք ստուդիան փորձել տեղականորեն (`osatura studio demo.json --port 8080`, տե՛ս Արագ մեկնարկ) կամ, երբ թողարկում լինի, `osatura-web.tar.gz` արխիվով. WebAssembly-ի դեմո էջը մինչ այժմ բեռնվել է միայն headless Chromium-ում առանց `.wasm` ֆայլի ([docs/WASM.md](docs/WASM.md)), ուստի մի սպասեք զննարկչում ստուգված վիզուալացման։
* **Անիմացիայի օրինակներ, որոնք առկա են այս պահոցում** (ստուգված ֆայլերի ցանկում, այս վերանայման ժամանակ կրկին չվիզուալացված).
  * [`docs/img/walk.gif`](docs/img/walk.gif). ներկառուցված քայլող մարդը, `osatura export`-ի իրական արդյունքը (այս էջի վերևի պատկերը). [`docs/img/walk-cycle.png`](docs/img/walk-cycle.png). նույն ցիկլը՝ որպես թերթ։
  * [`docs/examples/pip.svg`](docs/examples/pip.svg) և [`docs/examples/pip-rig.rhai`](docs/examples/pip-rig.rhai). նկար և սկրիպտ, որը ռիգավորում է այն և տալիս քայլքի ցիկլ, օգտագործված քայլ առ քայլ [docs/TUTORIAL_SVG.md](docs/TUTORIAL_SVG.md)-ում (արդյունքը՝ [`docs/img/tutorial-svg-walk.png`](docs/img/tutorial-svg-walk.png))։
  * `osatura demo` (ռիգի դեմո, 48 կադր) և `osatura demo-fx` (հեղուկ, բուլյան գործողություններ, մասնիկներ) ստեղծում են նախագծի ֆայլեր, որոնք կարող եք ինքներդ վիզուալացնել և արտահանել։
  * Ավելի շատ անիմացիոն օրինակներ. դեռ չեն ավելացվել (նախատեսված է)։

## Հասունություն. որտեղից սկսել

OSATURA-ն ունի շատ ավելի հնարավորություններ, քան մեկ մարդ կարող է ստուգել։ Այս աղյուսակը ցույց է տալիս, թե որտեղ է հեղինակն ուժերը ուղղում նախ։ **Սա մտադրություն է, ոչ թե որակի երաշխիք. հեղինակից բացի ոչ մի անիմատոր դեռ դրանցից ոչինչ չի օգտագործել** ([docs/LIMITATIONS.md](docs/LIMITATIONS.md))։

| Մակարդակ | Ինչ | Ինչ է նշանակում |
|---|---|---|
| Միջուկ | Նախագծի ձևաչափ, ոսկորներ, IK, սկինինգ, բանալիներ և easing, վիզուալացում, արտահանում GIF, PNG, SVG, Lottie և HTML ձևաչափերով, `osatura` հրամանային տողը, ստուդիայի հիմունքները | Շտկվում է առաջինը, ծածկված է ամենաշատ թեստերով, սկսեք այստեղից ([ձեռնարկ](docs/TUTORIAL_SVG.md)) |
| Աջակցվող | Դեֆորմատորներ, ֆիզիկա, վիճակների մեքենաներ, SVG և OpenRaster ներմուծում, C գրադարանը, WebAssembly մոդուլը | Աշխատում է թեստերում. ավելի քիչ աչքեր են նայել դրան |
| Փորձարարական | Mocap retargeting, շուրթերի համաժամեցում (lip-sync) և խոսք, դեմքի հայտնաբերում, կենդանի մուտք, համագործակցություն, տարբերակների կառավարում, չափի թիրախով արտահանում, մանրամասնության մակարդակ, GPU վիզուալացում | Սպասեք կոպտություններին և փոփոխություններին. դեռ մի հենվեք դրա վրա |

## Ներբեռնում

Պատրաստի արխիվները՝ երբ սեփականատերը հրապարակի թողարկման սևագիրը, գտնվում են նախագծի [Releases էջում](https://github.com/chiuta/osatura/releases)։ **[Կոդի ստորագրման քաղաքականություն](CODE_SIGNING_POLICY.md)** · [Գաղտնիություն](PRIVACY.md) (ծրագրերը ցանցով ոչինչ չեն ուղարկում, եթե դուք չխնդրեք) · [Ապատեղադրում](docs/UNINSTALL.md) · [Ներբեռնման ստուգում](docs/VERIFY_DOWNLOADS.md)

| Արխիվ | Պարունակություն |
|---|---|
| `osatura-windows-x86_64.zip` | `osatura.exe` (հրամանային տող + ստուդիայի սերվեր), `osatura-studio.exe` (պատուհանային հավելված), C գրադարան և header, լիցենզիաներ, երրորդ կողմի ծանուցումներ |
| `osatura-macos-arm64.tar.gz` | `osatura`, `osatura-studio` (միայն Apple silicon), C գրադարան և header, լիցենզիաներ, ծանուցումներ |
| `osatura-linux-x86_64.tar.gz` | `osatura`, C գրադարան և header, լիցենզիաներ, ծանուցումներ (առանց պատուհանային հավելվածի. օգտագործեք `osatura studio` և զննարկիչ). պահանջում է glibc 2.35+ (Ubuntu 22.04+, Debian 12+, Fedora 36+) |
| `osatura-linux-x86_64-musl.tar.gz` | ստատիկ `osatura` (musl libc, համակարգային գրադարաններ պետք չեն) ավելի հին բաշխումների համար, ինչպիսիք են RHEL/Rocky/Alma 8 և 9, Debian 10 և 11, Ubuntu 20.04. առանց C գրադարանի. մոտ 5-50 % ավելի դանդաղ, քան glibc տարբերակը։ **alpha.4-ում չկա**. սկսվում է հաջորդ թողարկմամբ |
| `osatura-web.tar.gz` | `osatura_wasm.wasm`, `osatura.js`, դեմո `index.html` (գործարկված է միայն headless Chromium-ում, տե՛ս [docs/WASM.md](docs/WASM.md)) |
| `SHA256SUMS.txt` | ստուգեք յուրաքանչյուր ներբեռնում դրա դեմ |
| `*.sigstore.json` | յուրաքանչյուր ֆայլի Sigstore ստորագրություն ([docs/VERIFY_DOWNLOADS.md](docs/VERIFY_DOWNLOADS.md)) |

* **Windows.** կրկնակի սեղմեք `osatura.exe`՝ `Documents\OSATURA\first-rig.json` ստեղծելու համար (քայլող մարդու դեմո. գլուխ ականջով, ձեռքեր մատներով, ոտքեր ոտնամատներով) և ստուդիան զննարկչում բացելու համար, կամ կրկնակի սեղմեք `osatura-studio.exe`՝ սեփական պատուհան ստանալու համար։ Երկու ծրագրերը դեռ Authenticode-ով ստորագրված չեն ([Կոդի ստորագրման քաղաքականություն](CODE_SIGNING_POLICY.md)). SmartScreen-ում ընտրեք *Լրացուցիչ տեղեկություններ*, ապա *Այնուամենայնիվ գործարկել*։ Ոչինչ չի տեղադրվում. OSATURA-ն հեռացնելու համար ջնջեք թղթապանակը և [docs/UNINSTALL.md](docs/UNINSTALL.md)-ում նշված ֆայլերը։ Տե՛ս [docs/GETTING_STARTED.md](docs/GETTING_STARTED.md)։
* **macOS.** առաջին անգամ հաստատեք ծրագիրը *System Settings > Privacy & Security*-ում։
* **Սկզբնական կոդ.** յուրաքանչյուր արխիվ նշում է commit-ը, որից կառուցվել է. AGPL մասերը տրվում են իրենց սկզբնական կոդի առաջարկով (`osatura --version`, `/source`)։

## Հնարավորություններն ըստ ոլորտների

Մանրամասներ և ճշգրիտ տարբերակներ՝ [docs/CLI_REFERENCE.md](docs/CLI_REFERENCE.md). ինչն է մասնակի կամ բացակայում՝ [docs/LIMITATIONS.md](docs/LIMITATIONS.md)։

* **Գծագրման մոդել։** Վեկտորային ուղիներ, լցումներ, գծեր (կետագծեր, փոփոխական լայնությամբ), գծային և շառավղային գրադիենտներ, դիմակներ, խառնման ռեժիմներ, շերտի մակարդակով էֆեկտներ (մշուշում, ստվեր, երանգավորում, լցում), պատկերային շերտեր mesh warp-ով, հեղուկ metaballs, բազմանկյունների բուլյան գործողություններ, դետերմինիստական մասնիկներ, multiplane տեսախցիկ պահպանված կադրերով, դաշտի խորություն։
* **Ռիգինգ։** Ոսկորներ ուղիղ կինեմատիկայով. երկոսկրանի, փափուկ, ձգվող և FABRIK IK. սահմաններ, constraints, զսպանակներ. սկինինգ կշիռների գործիքներով. lattice, spine, morph, wobble և cage դեֆորմատորներ. mesh-ի հետագծում ալֆայից. warp-ի առանցքներ (pivots) և glue. վարիչներ (drivers՝ սահիկներ, ջոյսթիքներ, տեսքի փոխարկում). սկինի հավաքածուներ. auto-rig շերտերի անուններից. աչքերի կտրում (clipping). դասավորության կոնտեյներներ և ոլորման տիրույթներ։
* **Անիմացիա։** Բանալիներ Bézier/step/spring/bounce easing-ով, արտահայտություններ և վարվող ալիքներ, փոխարկիչ շերտեր, takes և շերտավոր կլիպերի կույտ, ցիկլի և տեղում անիմացիայի փոխարկում, ոտքի կողպում, մագնիսներ, ուղու հետևում, idle և overlap գեներատորներ, շղթայի/մազերի/կտորի ֆիզիկա, շուրթերի համաժամեցում ձայնից կամ տառադարձումից, խոսքին հարմարվող գլխի շարժում, BVH retargeting, կենդանի մուտք (MIDI, մկնիկ, gamepad, վեբ-տեսախցիկի landmark-ներ, որոնք դուք տրամադրում եք), ձայնային ուղիներ՝ կտրումով, մարումով և խառնումով։
* **Runtime։** Վիճակների մեքենաներ 1-D blend trees-ով, տվյալների կապակցում, ոլորման ֆիզիկա, մանրամասնության մակարդակ սխալի սահմանով, Rhai սկրիպտավորման sandbox, գործակալի (MCP) սերվեր patch գործողությունների վրա։
* **Արդյունք։** SVG, PNG, PNG հաջորդականություններ և sprite sheet-եր, GIF, APNG, MP4/WebM (ffmpeg-ի միջոցով), ինքնաբավ HTML նվագարկիչ, Lottie և dotLottie, glTF 2.0 բինար, OpenEXR/16-բիթանոց PNG, OCA. չափի թիրախով արտահանում (`export-fit`)։ Ներմուծում՝ SVG, OpenRaster, Lottie, BVH, PNG/GIF/APNG հաջորդականություններ։
* **Որակի գործիքներ։** `check`, `lint`, իմաստային `diff`, կեցվածքների fuzzing ջերմային քարտեզներով, անիմացիոն CI ընկալողական diff-ով և ոսկե կադրերով (golden frames) ([docs/CI.md](docs/CI.md)), տարբերակների կառավարում իմաստային merge-ով (`vcs`), թարթման և շարժման անվտանգության ստուգումներ։
* **Ստուդիա։** CLI-ով մատուցվող զննարկչային խմբագիր. կտավի gizmo-ներ, ժամանակագիծ, dope sheet և գրաֆիկի խմբագիր, վերադրումներ, հրամանների palette և դյուրանցումներ, undo/redo, իրական ժամանակում բազմաօգտատիրոջ խմբագրում՝ ըստ ցանկության token-ով և մշտական լոգով ([docs/STUDIO.md](docs/STUDIO.md))։
* **Գրադարաններ։** Կայուն Rust ֆասադ ([docs/API.md](docs/API.md)), C ABI ([docs/C_ABI.md](docs/C_ABI.md)), WebAssembly մոդուլ և JavaScript wrapper (կառուցվում և թեստավորվում է Node-ի ներքո CI-ում, գործարկված է միայն headless Chromium-ում. [docs/WASM.md](docs/WASM.md)), ըստ ցանկության wgpu renderer։

## Արագ մեկնարկ

Պահանջներ. Rust-ի վերջին կայուն toolchain (կամ պատրաստի արխիվ [Ներբեռնում](#download) բաժնից. բաց թողեք `cargo build` տողը և օգտագործեք բացված `osatura`-ն)։ `ffmpeg`-ը պետք է միայն MP4/WebM արտահանման և mp3/ogg ձայնի համար. այն երբեք չի ներառվում փաթեթում։ Ստորև բերված յուրաքանչյուր հրաման գործարկվել է այս README-ի համար (debug կառուցում, Linux)։ Release կառուցումները (`cargo build --release`) վիզուալացման համար շատ ավելի արագ են և օգտագործվում են նույն կերպ՝ `target/release`-ով։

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

`voice.wav`-ը ցանկացած մոնո կամ ստերեո WAV ֆայլ է, որը դուք տրամադրում եք։ Ստուդիան լսում է միայն `127.0.0.1`-ում և մերժում է այլ հոսթերի անունների հարցումները. այն կիսելու համար նախ կարդացեք [docs/SECURITY.md](docs/SECURITY.md)։

Գրադարանների օգտագործում.

```sh
cargo build -p osatura-capi                      # target/debug/libosatura_capi.so and .a
gcc -std=c99 -o smoke osatura-capi/tests/smoke.c -Ltarget/debug -losatura_capi
LD_LIBRARY_PATH=target/debug ./smoke demo.json    # abi 1, 48 frames, 320x240, rc=0, checksum=...
```

Rust ֆասադը `osatura_core::prelude`-ն է ([docs/API.md](docs/API.md)). C-ի և Python-ի ավելի շատ օրինակներ կան [docs/C_ABI.md](docs/C_ABI.md)-ում։

Թեստեր (մոտ 14 րոպե debug կառուցմամբ՝ ընդհանուր մեքենայի վրա. տե՛ս [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md))։

```sh
cargo test --workspace
cargo test --doc -p osatura-core
cargo test -p osatura-cli --test spdx_audit
```

## Պահոցի կառուցվածք

| Ուղի | Պարունակություն | Լիցենզիա |
|---|---|---|
| `osatura-core/` | շարժիչ, ձևաչափեր, գործիքներ, կայուն `api` ֆասադ | MPL-2.0 |
| `osatura-cli/` | `osatura` երկուական ֆայլը, ստուդիայի և համագործակցության սերվերը, end-to-end և smoke թեստեր | AGPL-3.0-or-later |
| `osatura-gui/` | `osatura-studio`, ստուդիան բնիկ պատուհանում (Windows և macOS. Linux-ում՝ stub) | AGPL-3.0-or-later |
| `osatura-capi/` | C ABI (`osatura.h`, ընդհանուր և ստատիկ գրադարան) | MPL-2.0 |
| `osatura-wasm/` | WebAssembly ABI, JavaScript wrapper, դեմո էջ (կառուցվում է CI-ում) | MPL-2.0 |
| `osatura-gpu/` | ըստ ցանկության wgpu renderer (լռելյայն անդամ չէ) | MPL-2.0 |
| `docs/` | փաստաթղթեր (CC-BY-4.0) և գեներացված երրորդ կողմի ֆայլեր | CC-BY-4.0 |
| `.github/workflows/` | CI (`ci.yml`) և թողարկման կառուցումներ (`release.yml`) | MPL-2.0 |
| `scripts/` | `e2e.sh`, `licence-audit.sh` | MPL-2.0 |
| `LICENSES/`, `REUSE.toml`, `deny.toml` | լիցենզիաների տեքստեր, լիցենզիայի մետատվյալներ, կախվածությունների քաղաքականություն | - |
| `ROADMAP.md`, `FEATURES.md`, `CLEANROOM.md`, `LICENSING.md`, `TRADEMARK.md`, `CONTRIBUTING.md`, `CHANGELOG.md` | նախագծի փաստաթղթեր | CC-BY-4.0 |

## Փաստաթղթերի քարտեզ

Սկսեք [docs/INDEX.md](docs/INDEX.md)-ից (բոլոր փաստաթղթերը, լսարանները, ընթերցման ուղիները)։

| Էջ | Ում համար |
|---|---|
| [docs/GETTING_STARTED.md](docs/GETTING_STARTED.md) | առաջին նախագիծ, վիզուալացում, արտահանում |
| [docs/CLI_REFERENCE.md](docs/CLI_REFERENCE.md) | յուրաքանչյուր հրաման և տարբերակ |
| [docs/STUDIO.md](docs/STUDIO.md) | զննարկչային խմբագիրը |
| [docs/RIGGING_GUIDE.md](docs/RIGGING_GUIDE.md) | ռիգերի կառուցում |
| [docs/ANIMATION_GUIDE.md](docs/ANIMATION_GUIDE.md) | անիմացիա, կլիպեր, ֆիզիկա, ձայն |
| [docs/PROJECT_FORMAT.md](docs/PROJECT_FORMAT.md) | JSON նախագծի ձևաչափը |
| [docs/EXPORT_FORMATS.md](docs/EXPORT_FORMATS.md) | ինչ է կրում և ինչ է կորցնում յուրաքանչյուր ձևաչափ |
| [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) | ձևավորում և մոդուլներ |
| [docs/GLOSSARY.md](docs/GLOSSARY.md) | եզրույթներ |
| [docs/FAQ.md](docs/FAQ.md) | հաճախ տրվող հարցեր |
| [docs/API.md](docs/API.md) | Rust ֆասադ 1.4 |
| [docs/C_ABI.md](docs/C_ABI.md) | C ինտերֆեյս |
| [docs/WASM.md](docs/WASM.md) | WebAssembly (կառուցվում է CI-ում, գործարկվում է միայն headless Chromium-ում) |
| [docs/CI.md](docs/CI.md) | անիմացիոն CI |
| [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md) | կառուցում, թեստեր, կոնվենցիաներ, թողարկում |
| [docs/SECURITY.md](docs/SECURITY.md) | սպառնալիքների մոդել և ամրապնդում |
| [CODE_SIGNING_POLICY.md](CODE_SIGNING_POLICY.md) · [PRIVACY.md](PRIVACY.md) · [docs/UNINSTALL.md](docs/UNINSTALL.md) | կոդի ստորագրման քաղաքականություն, գաղտնիություն, ապատեղադրում |
| [docs/LIMITATIONS.md](docs/LIMITATIONS.md) | հայտնի սահմանափակումներ |
| [docs/PATENT_NOTES.md](docs/PATENT_NOTES.md), [docs/THIRD_PARTY.md](docs/THIRD_PARTY.md), [docs/THIRD_PARTY_NOTICES.md](docs/THIRD_PARTY_NOTICES.md) | արտոնագրեր, կախվածությունների լիցենզիաներ |
| [CHANGELOG.md](CHANGELOG.md), [ROADMAP.md](ROADMAP.md), [FEATURES.md](FEATURES.md) | պատմություն, ծրագիր և մանրամասն կարգավիճակ, հնարավորությունների մատրից |
| [CLEANROOM.md](CLEANROOM.md), [LICENSING.md](LICENSING.md), [TRADEMARK.md](TRADEMARK.md), [CONTRIBUTING.md](CONTRIBUTING.md) | ծագում, լիցենզիաներ, անվան քաղաքականություն, ներդրման կանոններ |

## Լիցենզիաների ամփոփում

* **MPL-2.0**՝ `osatura-core`, `osatura-capi`, `osatura-wasm`, `osatura-gpu` գրադարանների և `scripts/`-ի համար. կարող եք դրանք կապակցել (link) ձեր սեփական ծրագրին՝ բաց կամ փակ. այդ ֆայլերի փոփոխությունները պետք է հրապարակվեն MPL-ի ներքո։
* **AGPL-3.0-or-later**՝ `osatura-cli` (հրամանային տող և ստուդիա) և `osatura-gui` (դրա շուրջ պատուհանը) համար։ Եթե փոփոխեք այն և թույլ տաք ուրիշներին ցանցով փոխազդել դրա հետ, 13-րդ բաժինը պահանջում է, որ նրանց առաջարկեք ձեր սկզբնական կոդը. `osatura studio --source-url URL`-ը հրապարակում է, թե որտեղ է այն. `/source`-ը և `osatura --version`-ը կրում են առաջարկը։
* **CC-BY-4.0**՝ փաստաթղթերի և սինթետիկ ակտիվների համար (ներառյալ սինթետիկ դեմքի հայտնաբերիչի մոդելը)։
* **Ձեր նախագծերը և վիզուալացված արդյունքները մնում են ձերը։**
* Անունը և լոգոն ընդգրկված չեն այս լիցենզիաներով ([TRADEMARK.md](TRADEMARK.md))։ Արտոնագրային կարգավիճակը չի գնահատվել ([docs/PATENT_NOTES.md](docs/PATENT_NOTES.md))։ Ներդրված կոդի համար առևտրային կամ երկակի լիցենզիա հնարավոր չէ առանց ներդրողի լիցենզիոն համաձայնագրի (contributor licence agreement), և այդպիսին գոյություն չունի։
* Երրորդ կողմի crate-եր. 363՝ 2026 թ. հոկտեմբերի 24-ի գույքագրման մեջ (բոլոր հարթակները և թիրախները միասին, ինչը ներառում է պատուհանային հավելվածի միայն Windows / macOS / Linux-ի crate-երը. տվյալ երկուական ֆայլը պարունակում է ենթաբազմություն), բոլորը թույլատրող (permissive), բացի վեց թույլ copyleft MPL-2.0 crate-երից. `smartstring`՝ ըստ ցանկության `scripting` հնարավորության հետևում, և հինգը (`cssparser`, `cssparser-macros`, `dtoa-short`, `selectors`, `option-ext`), որոնք կարող է ներքաշել միայն `osatura-gui` պատուհանային հավելվածը ([docs/THIRD_PARTY.md](docs/THIRD_PARTY.md))։ ffmpeg-ը երբեք չի ներառվում փաթեթում։

Տե՛ս [COPYRIGHT](COPYRIGHT), [LICENSES/](LICENSES/) և [LICENSING.md](LICENSING.md)։ Սրանից ոչինչ իրավաբանական խորհրդատվություն չէ. իրավաբանի վերանայումը դեռ սպասվում է։

## Ներդրում

Ներդրումները ողջունվում են այն մասի լիցենզիայի ներքո, որը փոփոխվում է։ Կարդացեք [CONTRIBUTING.md](CONTRIBUTING.md) (յուրաքանչյուր commit-ին պետք է `Signed-off-by` տող, DCO 1.1), [CLEANROOM.md](CLEANROOM.md) (իրականացրեք միայն հանրային աղբյուրներից. մի պատճենեք սեփականատիրական կամ անհամատեղելի լիցենզիայով կոդից) և [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md) (կոնվենցիաներ, նոր մոդուլի ստուգացանկ, թեստեր)։ Լավ առաջին ներդրումներ. շտկում [docs/LIMITATIONS.md](docs/LIMITATIONS.md)-ից, WebAssembly ստուգացանկի իրական կատարում, Windows / macOS կատարվող ֆայլերի թեստ իրական աշխատասեղանի վրա, իրական GPU-ի benchmark։

Անվտանգության խնդիրներ. մի բացեք հանրային issue. հետևեք [docs/SECURITY.md](docs/SECURITY.md) բաժին 10-ին։

## Աջակցություն

OSATURA-ն մշակում է Alexandru-Ionuț Chiuță-ն (Alexio)։ Եթե այն օգտակար է ձեզ, կարող եք աջակցել աշխատանքին.

* Buy Me a Coffee. <https://buymeacoffee.com/echo.of.the.strings>
* Patreon. <https://patreon.com/c/alexio_tf>

Պահպանողի (maintainer) կոնտակտը (տպվում է նաև `osatura --version`-ով). alexio@trom.tf։

## Երախտագիտություն

* Հանրային հոդվածների և դասագրքերի հեղինակներին, որոնց հետևում են ալգորիթմները, անվանված ըստ մոդուլի [CLEANROOM.md](CLEANROOM.md)-ում (Բեզիեի և սպլայնների մաթեմատիկա, հակադարձ կինեմատիկա, գծային blend skinning, միջին արժեքի կոորդինատներ (mean-value coordinates), կորերի մոտարկում և այլն)։
* Բաց բնութագրերին, որոնք OSATURA-ն կարդում և գրում է. SVG, OpenRaster, OCA, Lottie/dotLottie, glTF, APNG, WebM, OpenEXR, BVH, PNG, GIF։
* Rust crate-երին, որոնց վրա այն հիմնվում է, թվարկված իրենց լիցենզիաներով [docs/THIRD_PARTY.md](docs/THIRD_PARTY.md)-ում, մասնավորապես `tiny-skia`, `serde`, `png`, `zip`, `rhai` և `wgpu`։
* Բոլոր նրանց, ովքեր աջակցում են նախագծին վերը նշված հղումներով։
