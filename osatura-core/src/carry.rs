// SPDX-License-Identifier: MPL-2.0
// Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio)
//! Exported files that carry their own source, and a way to prove an export.
//!
//! A GIF, PNG, APNG or HTML export can hold the project it was rendered from, compressed, in a place the format
//! reserves for application data, so the file can be opened again as an editable project (`extract`) and anyone
//! can render it again and compare the bytes (`verify`).
//!
//! Written from the public format texts and from nothing else: the GIF89a Application Extension (section 26 of
//! the CompuServe specification), the PNG chunk layout and naming rules (W3C PNG, sections 5.3 and 5.4: an
//! ancillary, private, safe-to-copy chunk named `osRc`), the CRC-32 of the same specification (Annex D), and
//! RFC 1950 (zlib) through the `flate2` crate. In HTML the block is a `<script type="application/x-osatura-source">`
//! element holding base64 text, placed before `</body>`.
//!
//! What this does not do: it does not sign anything (a carried source proves the file can be reproduced from that
//! source by this engine version, not who made it), it does not cover video, Lottie, glTF or SVG exports, exports
//! made with `--shutter`, or HTML exports with embedded audio (those are refused by the caller), and `verify` is
//! exact only as far as the renderer is deterministic on the machine that runs it (see docs/LIMITATIONS.md L-26).
//! The embedded project includes everything in the project file; do not embed a source you do not want to publish.

use crate::engine::Engine;
use crate::project::Project;
use crate::vcs::sha256_hex;
use std::io::{Read, Write};

/// Block identifier, also the version of the layout below.
const MAGIC: &[u8; 12] = b"OSATURA-SRC1";
/// GIF application identifier (8 bytes) + authentication code (3 bytes).
const GIF_APP: &[u8; 11] = b"OSATURA1SRC";
const PNG_CHUNK: &[u8; 4] = b"osRc";
const HTML_OPEN: &str = "<script type=\"application/x-osatura-source\">";
/// Largest project text accepted when reading a carried block (a guard against decompression bombs).
pub const MAX_SOURCE_BYTES: usize = 256 * 1024 * 1024;

/// The kind of file a block was embedded in (decides how `verify` renders again).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Gif,
    Apng,
    /// Sprite sheet with this many columns (0 = automatic).
    Sheet(u32),
    Html,
}

impl Kind {
    fn tag(self) -> String {
        match self {
            Kind::Gif => "gif".into(),
            Kind::Apng => "apng".into(),
            Kind::Sheet(c) => format!("sheet:{c}"),
            Kind::Html => "html".into(),
        }
    }
    fn parse(s: &str) -> Result<Kind, String> {
        match s {
            "gif" => Ok(Kind::Gif),
            "apng" => Ok(Kind::Apng),
            "html" => Ok(Kind::Html),
            _ => s
                .strip_prefix("sheet:")
                .and_then(|c| c.parse().ok())
                .map(Kind::Sheet)
                .ok_or_else(|| format!("unknown carried export kind '{s}'")),
        }
    }
}

/// What a carried block says.
#[derive(Clone, Debug, PartialEq)]
pub struct Carried {
    pub kind: Kind,
    /// Render scale of the export.
    pub scale: f32,
    /// Version of the engine that wrote the file.
    pub engine: String,
    /// File name of the sprite sheet image as written into its atlas (sheets only; empty otherwise).
    pub image_name: String,
    /// SHA-256 of the project text, as recorded in the block.
    pub sha256: String,
    /// The project file text, byte for byte as it was read at export time.
    pub source: String,
}

/// The engine version recorded in new blocks.
pub fn engine_version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

fn pack(kind: Kind, scale: f32, image_name: &str, source: &str) -> Result<Vec<u8>, String> {
    if image_name.contains('\n') {
        return Err("the image name contains a line break".into());
    }
    let mut z = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::best());
    z.write_all(source.as_bytes()).map_err(|e| e.to_string())?;
    let packed = z.finish().map_err(|e| e.to_string())?;
    // a text header of `key=value` lines, an empty line, then the zlib stream
    let head = format!(
        "kind={}\nscale={}\nengine={}\nimage={}\nsha256={}\nlength={}\n\n",
        kind.tag(),
        f32::to_bits(scale),
        engine_version(),
        image_name,
        sha256_hex(source.as_bytes()),
        source.len()
    );
    let mut out = MAGIC.to_vec();
    out.push(b'\n');
    out.extend_from_slice(head.as_bytes());
    out.extend_from_slice(&packed);
    Ok(out)
}

