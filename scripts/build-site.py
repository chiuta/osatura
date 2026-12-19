#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
"""Build the landing page (index.html and site/data/).

Builds index.html from site/index.template.html and the UI strings in site/i18n/*.json, and writes the
Markdown documents (English and translations) to site/data/docs.<lang>.js, loaded on demand by the page.
The screenshots are read from docs/img/. Run from anywhere:

    python3 scripts/build-site.py

The build also gives every page its shell (scripts/fff_shell.py: standard library only, no fff-kit hub at run
time): the fff-kit block of the English page (kept in site/fff-kit.html), the SHA-256 of every inline script in the
Content-Security-Policy, and the fff-info stamp with app.json. So a rebuilt page starts, and a CSP hash cannot go stale.
Two more modes:

    python3 scripts/build-site.py --check        read-only: exit 1 if a page's kit, CSP hashes, stamp or app.json are stale
    python3 scripts/build-site.py --adopt-kit    after `fff-kit/build.mjs apply` (a new kit): copy index.html's kit block to site/fff-kit.html
"""
import hashlib, importlib.util, json, pathlib, re, sys

ROOT = pathlib.Path(__file__).resolve().parent.parent


def _load(name):
    """Import scripts/<name>.py by path (scripts/ is not a package, and `python3 -I` does not put it on sys.path)."""
    spec = importlib.util.spec_from_file_location(name, ROOT / "scripts" / f"{name}.py")
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


shell = _load("fff_shell")
# The pages that carry the fff-kit block (the ?calitate / #calitate quality dialog, the fff-info stamp): the English page,
# which is the app. The translated pages stay light (they get the compat layer of the template, CSP hashes, no kit).
KIT_LANGS = {"en"}
KIT_FILE = ROOT / "site" / "fff-kit.html"

GROUPS = [
    ("start",   ["README", "GETTING_STARTED", "FAQ", "GLOSSARY", "INDEX"]),
    ("use",     ["STUDIO", "CLI_REFERENCE", "RIGGING_GUIDE", "ANIMATION_GUIDE", "PROJECT_FORMAT", "EXPORT_FORMATS", "CI"]),
    ("build",   ["ARCHITECTURE", "API", "C_ABI", "WASM", "DEVELOPMENT", "CONTRIBUTING"]),
    ("trust",   ["LIMITATIONS", "SECURITY", "CLEANROOM", "LICENSING", "THIRD_PARTY", "PATENT_NOTES", "TRADEMARK"]),
    ("project", ["ROADMAP", "FEATURES", "CHANGELOG", "RELEASE_CHECKLIST"]),
]
TITLES = {"README": "README", "ROADMAP": "Roadmap",
          "FEATURES": "Feature matrix", "CHANGELOG": "Changelog", "CLEANROOM": "Clean-room provenance",
          "INDEX": "Documentation index"}
EXTRA_DESC = {"INDEX": ("Where to find the right page: all documents, reading paths by audience, questions and answers", "everyone")}
# THIRD_PARTY_NOTICES.md (1.4 MB of generated licence texts) is linked, not embedded.


def find(name):
    # docs/ first: the repository root also holds short pointer files with the same name (SECURITY.md), the full document is in docs/
    for p in (ROOT / "docs" / f"{name}.md", ROOT / f"{name}.md"):
        if p.exists():
            return p
    sys.exit(f"missing document: {name}")


def descriptions():
    d = {}
    idx = (ROOT / "docs" / "INDEX.md").read_text(encoding="utf-8")
    for m in re.finditer(r"^\| \[(\w+)\.md\]\([^)]*\) \| (.*?) \| (.*?) \|$", idx, re.M):
        d[m.group(1)] = (m.group(2), m.group(3))
    root_tab = idx.split("## Documents at the repository root")[1].split("\n## ")[0]
    for m in re.finditer(r"^\| (.*?) \| (.*?) \|$", root_tab, re.M):
        for f in re.findall(r"\[\.\./([\w.]+?)\.md\]", m.group(1)):
            d.setdefault(f, (m.group(2), ""))
    return d


