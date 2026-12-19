#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio)
"""The shell of the generated landing pages: the fff-kit block, the CSP script hashes and the integrity stamp.

`fff-kit/build.mjs apply|fixcsp|info` used to be run on index.html from outside, after scripts/build-site.py; the
next build-site run then wrote the page again without the kit block and with CSP hashes that no longer matched the
inline scripts. This module does the same work inside the build, in the standard library only (nothing from the hub
at run time), so a rebuilt page always has its kit, a `script-src` that lists exactly its inline scripts, and a
consistent `fff-info` stamp. The hash rules follow scripts/sync-version.py of chiuta/TurboCursa.

Used by scripts/build-site.py (never run on its own).
"""
import base64, hashlib, json, re

SCRIPT_RE = re.compile(r"<script\b([^>]*)>([\s\S]*?)</script>", re.I)
CSP_RE = re.compile(r"<meta[^>]+http-equiv=[\"']Content-Security-Policy[\"'][^>]*>", re.I)
KIT_RE = re.compile(r"\n<!--fff:kit:start[^>]*-->[\s\S]*?<!--fff:kit:end-->")
INFO_RE = re.compile(r"\n<!--fff:info:start-->[\s\S]*?<!--fff:info:end-->")
COMPAT_RE = re.compile(r"\n<!--fff:compat:start-->[\s\S]*?<!--fff:compat:end-->")
# types that run (or, for the sandbox type, are copied into sandboxed iframes that inherit the CSP) and so need a hash
HASHED_TYPES = {"", "text/javascript", "application/javascript", "module", "text/x-fff-sandbox"}
RESERVED = {"sizeBytes", "sha256", "schema", "disable", "kitDisabled", "versionFiles"}   # fff.config.json cannot override these


def sha256b64(text):
    # the browser normalises line endings inside a script before it hashes it
    return base64.b64encode(hashlib.sha256(text.replace("\r\n", "\n").replace("\r", "\n").encode("utf-8")).digest()).decode("ascii")


def script_hashes(html):
    """'sha256-...' sources of every inline script that needs one, in document order, without repeats."""
    out = []
    for m in SCRIPT_RE.finditer(html):
        attrs, body = m.group(1), m.group(2)
        if re.search(r"\bsrc\s*=", attrs, re.I) or not body.strip():
            continue
        t = (re.search(r"\btype\s*=\s*[\"']?([^\"'\s>]*)", attrs, re.I) or (None, ""))[1].lower()
        if t in HASHED_TYPES:
            h = "'sha256-" + sha256b64(body) + "'"
            if h not in out:
                out.append(h)
    return out


def outside_scripts(html):
    """`html` with the text of every <script> element blanked out (same length, so offsets still match):
    markup searches then cannot hit a string that merely sits inside a script."""
    return SCRIPT_RE.sub(lambda m: m.group(0)[:m.start(2) - m.start(0)] + " " * len(m.group(2)) + m.group(0)[m.end(2) - m.start(0):], html)


def csp_meta(html):
    """The first CSP meta of the markup: (start, end, quote, content, matched content attribute) or None."""
    mm = CSP_RE.search(outside_scripts(html))
    if not mm:
        return None
    tag = html[mm.start():mm.end()]
    cm = re.search(r"content=(\"([^\"]*)\"|'([^']*)')", tag, re.I)
    if not cm:
        return None
    return mm.start(), mm.end(), cm.group(1)[0], (cm.group(2) if cm.group(2) is not None else cm.group(3)), cm.group(0)


def _with_content(html, meta, content):
    start, end, q, _old, attr = meta
    return html[:start] + html[start:end].replace(attr, "content=" + q + content + q) + html[end:]


def refresh_csp(html):
    """Make the hash list of script-src exactly the set of inline scripts (same rule as `fff-kit fixcsp`). Next to
    'unsafe-inline' no hash is kept (a hash makes the browser ignore 'unsafe-inline'). A page without CSP or without
    script-src is left alone."""
    meta = csp_meta(html)
    if not meta:
        return html
    content = meta[3]
    sm = re.search(r"(^|;\s*)script-src([^;]*)", content)
    if not sm:
        return html
    if "'unsafe-inline'" in sm.group(2):
        new_dir = "script-src" + re.sub(r"\s*'sha(?:256|384|512)-[^']+'", "", sm.group(2))
    else:
        kept = re.sub(r"\s*'sha256-[^']+'", "", sm.group(2)).strip()
        new_dir = "script-src" + (" " + kept if kept else "") + "".join(" " + h for h in script_hashes(html))
    new_content = content[:sm.start()] + sm.group(1) + new_dir + content[sm.end():]
    return html if new_content == content else _with_content(html, meta, new_content)