fn unpack(block: &[u8]) -> Result<Carried, String> {
    let rest = block.strip_prefix(MAGIC.as_slice()).and_then(|r| r.strip_prefix(b"\n")).ok_or("not an OSATURA source block (or a newer layout)")?;
    let split = rest.windows(2).position(|w| w == b"\n\n").ok_or("the source block has no header end")?;
    let head = std::str::from_utf8(&rest[..split]).map_err(|_| "the source block header is not text")?;
    let field = |k: &str| head.lines().find_map(|l| l.strip_prefix(k).and_then(|v| v.strip_prefix('='))).ok_or_else(|| format!("the source block has no '{k}' field"));
    let kind = Kind::parse(field("kind")?)?;
    let scale = f32::from_bits(field("scale")?.parse::<u32>().map_err(|_| "bad scale field")?);
    if !scale.is_finite() || scale <= 0.0 {
        return Err("the recorded scale is not a positive number".into());
    }
    let length: usize = field("length")?.parse().map_err(|_| "bad length field")?;
    if length > MAX_SOURCE_BYTES {
        return Err(format!("the carried source claims {length} bytes, over the {MAX_SOURCE_BYTES}-byte limit"));
    }
    let mut text = Vec::new();
    flate2::read::ZlibDecoder::new(&rest[split + 2..]).take(length as u64 + 1).read_to_end(&mut text).map_err(|e| format!("the carried source does not decompress: {e}"))?;
    if text.len() != length {
        return Err(format!("the carried source is {} bytes, the block says {length}", text.len()));
    }
    let sha = field("sha256")?.to_string();
    if sha256_hex(&text) != sha {
        return Err("the carried source does not match its recorded SHA-256 (the block was altered or damaged)".into());
    }
    Ok(Carried {
        kind,
        scale,
        engine: field("engine")?.to_string(),
        image_name: field("image")?.to_string(),
        sha256: sha,
        source: String::from_utf8(text).map_err(|_| "the carried source is not UTF-8 text")?,
    })
}

/// CRC-32 as PNG defines it (polynomial 0xEDB88320, bit-reflected, initial and final XOR 0xFFFFFFFF).
pub fn crc32(data: &[u8]) -> u32 {
    let mut c = 0xFFFF_FFFFu32;
    for &b in data {
        c ^= b as u32;
        for _ in 0..8 {
            c = if c & 1 != 0 { 0xEDB8_8320 ^ (c >> 1) } else { c >> 1 };
        }
    }
    !c
}

const PNG_SIG: &[u8; 8] = b"\x89PNG\r\n\x1a\n";

/// Byte ranges `(start, end, type)` of every chunk of a PNG file.
fn png_chunks(file: &[u8]) -> Result<Vec<(usize, usize, [u8; 4])>, String> {
    if !file.starts_with(PNG_SIG) {
        return Err("not a PNG file".into());
    }
    let mut at = 8;
    let mut out = Vec::new();
    while at < file.len() {
        let head = file.get(at..at + 8).ok_or("the PNG file ends inside a chunk header")?;
        let len = u32::from_be_bytes([head[0], head[1], head[2], head[3]]) as usize;
        let end = at.checked_add(12 + len).filter(|e| *e <= file.len()).ok_or("the PNG file ends inside a chunk")?;
        let ty = [head[4], head[5], head[6], head[7]];
        out.push((at, end, ty));
        at = end;
        if &ty == b"IEND" {
            break;
        }
    }
    Ok(out)
}

fn embed_png(file: &[u8], block: &[u8]) -> Result<Vec<u8>, String> {
    let chunks = png_chunks(file)?;
    let iend = chunks.iter().find(|c| &c.2 == b"IEND").ok_or("the PNG file has no IEND chunk")?.0;
    if chunks.iter().any(|c| &c.2 == PNG_CHUNK) {
        return Err("the file already carries a source".into());
    }
    let len = u32::try_from(block.len()).map_err(|_| "the source is too large for one PNG chunk")?;
    let mut out = file[..iend].to_vec();
    out.extend_from_slice(&len.to_be_bytes());
    let mut body = PNG_CHUNK.to_vec();
    body.extend_from_slice(block);
    out.extend_from_slice(&body);
    out.extend_from_slice(&crc32(&body).to_be_bytes());
    out.extend_from_slice(&file[iend..]);
    Ok(out)
}