def main():
    desc = descriptions()
    docs, order = {}, []
    for g, ids in GROUPS:
        for i in ids:
            p = find(i)
            md = p.read_text(encoding="utf-8")
            h1 = re.search(r"^# (.+)$", md, re.M)
            title = TITLES.get(i)
            if not title and h1:
                title = re.sub(r"^OSATURA ", "", h1.group(1).replace("`", ""))
                title = title[:1].upper() + title[1:]
            d, a = desc.get(i) or EXTRA_DESC.get(i, ("", ""))
            docs[i] = {"t": title or i, "g": g,
                       "p": str(p.relative_to(ROOT)), "d": d, "a": a, "md": md}
            order.append(i)
    spec = importlib.util.spec_from_file_location("i18n_tools", ROOT / "scripts" / "i18n.py")
    i18n = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(i18n)

    # Documents are written as separate script files, loaded on demand by index.html:
    # site/data/docs.en.js (the English documents) and site/data/docs.<lang>.js (translations).
    # Plain scripts, not fetch(), so the page also works when opened from disk.
    data = ROOT / "site" / "data"
    data.mkdir(exist_ok=True)
    for old in [*data.glob("docs.*.js"), data / "demo.js", data / "app.js"]:
        if not old.exists():
            continue
        old.unlink()
    files = {"en": "window.ARM_DATA=window.ARM_DATA||{};ARM_DATA.en=" + dump({"order": order, "docs": docs}) + ";\n"}
    for lang in i18n.LANGS:
        tr = {i: i18n.tr_path(i, lang).read_text(encoding="utf-8") for i in docs if i18n.tr_path(i, lang).exists()}
        if tr:
            files[lang] = f"window.ARM_DATA=window.ARM_DATA||{{}};ARM_DATA.{lang}=" + dump(tr) + ";\n"
    h = hashlib.sha1()
    for lang, text in sorted(files.items()):
        (data / f"docs.{lang}.js").write_text(text, encoding="utf-8")
        h.update(text.encode())

    ui = {p.stem: json.load(open(p, encoding="utf-8")) for p in sorted((ROOT / "site" / "i18n").glob("*.json"))}
    base = set(ui["en"])
    for lang, d in ui.items():
        if set(d) != base:
            sys.exit(f"site/i18n/{lang}.json: keys differ from en.json: {sorted(base ^ set(d))}")

    tpl = (ROOT / "site" / "index.template.html").read_text(encoding="utf-8")
    # The step-by-step demo data (~1 MB, written into the template by scripts/build-person-demo.mjs) goes to
    # site/data/demo.js, loaded by the page only when the demo section comes near the viewport.
    d_re = re.compile(r'(<script type="application/json" id="demo-data">)([\s\S]*?)(</script>)')
    m = d_re.search(tpl)
    if not m:
        sys.exit("site/index.template.html: no #demo-data block")
    demo = "window.ARM_DATA=window.ARM_DATA||{};ARM_DATA.demo=" + m.group(2).strip() + ";\n"
    (data / "demo.js").write_text(demo, encoding="utf-8")
    h.update(demo.encode())
    files["demo"] = demo
    tpl = tpl[:m.start()] + m.group(1) + m.group(3) + tpl[m.end():]
    out = tpl.replace("/*__I18N__*/ {}", dump(ui)).replace("/*__BUILD__*/", h.hexdigest()[:10]).replace("/*__IMGSZ__*/{}", (ROOT / "site" / "img" / "sizes.json").read_text().strip() if (ROOT / "site" / "img" / "sizes.json").exists() else "{}")
    # The page script (the last, plain <script> element, right before </body>) goes to site/data/app.js
    # (cacheable, versioned by its content hash). Elements are parsed as HTML does, so a "<script>" inside a script is no start.
    ms = list(shell.SCRIPT_RE.finditer(out))
    m = ms[-1] if ms else None
    if not m or m.group(1).strip() or not out[m.end():].lstrip().startswith("</body>"):
        sys.exit("site/index.template.html: no page <script> before </body>")
    app = m.group(2)
    if app.startswith("\n"):
        app = app[1:]
    (data / "app.js").write_text(app, encoding="utf-8")
    v = hashlib.sha1(app.encode()).hexdigest()[:10]
    out = out[:m.start()] + f'<script src="site/data/app.js?v={v}" defer></script>\n' + out[m.end():].lstrip()
    info = write_pages(out, ui, demo_i18n(tpl))
    size = sum(len(t.encode()) for t in files.values()) / 1024
    print(f"index.html: {len(out)/1024:.0f} KiB; site/data: {len(files)} files, {size:.0f} KiB; {len(docs)} documents")
    print(f"shell: kit {info.get('kit', {}).get('version', '?')} (site/fff-kit.html) on {', '.join(sorted(KIT_LANGS))}; CSP hashes on every page; app.json sha256 {info['sha256'][:12]}...")