def csp_problems(html):
    """Why the CSP of a page would not run its scripts, or lists hashes of scripts that are gone (empty list = fine)."""
    meta = csp_meta(html)
    if not meta:
        return ["no Content-Security-Policy meta"]
    sm = re.search(r"(^|;\s*)script-src([^;]*)", meta[3])
    if not sm:
        return ["CSP without script-src"]
    if "'unsafe-inline'" in sm.group(2):
        return []
    have, want = re.findall(r"'sha256-[^']+'", sm.group(2)), script_hashes(html)
    out = []
    miss = [h for h in want if h not in have]
    extra = [h for h in dict.fromkeys(have) if h not in want]
    if miss:
        out.append(f"{len(miss)} inline script(s) without a hash in script-src (the browser blocks them): " + ", ".join(h[1:22] + "..." for h in miss))
    if extra:
        out.append(f"{len(extra)} hash(es) in script-src without a matching inline script (stale): " + ", ".join(h[1:22] + "..." for h in extra))
    return out


def extract_kit(html):
    """The kit block as `fff-kit apply` writes it (from "\\n<!--fff:kit:start" to "<!--fff:kit:end-->"), or None."""
    if html.count("<!--fff:kit:start") != 1 or html.count("<!--fff:kit:end-->") != 1:
        return None
    m = KIT_RE.search(html)
    return m.group(0) if m else None


def drop_compat(html):
    """Remove the stand-alone compat layer (<!--fff:compat:...-->): the kit block carries its own copy of it."""
    return COMPAT_RE.sub("", html)


def place_kit(html, block):
    """Replace the kit block of the page, or insert it right after the CSP meta (so the policy governs the kit's own
    inline scripts too), or after <meta charset>."""
    if KIT_RE.search(html):
        return KIT_RE.sub(lambda _m: block, html, count=1)
    meta = csp_meta(html)
    i = meta[1] if meta else -1
    if i < 0:
        mm = re.search(r"<meta\b[^>]*\bcharset\s*=[^>]*>", outside_scripts(html), re.I)
        i = mm.end() if mm else -1
    if i < 0:
        raise SystemExit("fff_shell: no place for the kit block (no CSP meta and no <meta charset>)")
    return html[:i] + block + html[i:]


# ---- fff-info: the fields that can be recomputed without the hub's static analysis ----
def _decode_entities(s):
    named = {"amp": "&", "lt": "<", "gt": ">", "quot": '"', "apos": "'", "nbsp": " "}

    def sub(m):
        e = m.group(1).lower()
        if e in named:
            return named[e]
        try:
            return chr(int(e[2:], 16) if e[1] == "x" else int(e[1:]))
        except (ValueError, OverflowError):
            return m.group(0)
    return re.sub(r"&(#x?[0-9a-f]+|amp|lt|gt|quot|apos|nbsp);", sub, s, flags=re.I)


def meta_content(html, name):
    m = re.search(rf"<meta\b[^>]*\bname=[\"']{name}[\"'][^>]*>", html, re.I)
    c = m and re.search(r"\bcontent=(\"([^\"]*)\"|'([^']*)')", m.group(0), re.I)
    return (c.group(2) if c.group(2) is not None else c.group(3)) if c else ""


def title_of(html):
    doc = re.sub(r"<!--[\s\S]*?-->", "", re.sub(r"<(script|style)\b[^>]*>[\s\S]*?</\1\s*>", "", html, flags=re.I))
    m = re.search(r"<title[^>]*>([\s\S]*?)</title>", doc, re.I)
    return _decode_entities(re.sub(r"<[^>]+>", "", m.group(1))).strip() if m else ""


def csp_summary(html):
    meta = csp_meta(html)
    if not meta:
        return {"present": False}
    dirs = {}
    for part in meta[3].split(";"):
        t = part.strip()
        if t:
            name, *src = t.split()
            dirs[name.lower()] = src
    out = {}
    for k, v in dirs.items():
        hashes = [t for t in v if re.match(r"'sha(256|384|512)-", t)]
        rest = [t for t in v if not re.match(r"'sha(256|384|512)-", t)]
        out[k] = " ".join(rest + ([f"sha256×{len(hashes)}"] if hashes else [])) or "''"
    ss = dirs.get("script-src") or dirs.get("default-src") or []
    return {"present": True, "directives": out,
            "scriptInline": "unsafe-inline" if "'unsafe-inline'" in ss else "none" if "'none'" in ss else "hash" if any(t.startswith("'sha") for t in ss) else "nerestricționat",
            "connect": " ".join(dirs.get("connect-src") or dirs.get("default-src") or ["(nerestricționat)"])}


