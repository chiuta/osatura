<!-- SPDX-License-Identifier: CC-BY-4.0 -->
<!-- Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio) -->
# OSATURA

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · **Ελληνικά** · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

**Languages:** [English](https://github.com/chiuta/osatura/blob/main/README.md) · [Română](https://github.com/chiuta/osatura/blob/main/README.ro.md) · [Français](https://github.com/chiuta/osatura/blob/main/README.fr.md) · [Italiano](https://github.com/chiuta/osatura/blob/main/README.it.md) · [Español](https://github.com/chiuta/osatura/blob/main/README.es.md) · [Português](https://github.com/chiuta/osatura/blob/main/README.pt.md) · [Deutsch](https://github.com/chiuta/osatura/blob/main/README.de.md) · [Magyar](https://github.com/chiuta/osatura/blob/main/README.hu.md)

**Μια μηχανή 2D διανυσματικού rigging και animation σε Rust: οστά, IK, skinning, παραμορφωτές, χρόνος εκτέλεσης με μηχανή καταστάσεων, εργαλειοθήκη γραμμής εντολών, studio στον περιηγητή και ενσωματώσιμες βιβλιοθήκες, όλα σε έναν χώρο εργασίας.**

![Ένας χαρακτήρας σε πλάγια όψη με κεφάλι, αυτί, αλογοουρά, κορμό, χέρια με δάχτυλα, πόδια και πέλματα, που περπατά επί τόπου πάνω σε έδαφος που κυλά προς τα πίσω· η πραγματική έξοδος της εντολής osatura export στο ενσωματωμένο demo έργο](docs/img/walk.gif)

*Τι δημιουργεί: το ενσωματωμένο άτομο που περπατά, εξαγμένο με `osatura demo-person` και `osatura export` (ολόκληρο το έργο είναι ένα αρχείο JSON). Δοκιμάστε το σε δύο λεπτά: [docs/GETTING_STARTED.md](docs/GETTING_STARTED.md).*

**[Πολιτική υπογραφής κώδικα](CODE_SIGNING_POLICY.md)** · [Απόρρητο](PRIVACY.md) · [Λήψη](#download)

## Περίληψη και φιλοσοφία

Το OSATURA σάς επιτρέπει να χτίσετε έναν χαρακτήρα ή μια σκηνή από διανυσματικά σχήματα και εικόνες, να τα εξοπλίσετε με οστά και περιορισμούς, να τα κινήσετε με κλειδιά (keys), κλιπ και φυσική, και να τα εξαγάγετε ως GIF, βίντεο, Lottie, glTF, αυτόνομο HTML player ή διαδραστικό χρόνο εκτέλεσης. Αποτελείται από μικρά, ντετερμινιστικά κομμάτια: το ίδιο έργο και ο ίδιος σπόρος δίνουν τα ίδια pixel, κάθε εργαλείο διαβάζει και γράφει ένα τεκμηριωμένο έργο JSON, και κάθε εντολή λειτουργεί από τερματικό, ώστε το animation να μπορεί να γράφεται με σενάρια, να ελέγχεται, να συγκρίνεται και να δοκιμάζεται όπως ο πηγαίος κώδικας.

Αρχές που διαμορφώνουν το έργο:

* **Ανεξάρτητη υλοποίηση.** Γραμμένο από δημόσιες προδιαγραφές, δημοσιεύσεις και μαθηματικά εγχειριδίων. Οι λίστες δυνατοτήτων ανταγωνιστών συμβουλεύτηκαν μόνο για το *εύρος*· δεν αντιγράφηκε κώδικας τρίτων και το έργο ούτε διαβάζει ούτε γράφει κανένα κλειστό (proprietary) format. Δεν είναι αυστηρή διαδικασία «καθαρού δωματίου» (clean-room) (βλ. [CLEANROOM.md](CLEANROOM.md), μαζί με τη γνωστοποίηση της έρευνάς του) και δεν σχετίζεται με το Moho ή οποιοδήποτε άλλο εμπορικό προϊόν, ούτε προέρχεται από αυτό ή είναι συμβατό με αυτό. Ο κώδικας γράφτηκε σε μεγάλο βαθμό με μοντέλο AI.
* **Ειλικρινής κατάσταση.** Κάθε δυνατότητα περιγράφεται μαζί με όσα *δεν* κάνει ([docs/LIMITATIONS.md](docs/LIMITATIONS.md), [ROADMAP.md](ROADMAP.md) ενότητα 9).
* **Ασφαλές από προεπιλογή.** Χωρίς panic στην είσοδο, έλεγχοι πεπερασμένων τιμών, όρια πόρων, ατομικές εγγραφές, διαδρομές πόρων περιορισμένες στον φάκελο του έργου ([docs/SECURITY.md](docs/SECURITY.md)).
* **Πρώτα τα ανοικτά formats.** OpenRaster, OCA, SVG, Lottie, glTF, APNG, WebM, EXR· κατά σχεδιασμό δεν υπάρχουν κλειστά formats αρχείων.
* **Μικρό αποτύπωμα εξαρτήσεων** με πολιτική αδειών που ελέγχεται από δοκιμές και από το `cargo deny`.

## Κατάσταση

*Όνομα: το έργο ονομαζόταν ARMATURA μέχρι τις 24 Οκτ 2026 και μετονομάστηκε σε OSATURA μετά από αναζήτηση εμπορικών σημάτων ([docs/LIMITATIONS.md](docs/LIMITATIONS.md) L-78). Μετονομάστηκαν επίσης το αποθετήριο και η διεύθυνση του ιστότοπου (οι παλιοί σύνδεσμοι του αποθετηρίου ανακατευθύνονται).*

> **Alpha. Τελευταία δημοσιευμένη προ-κυκλοφορία: `v0.1.0-alpha.5`.** Τα εκτελέσιμα για Windows x86-64, macOS arm64 και Linux x86-64 και η μονάδα WebAssembly δημιουργούνται από το GitHub Actions και επισυνάπτονται σε μια *πρόχειρη* (draft) προ-κυκλοφορία στο <https://github.com/chiuta/osatura/releases> (μια πρόχειρη είναι ορατή μόνο στον ιδιοκτήτη μέχρι να δημοσιευτεί χειροκίνητα). Όλα τα crates είναι ακόμη στην έκδοση `0.1.0`· τα «v0.5 / v0.6 / v0.7» είναι *επίπεδα δυνατοτήτων* στο ιστορικό, όχι αριθμοί κυκλοφορίας ([CHANGELOG.md](CHANGELOG.md)).
>
> | Επαληθευμένο | Μη επαληθευμένο |
> |---|---|
> | **Τοπικά (Linux x86-64, 24 Οκτ 2026):** 1343 δοκιμές της εντολής `cargo test --workspace --exclude osatura-gpu --exclude osatura-gui` συν 19 doc-tests περνούν (το crate GPU χρειάζεται προσαρμογέα και το crate παραθύρου επιφάνεια εργασίας· πριν από αυτό ο αριθμός με το crate GPU ήταν 1368). **Στο GitHub Actions (24 Οκτ 2026, toolchain 1.97.0):** η σουίτα δοκιμών και το `clippy -D warnings` περνούν σε Linux, macOS (arm64) και Windows· τα `cargo deny` και `reuse lint` περνούν· η μονάδα WebAssembly χτίζεται για `wasm32-unknown-unknown` και η δοκιμή του περιτυλίγματος περνά απέναντι στην πραγματική μονάδα υπό Node 20· τα εκτελέσιμα κυκλοφορίας περνούν smoke test (`--version`, `demo`, `check`, `render`) και το `osatura-studio --selftest` τρέχει σε Windows και macOS. Πέντε smoke tests του studio σε headless Chromium περνούν τοπικά (το CI δεν τα τρέχει)· το CLI, η πρόσοψη Rust και το C ABI (και υπό ASan/UBSan) εκτελέστηκαν με τα παραδείγματα της τεκμηρίωσης | **Κανείς δεν έχει χρησιμοποιήσει τα εκτελέσιμα σε πραγματική επιφάνεια εργασίας Windows ή macOS**: ο εκκινητής με διπλό κλικ των Windows και η εφαρμογή παραθύρου `osatura-studio` (WebView2 / WKWebView) μόνο μεταγλωττίστηκαν και αυτοδοκιμάστηκαν στο CI· τα εκτελέσιμα **δεν είναι υπογεγραμμένα κώδικα** (SmartScreen «Άγνωστος εκδότης», macOS Gatekeeper)· το εκτελέσιμο Linux χτίστηκε μόνο σε runner Ubuntu· **η μονάδα WebAssembly εκτελέστηκε μόνο σε headless Chromium** (δεν δοκιμάστηκαν Firefox και Safari· περίπου 73 ms ανά καρέ 640x480 χωρίς GPU)· το studio δεν χρησιμοποιήθηκε ποτέ από άνθρωπο στην παραγωγή, ούτε σε περιηγητή εκτός του Chromium· δεν χρησιμοποιήθηκε ποτέ πραγματική GPU (μόνο λογισμικός προσαρμογέας), κάμερα web, φωτογραφία ή αρχείο λήψης κίνησης· δεν έχει γίνει έλεγχος ασφαλείας, νομική αναθεώρηση ούτε αναζήτηση ευρεσιτεχνιών |
>
> Διαβάστε το [docs/LIMITATIONS.md](docs/LIMITATIONS.md) (78 αριθμημένοι περιορισμοί με σοβαρότητα και εναλλακτική λύση) πριν στηριχτείτε σε οτιδήποτε.

## Ζωντανό demo και παραδείγματα animation

* **Ζωντανό demo (στον περιηγητή, φιλοξενούμενο): προγραμματισμένο.** Σήμερα δεν υπάρχει φιλοξενούμενο demo ούτε διεύθυνση ιστού να υποδείξουμε. Μέχρι τότε μπορείτε να δοκιμάσετε το studio τοπικά (`osatura studio demo.json --port 8080`, βλ. Γρήγορη εκκίνηση) ή, όταν υπάρξει κυκλοφορία, με το αρχείο `osatura-web.tar.gz`· η σελίδα demo του WebAssembly έχει μέχρι στιγμής φορτωθεί μόνο σε headless Chromium χωρίς το αρχείο `.wasm` ([docs/WASM.md](docs/WASM.md)), οπότε μην περιμένετε επαληθευμένη απόδοση στον περιηγητή.
* **Παραδείγματα animation που υπάρχουν σε αυτό το αποθετήριο** (ελέγχθηκαν στη λίστα αρχείων, δεν αποδόθηκαν ξανά σε αυτή την αναθεώρηση):
  * [`docs/img/walk.gif`](docs/img/walk.gif): το ενσωματωμένο άτομο που περπατά, πραγματική έξοδος του `osatura export` (η εικόνα στην κορυφή αυτής της σελίδας)· [`docs/img/walk-cycle.png`](docs/img/walk-cycle.png): ο ίδιος κύκλος ως φύλλο καρέ.
  * [`docs/examples/pip.svg`](docs/examples/pip.svg) και [`docs/examples/pip-rig.rhai`](docs/examples/pip-rig.rhai): ένα σχέδιο και το σενάριο που το εξοπλίζει με οστά και του δίνει κύκλο βαδίσματος, που χρησιμοποιούνται βήμα προς βήμα στο [docs/TUTORIAL_SVG.md](docs/TUTORIAL_SVG.md) (αποτέλεσμα: [`docs/img/tutorial-svg-walk.png`](docs/img/tutorial-svg-walk.png)).
  * Τα `osatura demo` (demo rig, 48 καρέ) και `osatura demo-fx` (υγρό, boolean πράξεις, σωματίδια) δημιουργούν αρχεία έργου που μπορείτε να αποδώσετε και να εξαγάγετε μόνοι σας.
  * Περισσότερα παραδείγματα animation: δεν έχουν προστεθεί ακόμη (προγραμματισμένα).

## Ωριμότητα: από πού να ξεκινήσετε

Το OSATURA έχει πολύ περισσότερες δυνατότητες από όσες μπορεί να επικυρώσει ένα άτομο. Αυτός ο πίνακας δείχνει πού επενδύει πρώτα την προσπάθεια ο συγγραφέας. **Είναι πρόθεση, όχι εγγύηση ποιότητας: κανένας animator εκτός του συγγραφέα δεν έχει χρησιμοποιήσει ακόμη τίποτα από αυτά** ([docs/LIMITATIONS.md](docs/LIMITATIONS.md)).

| Επίπεδο | Τι | Τι σημαίνει |
|---|---|---|
| Πυρήνας | Format έργου, οστά, IK, skinning, κλειδιά και easing, απόδοση, εξαγωγή σε GIF, PNG, SVG, Lottie και HTML, η γραμμή εντολών `osatura`, τα βασικά του studio | Διορθώνεται πρώτο, καλύπτεται από τις περισσότερες δοκιμές, ξεκινήστε εδώ ([οδηγός](docs/TUTORIAL_SVG.md)) |
| Υποστηριζόμενο | Παραμορφωτές, φυσική, μηχανές καταστάσεων, εισαγωγή SVG και OpenRaster, η βιβλιοθήκη C, η μονάδα WebAssembly | Λειτουργεί στις δοκιμές· λιγότερα μάτια το έχουν δει |
| Πειραματικό | Retargeting mocap, lip-sync και ομιλία, ανίχνευση προσώπου, ζωντανή είσοδος, συνεργασία, έλεγχος εκδόσεων, εξαγωγή με στόχο μεγέθους, επίπεδο λεπτομέρειας, απόδοση GPU | Περιμένετε ανωμαλίες και αλλαγές· μην χτίζετε ακόμη πάνω σε αυτό |

## Λήψη

Τα έτοιμα αρχεία, αφού ο ιδιοκτήτης δημοσιεύσει την πρόχειρη κυκλοφορία, βρίσκονται στη [σελίδα Releases](https://github.com/chiuta/osatura/releases) του έργου. **[Πολιτική υπογραφής κώδικα](CODE_SIGNING_POLICY.md)** · [Απόρρητο](PRIVACY.md) (τα προγράμματα δεν στέλνουν τίποτα μέσω δικτύου εκτός αν το ζητήσετε) · [Απεγκατάσταση](docs/UNINSTALL.md) · [Επαλήθευση λήψης](docs/VERIFY_DOWNLOADS.md)

| Αρχείο | Περιεχόμενο |
|---|---|
| `osatura-windows-x86_64.zip` | `osatura.exe` (γραμμή εντολών + διακομιστής studio), `osatura-studio.exe` (εφαρμογή παραθύρου), βιβλιοθήκη C και κεφαλίδα, άδειες, ειδοποιήσεις τρίτων |
| `osatura-macos-arm64.tar.gz` | `osatura`, `osatura-studio` (μόνο Apple silicon), βιβλιοθήκη C και κεφαλίδα, άδειες, ειδοποιήσεις |
| `osatura-linux-x86_64.tar.gz` | `osatura`, βιβλιοθήκη C και κεφαλίδα, άδειες, ειδοποιήσεις (χωρίς εφαρμογή παραθύρου: χρησιμοποιήστε `osatura studio` και έναν περιηγητή)· απαιτεί glibc 2.35+ (Ubuntu 22.04+, Debian 12+, Fedora 36+) |
| `osatura-linux-x86_64-musl.tar.gz` | στατικό `osatura` (musl libc, δεν χρειάζονται βιβλιοθήκες συστήματος) για παλαιότερες διανομές όπως RHEL/Rocky/Alma 8 και 9, Debian 10 και 11, Ubuntu 20.04· χωρίς βιβλιοθήκη C· περίπου 5-50 % πιο αργό από την έκδοση glibc. **Όχι στο alpha.4**: ξεκινά με την επόμενη κυκλοφορία |
| `osatura-web.tar.gz` | `osatura_wasm.wasm`, `osatura.js`, demo `index.html` (εκτελέστηκε μόνο σε headless Chromium, βλ. [docs/WASM.md](docs/WASM.md)) |
| `SHA256SUMS.txt` | ελέγξτε κάθε λήψη με βάση αυτό |
| `*.sigstore.json` | υπογραφή Sigstore κάθε αρχείου ([docs/VERIFY_DOWNLOADS.md](docs/VERIFY_DOWNLOADS.md)) |

* **Windows:** κάντε διπλό κλικ στο `osatura.exe` για να δημιουργηθεί το `Documents\OSATURA\first-rig.json` (το demo του ατόμου που περπατά: κεφάλι με αυτί, χέρια με δάχτυλα, πόδια με δάχτυλα ποδιών) και να ανοίξει το studio στον περιηγητή σας, ή κάντε διπλό κλικ στο `osatura-studio.exe` για ξεχωριστό παράθυρο. Και τα δύο προγράμματα δεν είναι ακόμη υπογεγραμμένα με Authenticode ([Πολιτική υπογραφής κώδικα](CODE_SIGNING_POLICY.md)): στο SmartScreen επιλέξτε *More info* και μετά *Run anyway*. Δεν εγκαθίσταται τίποτα: για να αφαιρέσετε το OSATURA διαγράψτε τον φάκελο και τα αρχεία που αναφέρονται στο [docs/UNINSTALL.md](docs/UNINSTALL.md). Βλ. [docs/GETTING_STARTED.md](docs/GETTING_STARTED.md).
* **macOS:** εγκρίνετε το πρόγραμμα στις *System Settings > Privacy & Security* την πρώτη φορά.
* **Πηγαίος κώδικας:** κάθε αρχείο κατονομάζει το commit από το οποίο χτίστηκε· τα τμήματα AGPL διατίθενται με την προσφορά του πηγαίου κώδικά τους (`osatura --version`, `/source`).

## Δυνατότητες ανά τομέα

Λεπτομέρειες και ακριβείς επιλογές: [docs/CLI_REFERENCE.md](docs/CLI_REFERENCE.md)· τι είναι μερικό ή λείπει: [docs/LIMITATIONS.md](docs/LIMITATIONS.md).

* **Μοντέλο σχεδίασης.** Διανυσματικές διαδρομές, γεμίσματα, περιγράμματα (διακεκομμένα, μεταβλητού πάχους), γραμμικές και ακτινικές διαβαθμίσεις, μάσκες, τρόποι ανάμειξης, εφέ ανά επίπεδο (θόλωμα, σκιά, απόχρωση, γέμισμα), επίπεδα εικόνας με παραμόρφωση πλέγματος, υγρά metaballs, boolean πράξεις πολυγώνων, ντετερμινιστικά σωματίδια, κάμερα πολλαπλών επιπέδων με αποθηκευμένα πλάνα, βάθος πεδίου.
* **Rigging.** Οστά με ευθεία κινηματική· IK δύο οστών, μαλακό, επέκτασης και FABRIK· όρια, περιορισμοί, ελατήρια· skinning με εργαλεία βαρών· παραμορφωτές lattice, spine, morph, wobble και cage· ανίχνευση πλέγματος από alpha· άξονες παραμόρφωσης και glue· οδηγοί (drivers) (ρυθμιστικά, joysticks, εναλλαγή όψης)· σετ skin· αυτόματο rig από ονόματα επιπέδων· αποκοπή ματιών· κοντέινερ διάταξης και περιοχές κύλισης.
* **Animation.** Κλειδιά με easing Bézier/step/spring/bounce, εκφράσεις και κανάλια υπό οδήγηση, επίπεδα εναλλαγής, takes και πολυεπίπεδη στοίβα κλιπ, μετατροπή σε loop και επί τόπου, κλείδωμα ποδιού, μαγνήτες, ακολούθηση διαδρομής, γεννήτριες idle και overlap, φυσική αλυσίδας/μαλλιών/υφάσματος, lip-sync από ήχο ή απομαγνητοφώνηση, κίνηση κεφαλιού με επίγνωση της ομιλίας, retargeting BVH, ζωντανή είσοδος (MIDI, ποντίκι, gamepad, landmarks κάμερας web που παρέχετε εσείς), κομμάτια ήχου με περικοπή, fade και ανάμειξη.
* **Χρόνος εκτέλεσης.** Μηχανές καταστάσεων με 1-D blend trees, σύνδεση δεδομένων, φυσική κύλισης, επίπεδο λεπτομέρειας με όριο σφάλματος, sandbox σεναρίων Rhai, διακομιστής πράκτορα (MCP) πάνω από πράξεις patch.
* **Έξοδος.** SVG, PNG, ακολουθίες PNG και sprite sheets, GIF, APNG, MP4/WebM (μέσω ffmpeg), αυτόνομο HTML player, Lottie και dotLottie, δυαδικό glTF 2.0, OpenEXR/16-bit PNG, OCA· εξαγωγή με στόχο μεγέθους (`export-fit`). Εισαγωγή: SVG, OpenRaster, Lottie, BVH, ακολουθίες PNG/GIF/APNG.
* **Εργαλεία ποιότητας.** `check`, `lint`, σημασιολογικό `diff`, fuzzing πόζας με θερμικούς χάρτες, animation CI με αντιληπτική σύγκριση και golden καρέ ([docs/CI.md](docs/CI.md)), έλεγχος εκδόσεων με σημασιολογική συγχώνευση (`vcs`), έλεγχοι ασφαλείας για αναλαμπές και κίνηση.
* **Studio.** Επεξεργαστής στον περιηγητή που σερβίρεται από το CLI: gizmos στον καμβά, χρονοδιάγραμμα, dope sheet και επεξεργαστής γραφημάτων, επικαλύψεις, παλέτα εντολών και συντομεύσεις, αναίρεση/επανάληψη, πολυχρηστική επεξεργασία σε πραγματικό χρόνο με προαιρετικό token και μόνιμο αρχείο καταγραφής ([docs/STUDIO.md](docs/STUDIO.md)).
* **Βιβλιοθήκες.** Σταθερή πρόσοψη Rust ([docs/API.md](docs/API.md)), C ABI ([docs/C_ABI.md](docs/C_ABI.md)), μονάδα WebAssembly και περιτύλιγμα JavaScript (χτίστηκαν και δοκιμάστηκαν υπό Node στο CI, εκτελέστηκαν μόνο σε headless Chromium· [docs/WASM.md](docs/WASM.md)), προαιρετικός renderer wgpu.

## Γρήγορη εκκίνηση

Απαιτήσεις: ένα πρόσφατο σταθερό toolchain Rust (ή ένα έτοιμο αρχείο από την ενότητα [Λήψη](#download): παραλείψτε τη γραμμή `cargo build` και χρησιμοποιήστε το αποσυσκευασμένο `osatura`). Το `ffmpeg` χρειάζεται μόνο για εξαγωγή MP4/WebM και για ήχο mp3/ogg· δεν περιλαμβάνεται ποτέ. Κάθε εντολή παρακάτω εκτελέστηκε για αυτό το README (debug build, Linux). Τα release builds (`cargo build --release`) είναι πολύ ταχύτερα στην απόδοση και χρησιμοποιούνται με τον ίδιο τρόπο με το `target/release`.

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

Το `voice.wav` είναι οποιοδήποτε αρχείο WAV mono ή stereo που παρέχετε εσείς. Το studio ακούει μόνο στο `127.0.0.1` και αρνείται αιτήματα για άλλα ονόματα υπολογιστή· για να το μοιραστείτε, διαβάστε πρώτα το [docs/SECURITY.md](docs/SECURITY.md).

Χρήση των βιβλιοθηκών:

```sh
cargo build -p osatura-capi                      # target/debug/libosatura_capi.so and .a
gcc -std=c99 -o smoke osatura-capi/tests/smoke.c -Ltarget/debug -losatura_capi
LD_LIBRARY_PATH=target/debug ./smoke demo.json    # abi 1, 48 frames, 320x240, rc=0, checksum=...
```

Η πρόσοψη Rust είναι το `osatura_core::prelude` ([docs/API.md](docs/API.md))· περισσότερα παραδείγματα σε C και Python υπάρχουν στο [docs/C_ABI.md](docs/C_ABI.md).

Δοκιμές (περίπου 14 λεπτά σε debug build σε κοινόχρηστο μηχάνημα· βλ. [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md)):

```sh
cargo test --workspace
cargo test --doc -p osatura-core
cargo test -p osatura-cli --test spdx_audit
```

## Διάταξη του αποθετηρίου

| Διαδρομή | Περιεχόμενο | Άδεια |
|---|---|---|
| `osatura-core/` | μηχανή, formats, εργαλεία, σταθερή πρόσοψη `api` | MPL-2.0 |
| `osatura-cli/` | το δυαδικό `osatura`, διακομιστής studio και συνεργασίας, δοκιμές end-to-end και smoke | AGPL-3.0-or-later |
| `osatura-gui/` | `osatura-studio`, το studio σε εγγενές παράθυρο (Windows και macOS· stub σε Linux) | AGPL-3.0-or-later |
| `osatura-capi/` | C ABI (`osatura.h`, κοινόχρηστη και στατική βιβλιοθήκη) | MPL-2.0 |
| `osatura-wasm/` | WebAssembly ABI, περιτύλιγμα JavaScript, σελίδα demo (χτίζεται στο CI) | MPL-2.0 |
| `osatura-gpu/` | προαιρετικός renderer wgpu (δεν είναι προεπιλεγμένο μέλος) | MPL-2.0 |
| `docs/` | τεκμηρίωση (CC-BY-4.0) και παραγόμενα αρχεία τρίτων | CC-BY-4.0 |
| `.github/workflows/` | CI (`ci.yml`) και builds κυκλοφορίας (`release.yml`) | MPL-2.0 |
| `scripts/` | `e2e.sh`, `licence-audit.sh` | MPL-2.0 |
| `LICENSES/`, `REUSE.toml`, `deny.toml` | κείμενα αδειών, μεταδεδομένα αδειών, πολιτική εξαρτήσεων | - |
| `ROADMAP.md`, `FEATURES.md`, `CLEANROOM.md`, `LICENSING.md`, `TRADEMARK.md`, `CONTRIBUTING.md`, `CHANGELOG.md` | έγγραφα του έργου | CC-BY-4.0 |

## Χάρτης τεκμηρίωσης

Ξεκινήστε από το [docs/INDEX.md](docs/INDEX.md) (όλα τα έγγραφα, κοινό-στόχοι, διαδρομές ανάγνωσης).

| Σελίδα | Για |
|---|---|
| [docs/GETTING_STARTED.md](docs/GETTING_STARTED.md) | πρώτο έργο, απόδοση, εξαγωγή |
| [docs/CLI_REFERENCE.md](docs/CLI_REFERENCE.md) | κάθε εντολή και επιλογή |
| [docs/STUDIO.md](docs/STUDIO.md) | ο επεξεργαστής στον περιηγητή |
| [docs/RIGGING_GUIDE.md](docs/RIGGING_GUIDE.md) | κατασκευή rigs |
| [docs/ANIMATION_GUIDE.md](docs/ANIMATION_GUIDE.md) | animation, κλιπ, φυσική, ήχος |
| [docs/PROJECT_FORMAT.md](docs/PROJECT_FORMAT.md) | το format έργου JSON |
| [docs/EXPORT_FORMATS.md](docs/EXPORT_FORMATS.md) | τι μεταφέρει και τι απορρίπτει κάθε format |
| [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) | σχεδιασμός και μονάδες |
| [docs/GLOSSARY.md](docs/GLOSSARY.md) | όροι |
| [docs/FAQ.md](docs/FAQ.md) | συχνές ερωτήσεις |
| [docs/API.md](docs/API.md) | πρόσοψη Rust 1.4 |
| [docs/C_ABI.md](docs/C_ABI.md) | διεπαφή C |
| [docs/WASM.md](docs/WASM.md) | WebAssembly (χτίζεται στο CI, εκτελέστηκε μόνο σε headless Chromium) |
| [docs/CI.md](docs/CI.md) | animation CI |
| [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md) | build, δοκιμές, συμβάσεις, κυκλοφορία |
| [docs/SECURITY.md](docs/SECURITY.md) | μοντέλο απειλών και ενίσχυση ασφάλειας |
| [CODE_SIGNING_POLICY.md](CODE_SIGNING_POLICY.md) · [PRIVACY.md](PRIVACY.md) · [docs/UNINSTALL.md](docs/UNINSTALL.md) | πολιτική υπογραφής κώδικα, απόρρητο, απεγκατάσταση |
| [docs/LIMITATIONS.md](docs/LIMITATIONS.md) | γνωστοί περιορισμοί |
| [docs/PATENT_NOTES.md](docs/PATENT_NOTES.md), [docs/THIRD_PARTY.md](docs/THIRD_PARTY.md), [docs/THIRD_PARTY_NOTICES.md](docs/THIRD_PARTY_NOTICES.md) | ευρεσιτεχνίες, άδειες εξαρτήσεων |
| [CHANGELOG.md](CHANGELOG.md), [ROADMAP.md](ROADMAP.md), [FEATURES.md](FEATURES.md) | ιστορικό, σχέδιο και αναλυτική κατάσταση, πίνακας δυνατοτήτων |
| [CLEANROOM.md](CLEANROOM.md), [LICENSING.md](LICENSING.md), [TRADEMARK.md](TRADEMARK.md), [CONTRIBUTING.md](CONTRIBUTING.md) | προέλευση, άδειες, πολιτική ονόματος, κανόνες συνεισφοράς |

## Περίληψη αδειών

* **MPL-2.0** για τις βιβλιοθήκες `osatura-core`, `osatura-capi`, `osatura-wasm`, `osatura-gpu` και για το `scripts/`: μπορείτε να τις συνδέσετε στο δικό σας πρόγραμμα, ανοικτό ή κλειστό· οι αλλαγές σε αυτά τα αρχεία πρέπει να δημοσιεύονται υπό την MPL.
* **AGPL-3.0-or-later** για το `osatura-cli` (η γραμμή εντολών και το studio) και το `osatura-gui` (το παράθυρο γύρω από αυτό). Αν το τροποποιήσετε και αφήσετε άλλους να αλληλεπιδρούν μαζί του μέσω δικτύου, η ενότητα 13 απαιτεί να τους προσφέρετε τον πηγαίο κώδικά σας: το `osatura studio --source-url URL` δημοσιεύει πού βρίσκεται· τα `/source` και `osatura --version` φέρουν την προσφορά.
* **CC-BY-4.0** για την τεκμηρίωση και τους συνθετικούς πόρους (συμπεριλαμβανομένου του συνθετικού μοντέλου ανίχνευσης προσώπου).
* **Τα έργα και οι αποδόσεις σας παραμένουν δικά σας.**
* Το όνομα και το λογότυπο δεν καλύπτονται από αυτές τις άδειες ([TRADEMARK.md](TRADEMARK.md)). Η κατάσταση των ευρεσιτεχνιών δεν έχει αξιολογηθεί ([docs/PATENT_NOTES.md](docs/PATENT_NOTES.md)). Εμπορική ή διπλή άδεια για συνεισφερόμενο κώδικα δεν είναι δυνατή χωρίς συμφωνία άδειας συνεισφέροντος, και τέτοια δεν υπάρχει.
* Crates τρίτων: 363 στην απογραφή της 24ης Οκτ 2026 (όλες οι πλατφόρμες και οι στόχοι μαζί, που περιλαμβάνει τα crates της εφαρμογής παραθύρου μόνο για Windows / macOS / Linux· ένα συγκεκριμένο δυαδικό περιέχει υποσύνολο), όλα επιτρεπτικά εκτός από έξι crates ασθενούς copyleft MPL-2.0: το `smartstring` πίσω από το προαιρετικό χαρακτηριστικό `scripting`, και πέντε (`cssparser`, `cssparser-macros`, `dtoa-short`, `selectors`, `option-ext`) που μπορεί να εισαγάγει μόνο η εφαρμογή παραθύρου `osatura-gui` ([docs/THIRD_PARTY.md](docs/THIRD_PARTY.md)). Το ffmpeg δεν περιλαμβάνεται ποτέ.

Βλ. [COPYRIGHT](COPYRIGHT), [LICENSES/](LICENSES/) και [LICENSING.md](LICENSING.md). Τίποτα από αυτά δεν αποτελεί νομική συμβουλή· η νομική αναθεώρηση εκκρεμεί ακόμη.

## Συνεισφορά

Οι συνεισφορές είναι ευπρόσδεκτες υπό την άδεια του τμήματος που αλλάζουν. Διαβάστε το [CONTRIBUTING.md](CONTRIBUTING.md) (κάθε commit χρειάζεται γραμμή `Signed-off-by`, DCO 1.1), το [CLEANROOM.md](CLEANROOM.md) (υλοποιήστε μόνο από δημόσιες πηγές· μην αντιγράφετε από κλειστό ή ασύμβατα αδειοδοτημένο κώδικα) και το [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md) (συμβάσεις, λίστα ελέγχου για νέα μονάδα, δοκιμές). Καλές πρώτες συνεισφορές: μια διόρθωση από το [docs/LIMITATIONS.md](docs/LIMITATIONS.md), μια πραγματική εκτέλεση της λίστας ελέγχου του WebAssembly, μια δοκιμή των εκτελέσιμων Windows / macOS σε πραγματική επιφάνεια εργασίας, ένα benchmark σε πραγματική GPU.

Ζητήματα ασφάλειας: μην ανοίγετε δημόσιο issue· ακολουθήστε το [docs/SECURITY.md](docs/SECURITY.md) ενότητα 10.

## Υποστήριξη

Το OSATURA αναπτύσσεται από τον Alexandru-Ionuț Chiuță (Alexio). Αν σας είναι χρήσιμο, μπορείτε να στηρίξετε τη δουλειά:

* Buy Me a Coffee: <https://buymeacoffee.com/echo.of.the.strings>
* Patreon: <https://patreon.com/c/alexio_tf>

Επικοινωνία συντηρητή (τυπώνεται επίσης από το `osatura --version`): alexio@trom.tf.

## Ευχαριστίες

* Οι συγγραφείς των δημόσιων δημοσιεύσεων και εγχειριδίων που ακολουθούν οι αλγόριθμοι, κατονομαζόμενοι ανά μονάδα στο [CLEANROOM.md](CLEANROOM.md) (μαθηματικά Bézier και spline, αντίστροφη κινηματική, γραμμικό blend skinning, συντεταγμένες μέσης τιμής, προσαρμογή καμπυλών και άλλα).
* Οι ανοικτές προδιαγραφές που διαβάζει και γράφει το OSATURA: SVG, OpenRaster, OCA, Lottie/dotLottie, glTF, APNG, WebM, OpenEXR, BVH, PNG, GIF.
* Τα crates Rust στα οποία βασίζεται, με τις άδειές τους στο [docs/THIRD_PARTY.md](docs/THIRD_PARTY.md), ιδίως τα `tiny-skia`, `serde`, `png`, `zip`, `rhai` και `wgpu`.
* Όσοι στηρίζουν το έργο μέσω των παραπάνω συνδέσμων.