SITE = "https://osatura.chiuta.ro/"
# script-src has no hashes here: shell.refresh_csp adds the SHA-256 of every inline script once the page is complete
# (the boot script, the compat layer, the kit), so the list can never go stale. No 'unsafe-inline', no 'unsafe-eval'.
CSP = ("default-src 'self'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data: blob: https:; "
       "connect-src 'self'; object-src 'none'; base-uri 'self'; form-action 'none'; upgrade-insecure-requests")


def demo_i18n(tpl):
    m = re.search(r"/\*demo:i18n\*/Object\.entries\(([\s\S]*?)\)\.forEach", tpl)
    return json.loads(m.group(1)) if m else {}


def attr(v):
    return str(v).replace("&", "&amp;").replace('"', "&quot;").replace("<", "&lt;")


def prerender(html, t, lang, langs):
    """Static text for one language: the same values applyLang() would set, so crawlers and no-JS readers see them."""
    root = "" if lang == "en" else "../"
    url = SITE + ("" if lang == "en" else f"{lang}/")
    filled = 0

    def fill(m):
        nonlocal filled
        k = m.group(3)
        if k not in t:
            return m.group(0)
        filled += 1
        return m.group(1) + str(t[k]) + m.group(4)
    html = re.sub(r'(<(\w+)\b[^>]*\sdata-i="(\w+)"[^>]*>)(</\2>)', fill, html)
    # counters ship their final value in the page language (no JS needed, no stray "0"); '.' groups in ro/de/it/es/pt, narrow no-break space in fr/hu, ',' in en
    grp = {'ro': '.', 'de': '.', 'it': '.', 'es': '.', 'pt': '.', 'fr': '\u202f', 'hu': '\u202f'}.get(lang, ',')
    html = re.sub(r'(<b data-n="(\d+)">)[^<]*(</b>)', lambda m: m.group(1) + f"{int(m.group(2)):,}".replace(',', grp) + m.group(3), html)
    html = re.sub(r'(\sdata-ph="(\w+)")', lambda m: m.group(1) + (f' placeholder="{attr(t[m.group(2)])}"' if m.group(2) in t else ""), html)
    html = re.sub(r'aria-label="[^"]*"(\s+data-al="(\w+)")', lambda m: f'aria-label="{attr(t[m.group(2)])}"' + m.group(1) if m.group(2) in t else m.group(0), html)
    for sid in ("lang", "rlang"):
        html = re.sub(rf'(id="{sid}"[^>]*?aria-label=")[^"]*', lambda m: m.group(1) + attr(t["alLang"] + ": " + lang.upper()), html)
    if "tiPartial" in t:
        html = html.replace('class="pt" title="partial"', f'class="pt" title="{attr(t["tiPartial"])}"')
    for key in ("vy", "vx"):
        html = re.sub(rf'(<ul\b[^>]*\sid="{key}"[^>]*>)(</ul>)', lambda m: m.group(1) + "".join(f"<li>{x}</li>" for x in t[key]) + m.group(2), html)
    html = html.replace('<html lang="en">', f'<html lang="{lang}">', 1)
    html = re.sub(r"<title>[^<]*</title>", f"<title>{attr(t['metaTitle'])}</title>", html, count=1)
    html = re.sub(r'(<meta name="description" content=")[^"]*', lambda m: m.group(1) + attr(t["metaDesc"]), html, count=1)
    html = re.sub(r'(<meta property="og:(?:title|description)" content=")[^"]*',
                  lambda m: m.group(1) + attr(t["metaTitle"] if "title" in m.group(1) else t["metaDesc"]), html)
    html = re.sub(r'(<meta name="twitter:(?:title|description)" content=")[^"]*',
                  lambda m: m.group(1) + attr(t["metaTitle"] if "title" in m.group(1) else t["metaDesc"]), html)
    html = html.replace(f'<link rel="canonical" href="{SITE}">', f'<link rel="canonical" href="{url}">', 1)
    html = html.replace(f'<meta property="og:url" content="{SITE}">', f'<meta property="og:url" content="{url}">', 1)
    alt = "".join(f'<link rel="alternate" hreflang="{l}" href="{SITE}{"" if l == "en" else l + "/"}">\n' for l in langs)
    alt += f'<link rel="alternate" hreflang="x-default" href="{SITE}">\n'
    html = html.replace('<link rel="canonical"', alt + '<link rel="canonical"', 1)
    html = html.replace("EN ▾</button>", f"{lang.upper()} ▾</button>")
    boot = f"window.OSA_ROOT='{root}'" + ("" if lang == "en" else f";window.OSA_LANG='{lang}'")
    html = html.replace("/*__CSP__*/", CSP, 1)
    html = html.replace('<script src="site/data/app.js', f"<script>{boot}</script>\n" + '<script src="site/data/app.js', 1)
    if root:
        html = re.sub(r'(\s(?:src|href)=")(?=(?:site|docs|try|tutorials)/)', r"\1" + root, html)
    html = html.replace('href="' + root + 'tutorials/"', 'href="' + root + 'tutorials/#' + lang + '"')
    return html, filled