def info_for(html, base, cfg, kit):
    """The fff-info object: starts from app.json (the hub's last `fff-kit info`: network hosts, permissions, storage keys,
    features, found by static analysis of the code) and refreshes what shows in the page itself: name, version, date,
    description, CSP summary, the kit, plus the fields of fff.config.json (quality scores, exceptions)."""
    info = json.loads(json.dumps(base))
    info["schema"] = info.get("schema") or 1
    info["name"] = title_of(html)
    info["version"] = meta_content(html, "application-version")
    info["updated"] = meta_content(html, "last-updated")
    info["description"] = _decode_entities(meta_content(html, "description"))
    info["csp"] = csp_summary(html)
    mods = re.search(r"<!--fff:kit:start[^>]*\bmodules=([a-z0-9,]+(?:-[a-z0-9,]+)*)", kit or "")
    ver = re.search(r'<script id="fff-kit">/\* fff-kit ([0-9.]+) \*/', kit or "")
    if mods and ver:
        info["kit"] = {"version": ver.group(1), "modules": mods.group(1).split(",")}
        info["features"] = {**(info.get("features") or {}), "modules": mods.group(1).split(",")}
    for k, v in (cfg or {}).items():
        if k not in RESERVED:
            info[k] = v
    return info


def canonicalize(s):
    return re.sub(r'"sha256":"[0-9a-f]*"', '"sha256":""', re.sub(r'data-fff-hash="[0-9a-f]*"', 'data-fff-hash=""', s))


def _json_for_html(obj):
    return json.dumps(obj, ensure_ascii=False, separators=(",", ":")).replace("<", "\\u003c").replace("\u2028", "\\u2028").replace("\u2029", "\\u2029")


def _sha256_hex(s):
    return hashlib.sha256(s.encode("utf-8")).hexdigest()


def stamp(html0, info):
    """Put the fff-info block after the kit block and data-fff-hash on <html>. sizeBytes shows up in the file (its digits):
    a fixed point. The SHA-256 is over the canonical form (hash fields empty), exactly as `fff-kit info` and the page's
    own verifier compute it. Returns (page, info)."""
    html = INFO_RE.sub("", html0)
    if not re.search(r"<html\b[^>]*>", html, re.I):
        raise SystemExit("fff_shell: no <html> tag")

    def set_hash(h, v):
        def sub(m):
            a = m.group(1)
            if re.search(r"\bdata-fff-hash=", a):
                return re.sub(r'data-fff-hash="[0-9a-f]*"', f'data-fff-hash="{v}"', m.group(0))
            a = re.sub(r"\s*/$", "", a)
            return f'<html{a} data-fff-hash="{v}">'
        return re.sub(r"<html\b([^>]*)>", sub, h, count=1, flags=re.I)

    def place(h, obj):
        block = f'\n<!--fff:info:start-->\n<script type="application/json" id="fff-info">{_json_for_html(obj)}</script>\n<!--fff:info:end-->'
        m = re.search(r"<!--fff:kit:end-->", h)
        if m:
            i = m.end()
        else:
            meta = csp_meta(h)
            i = meta[1] if meta else h.index("<head>") + 6
        return h[:i] + block + h[i:]

    html = set_hash(html, "")
    size, canon = 0, ""
    for _ in range(10):
        info["sizeBytes"], info["sha256"] = size, ""
        canon = place(html, info)
        calc = len(canon.encode("utf-8")) + 128   # the two 64-hex fields (attribute and JSON) join the canonical form
        if calc == size:
            break
        size, canon = calc, ""
    if not canon:
        raise SystemExit("fff_shell: sizeBytes does not converge")
    digest = _sha256_hex(canonicalize(canon))
    info["sha256"] = digest
    out = place(set_hash(html, digest), info)
    if len(out.encode("utf-8")) != info["sizeBytes"] or _sha256_hex(canonicalize(out)) != digest:
        raise SystemExit("fff_shell: the integrity stamp is not self-consistent")
    return out, info


INFO_SCRIPT_RE = re.compile(r'<script type="application/json" id="fff-info">([\s\S]*?)</script>')


def embedded_info(html):
    """The fff-info object embedded in a page, or None (no block, or not valid JSON)."""
    m = INFO_SCRIPT_RE.search(html)
    try:
        return json.loads(m.group(1)) if m else None
    except ValueError:
        return None


def stamp_problems(html):
    """Is the stamp of an existing page right? (empty list = yes)"""
    if not INFO_SCRIPT_RE.search(html):
        return ["no fff-info block"]
    info = embedded_info(html)
    if info is None:
        return ["fff-info is not valid JSON"]
    out = []
    declared = (re.search(r'<html\b[^>]*\bdata-fff-hash="([0-9a-f]*)"', html, re.I) or (None, ""))[1]
    calc = _sha256_hex(canonicalize(html))
    if declared != calc:
        out.append(f"data-fff-hash is stale (declared {declared[:12] or '-'}..., computed {calc[:12]}...)")
    if info.get("sha256") != calc:
        out.append(f"fff-info sha256 is stale (declared {str(info.get('sha256'))[:12]}..., computed {calc[:12]}...)")
    if info.get("sizeBytes") != len(html.encode("utf-8")):
        out.append(f"fff-info sizeBytes ({info.get('sizeBytes')}) is not the file size ({len(html.encode('utf-8'))})")
    return out


def app_json(info):
    return json.dumps(info, ensure_ascii=False, indent=2) + "\n"