fn extract_png(file: &[u8]) -> Result<Vec<u8>, String> {
    let chunks = png_chunks(file)?;
    let (s, e, _) = *chunks.iter().find(|c| &c.2 == PNG_CHUNK).ok_or("this PNG file carries no OSATURA source")?;
    let body = &file[s + 4..e - 4];
    if crc32(body).to_be_bytes() != file[e - 4..e] {
        return Err("the source chunk fails its CRC".into());
    }
    Ok(body[4..].to_vec())
}

/// Walks the blocks of a GIF file; returns the offset of the trailer and of our application block, if any.
fn gif_scan(file: &[u8]) -> Result<(usize, Option<(usize, usize)>), String> {
    if !(file.starts_with(b"GIF89a") || file.starts_with(b"GIF87a")) {
        return Err("not a GIF file".into());
    }
    let bad = || "the GIF file ends early".to_string();
    let table = |flags: u8| if flags & 0x80 != 0 { 3usize << ((flags & 7) + 1) } else { 0 };
    let mut at = 13 + table(*file.get(10).ok_or_else(bad)?);
    let skip_sub = |mut p: usize| -> Result<usize, String> {
        loop {
            let n = *file.get(p).ok_or_else(bad)? as usize;
            p += 1 + n;
            if n == 0 {
                return Ok(p);
            }
        }
    };
    let mut ours = None;
    loop {
        match *file.get(at).ok_or_else(bad)? {
            0x3B => return Ok((at, ours)),
            0x2C => {
                let flags = *file.get(at + 9).ok_or_else(bad)?;
                at = skip_sub(at + 10 + table(flags) + 1)?;
            }
            0x21 => {
                let label = *file.get(at + 1).ok_or_else(bad)?;
                let end = skip_sub(at + 2)?;
                if label == 0xFF && file.get(at + 2..at + 14) == Some(&[&[11u8][..], GIF_APP].concat()[..]) {
                    ours = Some((at, end));
                }
                at = end;
            }
            b => return Err(format!("unexpected GIF block 0x{b:02X} at byte {at}")),
        }
    }
}

fn embed_gif(file: &[u8], block: &[u8]) -> Result<Vec<u8>, String> {
    let (trailer, ours) = gif_scan(file)?;
    if ours.is_some() {
        return Err("the file already carries a source".into());
    }
    let mut out = file[..trailer].to_vec();
    out.extend_from_slice(&[0x21, 0xFF, 11]);
    out.extend_from_slice(GIF_APP);
    for part in block.chunks(255) {
        out.push(part.len() as u8);
        out.extend_from_slice(part);
    }
    out.push(0);
    out.extend_from_slice(&file[trailer..]);
    Ok(out)
}

fn extract_gif(file: &[u8]) -> Result<Vec<u8>, String> {
    let (_, ours) = gif_scan(file)?;
    let (s, e) = ours.ok_or("this GIF file carries no OSATURA source")?;
    let mut p = s + 14;
    let mut out = Vec::new();
    while p < e {
        let n = file[p] as usize;
        if n == 0 {
            break;
        }
        out.extend_from_slice(&file[p + 1..p + 1 + n]);
        p += 1 + n;
    }
    Ok(out)
}

fn embed_html(file: &[u8], block: &[u8]) -> Result<Vec<u8>, String> {
    let text = std::str::from_utf8(file).map_err(|_| "the HTML file is not UTF-8")?;
    if text.contains(HTML_OPEN) {
        return Err("the file already carries a source".into());
    }
    let at = text.rfind("</body>").ok_or("the HTML file has no </body>")?;
    Ok(format!("{}{HTML_OPEN}{}</script>\n{}", &text[..at], crate::base64::encode(block), &text[at..]).into_bytes())
}

fn extract_html(file: &[u8]) -> Result<Vec<u8>, String> {
    let text = std::str::from_utf8(file).map_err(|_| "the HTML file is not UTF-8")?;
    let s = text.rfind(HTML_OPEN).ok_or("this HTML file carries no OSATURA source")? + HTML_OPEN.len();
    let e = text[s..].find("</script>").ok_or("the source element is not closed")? + s;
    crate::base64::decode(text[s..e].trim())
}

/// Returns `file` with the project text `source` embedded. `kind` must match the file format.
pub fn embed(file: &[u8], kind: Kind, scale: f32, image_name: &str, source: &str) -> Result<Vec<u8>, String> {
    if source.len() > MAX_SOURCE_BYTES {
        return Err(format!("the project is {} bytes, over the {MAX_SOURCE_BYTES}-byte limit for a carried source", source.len()));
    }
    let block = pack(kind, scale, image_name, source)?;
    match kind {
        Kind::Gif => embed_gif(file, &block),
        Kind::Apng | Kind::Sheet(_) => embed_png(file, &block),
        Kind::Html => embed_html(file, &block),
    }
}