def load_kit():
    """The kit block as `fff-kit apply` writes it (with its leading newline). Kept in site/fff-kit.html, so a rebuild cannot lose it."""
    if not KIT_FILE.exists():
        sys.exit("site/fff-kit.html is missing (the fff-kit block). Take it from the current page: python3 scripts/build-site.py --adopt-kit")
    return "\n" + KIT_FILE.read_bytes().decode("utf-8").strip("\n")


def load_json(name):
    p = ROOT / name
    if not p.exists():
        sys.exit(f"{name} is missing (fff-kit's last `info` run: static analysis of the code; this build refreshes only what the page itself shows)")
    return json.loads(p.read_bytes().decode("utf-8"))


def finish_page(page, lang, kit, base, cfg):
    """The shell of a generated page, in the order that makes it start: kit block (pages in KIT_LANGS; the kit carries its own compat
    layer, so the template's stand-alone one is dropped), CSP hashes of all inline scripts, fff-info stamp. Returns (page, info or None)."""
    if lang not in KIT_LANGS:
        return shell.refresh_csp(page), None
    page = shell.refresh_csp(shell.place_kit(shell.drop_compat(page), kit))
    return shell.stamp(page, shell.info_for(page, base, cfg, kit))


def write_pages(html, ui, demo):
    langs = list(ui)
    langs.sort(key=lambda l: (l != "en", l))
    total = len(re.findall(r'\sdata-i="', html))
    kit, base, cfg = load_kit(), load_json("app.json"), load_json("fff.config.json")
    info = None
    for lang in langs:
        t = dict(ui["en"]); t.update(demo.get("en", {}))
        if lang != "en":
            t.update(ui[lang]); t.update(demo.get(lang, {}))
        page, filled = prerender(html, t, lang, langs)
        if filled < total:
            sys.exit(f"{lang}: only {filled} of {total} data-i elements were filled")
        page, page_info = finish_page(page, lang, kit, base, cfg)
        dest = ROOT / ("index.html" if lang == "en" else f"{lang}/index.html")
        dest.parent.mkdir(exist_ok=True)
        dest.write_bytes(page.encode("utf-8"))   # bytes, not write_text: the stamp covers the exact bytes (no newline translation)
        if page_info:
            info = page_info
            (ROOT / "app.json").write_bytes(shell.app_json(page_info).encode("utf-8"))
    urls = [SITE] + [f"{SITE}{l}/" for l in langs if l != "en"] + [f"{SITE}try/", f"{SITE}tutorials/"]
    (ROOT / "sitemap.xml").write_text('<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">\n'
                                      + "".join(f"  <url><loc>{u}</loc></url>\n" for u in urls) + "</urlset>\n", encoding="utf-8")
    return info


