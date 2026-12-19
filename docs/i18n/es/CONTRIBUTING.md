# Contribuir a OSATURA

**Languages:** [English](https://github.com/chiuta/osatura/blob/main/CONTRIBUTING.md) · [Română](https://github.com/chiuta/osatura/blob/landing-page/docs/i18n/ro/CONTRIBUTING.md) · [Français](https://github.com/chiuta/osatura/blob/landing-page/docs/i18n/fr/CONTRIBUTING.md) · [Italiano](https://github.com/chiuta/osatura/blob/landing-page/docs/i18n/it/CONTRIBUTING.md) · [Español](https://github.com/chiuta/osatura/blob/landing-page/docs/i18n/es/CONTRIBUTING.md) · [Português](https://github.com/chiuta/osatura/blob/landing-page/docs/i18n/pt/CONTRIBUTING.md) · [Deutsch](https://github.com/chiuta/osatura/blob/landing-page/docs/i18n/de/CONTRIBUTING.md) · [Magyar](https://github.com/chiuta/osatura/blob/landing-page/docs/i18n/hu/CONTRIBUTING.md)

* **Conducta.** Todas las personas que participan siguen el [Código de conducta](../../../CODE_OF_CONDUCT.md); para citar OSATURA consulta [CITATION.cff](../../../CITATION.cff).
* **Regla de implementación independiente.** Aporta únicamente código, matemáticas y formatos que puedas compartir legalmente. No copies, descompiles ni apliques ingeniería inversa a herramientas, archivos o interfaces propietarios, y no pegues código de proyectos cuya licencia no sea compatible (véase CLEANROOM.md). No leas ni pegues código fuente de herramientas de la competencia mientras escribes una función. Cita la norma pública o el libro de texto a partir del cual implementaste.
* **Licencia de las contribuciones (entrada = salida).** Una contribución se acepta bajo la licencia de la parte que modifica: MPL-2.0 para `osatura-core`, `-capi`, `-wasm`, `-gpu` y `scripts/`; AGPL-3.0-or-later para `osatura-cli`; CC-BY-4.0 para la documentación y los recursos sintéticos. Cada archivo fuente lleva una línea SPDX que debe ser igual a la `license` de su crate (lo comprueba `osatura-cli/tests/spdx_audit.rs`).
* **El sign-off no concede ningún derecho de relicenciamiento.** El sign-off que figura más abajo certifica únicamente el origen. **Actualmente NO es posible una licencia comercial o dual (por ejemplo, una licencia propietaria para quienes integren el motor) para el código aportado**: haría falta un Contributor Licence Agreement aparte o una cesión de salida explícita de cada contribuyente, y no existe ninguno. Mientras no exista, nadie (incluido el mantenedor) puede afirmar que puede relicenciar las contribuciones de otras personas. El proyecto no ofrece ninguna licencia comercial ni dual ([CODE_SIGNING_POLICY.md](../../../CODE_SIGNING_POLICY.md)).
* **Revisión.** Toda pull request de alguien sin permiso de escritura la revisa un committer antes de fusionarla; las compilaciones de versiones firmadas con código proceden únicamente de código revisado en `main` ([CODE_SIGNING_POLICY.md](../../../CODE_SIGNING_POLICY.md), roles del equipo).
* **Sign-off (DCO).** Cada commit debe llevar `Signed-off-by: Your Name <email>` (`git commit -s`), que certifica el Developer Certificate of Origin 1.1 reproducido a continuación.
* Añade pruebas; ejecuta `cargo test --workspace` y `scripts/licence-audit.sh` antes de abrir una pull request.
* La página de presentación (`index.html`, `<lang>/index.html`, `site/data/`) se genera: edita `site/index.template.html`, `site/i18n/*.json` o los documentos Markdown, ejecuta `python3 scripts/build-site.py` y haz commit de lo que escribe. El mismo build pone en las páginas el bloque fff-kit (`site/fff-kit.html`), el SHA-256 de cada script en línea en la Content-Security-Policy de la página y el sello `fff-info` (`app.json`), de modo que una página reconstruida arranca; `python3 scripts/build-site.py --check` (solo lectura, también se ejecuta en la CI) falla cuando alguno está caducado. Detalles: [docs/DEVELOPMENT.md](DEVELOPMENT.md), sección 2.

## Developer Certificate of Origin 1.1 (literal)

*Reproducido sin cambios de https://developercertificate.org/ (Copyright (C) 2004, 2006 The Linux Foundation and its contributors); sus propios términos permiten copias literales. Este texto no está cubierto por la CC-BY-4.0 del resto de este archivo.*

```
Developer Certificate of Origin
Version 1.1

Copyright (C) 2004, 2006 The Linux Foundation and its contributors.

Everyone is permitted to copy and distribute verbatim copies of this
license document, but changing it is not allowed.


Developer's Certificate of Origin 1.1

By making a contribution to this project, I certify that:

(a) The contribution was created in whole or in part by me and I
    have the right to submit it under the open source license
    indicated in the file; or

(b) The contribution is based upon previous work that, to the best
    of my knowledge, is covered under an appropriate open source
    license and I have the right under that license to submit that
    work with modifications, whether created in whole or in part
    by me, under the same open source license (unless I am
    permitted to submit under a different license), as indicated
    in the file; or

(c) The contribution was provided directly to me by some other
    person who certified (a), (b) or (c) and I have not modified
    it.

(d) I understand and agree that this project and the contribution
    are public and that a record of the contribution (including all
    personal information I submit with it, including my sign-off) is
    maintained indefinitely and may be redistributed consistent with
    this project or the open source license(s) involved.
```