/// Reads the carried source of a GIF, PNG, APNG or HTML file.
pub fn extract(file: &[u8]) -> Result<Carried, String> {
    let block = if file.starts_with(b"GIF8") {
        extract_gif(file)?
    } else if file.starts_with(PNG_SIG) {
        extract_png(file)?
    } else {
        extract_html(file)?
    };
    unpack(&block)
}

/// The outcome of rendering a file's carried source again.
#[derive(Clone, Debug, PartialEq)]
pub struct Verdict {
    /// The file equals the new render byte for byte.
    pub identical: bool,
    /// The file was written by this engine version (a different version may legitimately render differently).
    pub same_engine: bool,
    pub engine: String,
    pub sha256: String,
    pub file_bytes: usize,
    pub rendered_bytes: usize,
    /// Offset of the first differing byte, when the two differ.
    pub first_difference: Option<usize>,
}

/// Renders the carried source of `file` again, with the recorded kind and scale, embeds the same source and
/// compares the result with `file` byte for byte. HTML files are refused: the player may embed audio read from
/// outside the project, which the block does not carry.
pub fn verify(file: &[u8]) -> Result<Verdict, String> {
    let c = extract(file)?;
    let project = Project::from_json(&c.source).map_err(|e| format!("the carried source is not a project: {e}"))?;
    let engine = Engine::new(project).map_err(|e| format!("the carried source does not validate: {}", e.join("; ")))?;
    let fresh = match c.kind {
        Kind::Gif => crate::export::gif_bytes(&engine, c.scale)?,
        Kind::Apng => crate::open_formats::apng_bytes(&engine, c.scale)?,
        Kind::Sheet(cols) => crate::open_formats::spritesheet(&engine, c.scale, cols as usize, &c.image_name)?.0,
        Kind::Html => return Err("an HTML export can be opened again (extract-source) but not verified: the player may hold audio that the carried source does not".into()),
    };
    let fresh = embed(&fresh, c.kind, c.scale, &c.image_name, &c.source)?;
    let first = file.iter().zip(&fresh).position(|(a, b)| a != b).or((file.len() != fresh.len()).then_some(file.len().min(fresh.len())));
    Ok(Verdict {
        identical: first.is_none(),
        same_engine: c.engine == engine_version(),
        engine: c.engine,
        sha256: c.sha256,
        file_bytes: file.len(),
        rendered_bytes: fresh.len(),
        first_difference: first,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::demo;

    fn small() -> (String, Engine) {
        let mut p = demo::project();
        p.frames = 4;
        let text = p.to_json_pretty();
        (text.clone(), Engine::new(Project::from_json(&text).unwrap()).unwrap())
    }

    #[test]
    fn crc32_matches_the_published_check_value() {
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
        assert_eq!(crc32(b""), 0);
    }

    #[test]
    fn gif_round_trip_and_verify() {
        let (text, e) = small();
        let plain = crate::export::gif_bytes(&e, 0.25).unwrap();
        let with = embed(&plain, Kind::Gif, 0.25, "", &text).unwrap();
        assert!(with.len() > plain.len());
        // still a GIF any decoder reads, with the same frames
        let frames = |b: &[u8]| {
            let mut d = gif::DecodeOptions::new();
            d.set_color_output(gif::ColorOutput::RGBA);
            let mut r = d.read_info(std::io::Cursor::new(b.to_vec())).unwrap();
            let mut v = Vec::new();
            while let Some(f) = r.read_next_frame().unwrap() {
                v.push(f.buffer.to_vec());
            }
            v
        };
        assert_eq!(frames(&plain), frames(&with));
        let c = extract(&with).unwrap();
        assert_eq!(c.source, text);
        assert_eq!((c.kind, c.scale), (Kind::Gif, 0.25));
        let v = verify(&with).unwrap();
        assert!(v.identical && v.same_engine, "{v:?}");
        assert!(embed(&with, Kind::Gif, 0.25, "", &text).unwrap_err().contains("already"));
        assert!(extract(&plain).unwrap_err().contains("carries no"));
    }

    #[test]
    fn a_changed_pixel_or_a_changed_source_is_caught() {
        let (text, e) = small();
        let with = embed(&crate::export::gif_bytes(&e, 0.25).unwrap(), Kind::Gif, 0.25, "", &text).unwrap();
        // a GIF rendered from a different project, carrying the original source
        let mut p2 = Project::from_json(&text).unwrap();
        p2.width += 8.0;
        let forged = embed(&crate::export::gif_bytes(&Engine::new(p2).unwrap(), 0.25).unwrap(), Kind::Gif, 0.25, "", &text).unwrap();
        let v = verify(&forged).unwrap();
        assert!(!v.identical && v.first_difference.is_some());
        // damage inside the carried block
        let (_, ours) = gif_scan(&with).unwrap();
        let mut broken = with.clone();
        let mid = (ours.unwrap().0 + ours.unwrap().1) / 2;
        broken[mid] ^= 0x55;
        assert!(extract(&broken).is_err());
    }

    #[test]
    fn png_sheet_and_apng_round_trip_and_verify() {
        let (text, e) = small();
        let (sheet, _) = crate::open_formats::spritesheet(&e, 0.25, 2, "s.png").unwrap();
        let with = embed(&sheet, Kind::Sheet(2), 0.25, "s.png", &text).unwrap();
        assert!(png::Decoder::new(std::io::Cursor::new(with.clone())).read_info().is_ok());
        assert_eq!(extract(&with).unwrap().source, text);
        assert!(verify(&with).unwrap().identical);
        let ap = embed(&crate::open_formats::apng_bytes(&e, 0.25).unwrap(), Kind::Apng, 0.25, "", &text).unwrap();
        assert!(verify(&ap).unwrap().identical);
        // a wrong CRC is refused
        let mut bad = with.clone();
        let chunks = png_chunks(&bad).unwrap();
        let (_, end, _) = *chunks.iter().find(|c| &c.2 == PNG_CHUNK).unwrap();
        bad[end - 1] ^= 1;
        assert!(extract(&bad).unwrap_err().contains("CRC"));
    }

    #[test]
    fn html_round_trip_and_no_verify() {
        let (text, e) = small();
        let with = embed(crate::export::html_player(&e).as_bytes(), Kind::Html, 1.0, "", &text).unwrap();
        assert_eq!(extract(&with).unwrap().source, text);
        assert!(verify(&with).unwrap_err().contains("audio"));
    }

    #[test]
    fn truncated_and_random_input_never_panics() {
        let (text, e) = small();
        let with = embed(&crate::export::gif_bytes(&e, 0.25).unwrap(), Kind::Gif, 0.25, "", &text).unwrap();
        for cut in (0..with.len()).step_by(with.len() / 97 + 1) {
            let _ = extract(&with[..cut]);
        }
        let mut s = 0x9E37_79B9u32;
        for _ in 0..300 {
            let junk: Vec<u8> = (0..64).map(|_| { s ^= s << 13; s ^= s >> 17; s ^= s << 5; s as u8 }).collect();
            let _ = extract(&junk);
            let _ = extract(&[b"GIF89a".as_slice(), &junk].concat());
            let _ = extract(&[PNG_SIG.as_slice(), &junk].concat());
            let _ = unpack(&[MAGIC.as_slice(), b"\n", &junk].concat());
        }
    }

    /// Flip, insert and delete bytes of valid carriers (GIF, PNG, HTML) many times: nothing may panic, and a changed
    /// carrier that still extracts must give exactly the original source (the checksum) or an error, never other text.
    #[test]
    fn mutated_carriers_never_panic_and_never_give_other_text() {
        let (text, e) = small();
        let carriers = [
            embed(&crate::export::gif_bytes(&e, 0.25).unwrap(), Kind::Gif, 0.25, "", &text).unwrap(),
            embed(&crate::export::html_player(&e).into_bytes(), Kind::Html, 1.0, "", &text).unwrap(),
            embed(&crate::open_formats::apng_bytes(&e, 0.25).unwrap(), Kind::Apng, 0.25, "", &text).unwrap(),
        ];
        let mut st = 0x1234_5678_9ABC_DEF1u64;
        let mut next = move || {
            st ^= st << 13;
            st ^= st >> 7;
            st ^= st << 17;
            st
        };
        for c in carriers.iter() {
            for _ in 0..400 {
                let mut m = c.clone();
                for _ in 0..(1 + next() % 4) {
                    let at = (next() as usize) % m.len().max(1);
                    match next() % 3 {
                        0 => m[at] ^= 1 << (next() % 8),
                        1 => m.insert(at, next() as u8),
                        _ => {
                            m.remove(at);
                        }
                    }
                    if m.is_empty() {
                        m.push(0);
                    }
                }
                if let Ok(got) = extract(&m) {
                    assert_eq!(got.source, text, "a damaged carrier gave different text");
                }
                let _ = verify(&m);
            }
        }
    }
}