def check():
    """Read-only (writes nothing, needs no docs): does each generated page, as it is on disk, have what the build puts on it?
    The kit block (English page: equal to site/fff-kit.html, no second compat layer), a script-src that is 'self' plus exactly the
    hashes of the page's inline scripts (nothing weaker), the fff-info stamp (data-fff-hash, sha256, sizeBytes) and app.json.
    The documents inside site/data are not compared, so editing a Markdown file does not turn this red. Returns the exit status."""
    kit = load_kit()
    langs = sorted(p.stem for p in (ROOT / "site" / "i18n").glob("*.json"))
    problems = []
    for lang in langs:
        rel = "index.html" if lang == "en" else f"{lang}/index.html"
        if not (ROOT / rel).exists():
            problems.append(f"{rel}: missing")
            continue
        page = (ROOT / rel).read_bytes().decode("utf-8")
        why = [f"CSP: {m}" for m in shell.csp_problems(page)]
        meta = shell.csp_meta(page)
        sm = meta and re.search(r"(^|;\s*)script-src([^;]*)", meta[3])
        loose = [t for t in (sm.group(2).split() if sm else []) if t != "'self'" and not t.startswith("'sha256-")]
        if loose:
            why.append("CSP: script-src allows " + " ".join(loose) + " (only 'self' and hashes are allowed)")
        have = shell.extract_kit(page)
        if lang in KIT_LANGS:
            if have is None:
                why.append("no fff-kit block (the page does not start without it: python3 scripts/build-site.py)")
            elif have != kit:
                why.append("the fff-kit block differs from site/fff-kit.html: rebuild (the file wins); if the page holds the newer kit (after `fff-kit apply`), run --adopt-kit first")
            if shell.COMPAT_RE.search(page):
                why.append("a stand-alone compat layer next to the kit (the kit carries its own)")
            why += [f"fff-info: {m}" for m in shell.stamp_problems(page)]
            emb = shell.embedded_info(page)
            disk = (ROOT / "app.json").read_bytes().decode("utf-8") if (ROOT / "app.json").exists() else None
            if emb is not None and disk != shell.app_json(emb):
                why.append("app.json is not the pretty form of the fff-info in the page")
        elif "<!--fff:kit:start" in page:
            why.append(f"has a kit block, but '{lang}' is not in KIT_LANGS: the next build would drop it")
        problems += [f"{rel}: {w}" for w in why]
    if problems:
        print("The generated pages are out of step with the shell the build gives them:")
        print("".join(f"  - {p}\n" for p in problems) + "  Fix: python3 scripts/build-site.py")
        return 1
    print(f"ok: {len(langs)} pages: kit, CSP hashes (exactly the inline scripts), fff-info stamp and app.json are current")
    return 0


def adopt_kit(src):
    """After `node fff-kit/build.mjs apply index.html` (a new kit version): keep that kit block, so the next build does not lose it."""
    page = pathlib.Path(src) if src else ROOT / "index.html"
    block = shell.extract_kit(page.read_bytes().decode("utf-8"))
    if block is None:
        sys.exit(f"{page}: needs exactly one <!--fff:kit:start...--> ... <!--fff:kit:end--> block")
    text = block[1:] + "\n"
    old = KIT_FILE.read_bytes().decode("utf-8") if KIT_FILE.exists() else None
    if old != text:
        KIT_FILE.write_bytes(text.encode("utf-8"))
    print(f"site/fff-kit.html {'unchanged' if old == text else 'created' if old is None else 'updated'} ({len(text)} characters). Next: python3 scripts/build-site.py")


def dump(obj):
    return json.dumps(obj, ensure_ascii=False, separators=(",", ":"))


if __name__ == "__main__":
    a = sys.argv[1:]
    if not a:
        main()
    elif a == ["--check"]:
        sys.exit(check())
    elif a[0] == "--adopt-kit" and len(a) <= 2:
        adopt_kit(a[1] if len(a) == 2 else None)
    else:
        sys.exit("usage: build-site.py [--check | --adopt-kit [page.html]]")
