// SPDX-License-Identifier: MPL-2.0
// Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio)
//! An animation in words and in raised lines: a description track and a tactile frame.
//!
//! Own design. Both outputs are computed from the evaluated frames by fixed rules, with no language model and no
//! randomness, so the same project always gives the same text and the same drawing.
//!
//! **Description** ([`describe`]). The timeline is cut wherever the set of things that move changes; each piece
//! becomes one cue that names, in order of how far they travel, up to three bones whose tips move ("`arm` moves up
//! and to the right", "`tail` swings back and forth"), layers that fade in or out, and camera moves. A piece in
//! which nothing moves is a hold. [`to_webvtt`] writes the cues in the W3C WebVTT text format (header line `WEBVTT`,
//! cue timings `hh:mm:ss.ttt --> hh:mm:ss.ttt`), which video players accept as a `kind="descriptions"` track next
//! to an exported `.mp4` or `.webm`.
//!
//! **Tactile frame** ([`tactile_svg`]). One frame as outlines only: black strokes of one width on white, no fills,
//! no gradients, shapes smaller than a fingertip left out, sized in millimetres for printing on swell paper or
//! for an embosser that accepts SVG.
//!
//! What this is not: the text uses the project's own bone and layer names, so it is as good as those names; it
//! describes movement, not meaning (it cannot say "she waves"); the wording is English only; and neither output has
//! been tried with blind readers, checked against a tactile-graphics standard, or printed on real swell paper.

use crate::engine::{Engine, Frame, NodeKind};
use crate::math::Vec2;

#[derive(Clone, Debug, PartialEq, serde::Serialize)]
pub struct Cue {
    pub from_frame: u32,
    /// Exclusive end.
    pub to_frame: u32,
    pub start_seconds: f32,
    pub end_seconds: f32,
    pub text: String,
}

#[derive(Clone, Debug, PartialEq, serde::Serialize)]
pub struct Description {
    /// One sentence about the whole piece: size, length and the visible layers.
    pub summary: String,
    pub cues: Vec<Cue>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DescribeOptions {
    /// Shortest cue, seconds: shorter pieces are merged into a neighbour.
    pub min_seconds: f32,
    /// A tip counts as moving when it covers more than this share of the stage diagonal per second.
    pub move_share: f32,
}

impl Default for DescribeOptions {
    fn default() -> Self {
        DescribeOptions { min_seconds: 0.5, move_share: 0.02 }
    }
}

fn direction(d: Vec2, diag: f32) -> Option<String> {
    let (ax, ay) = (d.x.abs(), d.y.abs());
    if (ax * ax + ay * ay).sqrt() < 0.02 * diag {
        return None;
    }
    // stage y grows downward
    let h = if d.x > 0.0 { "right" } else { "left" };
    let v = if d.y > 0.0 { "down" } else { "up" };
    Some(if ax > 2.5 * ay {
        format!("to the {h}")
    } else if ay > 2.5 * ax {
        v.to_string()
    } else {
        format!("{v} and to the {h}")
    })
}

fn amount(dist: f32, diag: f32) -> &'static str {
    let s = dist / diag;
    if s < 0.05 {
        " slightly"
    } else if s > 0.3 {
        " far"
    } else {
        ""
    }
}

fn list(items: &[String]) -> String {
    match items.len() {
        0 => String::new(),
        1 => items[0].clone(),
        2 => format!("{} and {}", items[0], items[1]),
        _ => format!("{}, and {}", items[..items.len() - 1].join(", "), items[items.len() - 1]),
    }
}

/// Top-level layer names and their opacity (0 when hidden) in one frame.
fn layer_levels(f: &Frame) -> Vec<(String, f32)> {
    f.roots.iter().filter_map(|id| f.nodes.get(*id)).map(|n| (n.name.clone(), if n.visible { n.opacity } else { 0.0 })).collect()
}

pub fn describe(e: &Engine, o: &DescribeOptions) -> Result<Description, String> {
    let p = &e.project;
    if p.frames == 0 || !(p.fps.is_finite() && p.fps > 0.0) {
        return Err("the project has no frames to describe".into());
    }
    if !(o.min_seconds.is_finite() && o.min_seconds >= 0.0 && o.move_share.is_finite() && o.move_share > 0.0) {
        return Err("the shortest cue must not be negative and the movement threshold must be positive".into());
    }
    e.check_all_frames_finite()?;
    let diag = (p.width * p.width + p.height * p.height).sqrt().max(1.0);
    let n = p.frames as usize;
    let frames: Vec<Frame> = (0..=n).map(|f| e.evaluate(f as f32)).collect();
    let tips: Vec<Vec<Vec2>> = (0..p.bones.len()).map(|b| frames.iter().map(|f| f.world[b].apply(Vec2::new(p.bones[b].length, 0.0))).collect()).collect();
    let centre = Vec2::new(p.width * 0.5, p.height * 0.5);
    let cam: Vec<(Vec2, f32)> = frames.iter().map(|f| (f.camera.apply(centre), f.camera.x_scale())).collect();
    let per_frame = o.move_share * diag / p.fps;
    // which bones move in the step from frame f to f+1
    let moving = |f: usize| -> Vec<usize> { (0..p.bones.len()).filter(|b| tips[*b][f].distance(tips[*b][f + 1]) > per_frame).collect() };
    let cam_moving = |f: usize| cam[f].0.distance(cam[f + 1].0) > per_frame || (cam[f].1 / cam[f + 1].1.max(1e-6) - 1.0).abs() > 0.01 / p.fps * 10.0;
    // cut where the "anything moves" state or the camera state flips; finer cuts come from merging rules below
    let state: Vec<(bool, bool)> = (0..n).map(|f| (!moving(f).is_empty(), cam_moving(f))).collect();
    let mut cuts = vec![0usize];
    for f in 1..n {
        if state[f] != state[f - 1] {
            cuts.push(f);
        }
    }
    cuts.push(n);
    // merge pieces shorter than the minimum into the previous one
    let min_frames = (o.min_seconds * p.fps).ceil() as usize;
    let mut pieces: Vec<(usize, usize)> = Vec::new();
    for w in cuts.windows(2) {
        match pieces.last_mut() {
            Some(last) if w[1] - w[0] < min_frames || last.1 - last.0 < min_frames => last.1 = w[1],
            _ => pieces.push((w[0], w[1])),
        }
    }
    let mut cues = Vec::new();
    for (a, b) in pieces {
        let mut parts: Vec<String> = Vec::new();
        // bones, by distance travelled in the piece; one per chain of the hierarchy
        let mut travel: Vec<(usize, f32)> = (0..p.bones.len()).map(|bi| (bi, (a..b).map(|f| tips[bi][f].distance(tips[bi][f + 1])).sum::<f32>())).filter(|x| x.1 > per_frame * (b - a) as f32 * 0.5 && x.1 > 0.02 * diag).collect();
        travel.sort_by(|x, y| y.1.total_cmp(&x.1).then(x.0.cmp(&y.0)));
        let parent = |bi: usize| p.bones[bi].parent.as_ref().and_then(|n| p.bones.iter().position(|x| &x.name == n));
        let related = |x: usize, y: usize| {
            let up = |mut c: usize, t: usize| {
                while let Some(q) = parent(c) {
                    if q == t {
                        return true;
                    }
                    c = q;
                }
                false
            };
            up(x, y) || up(y, x)
        };
        let mut named: Vec<usize> = Vec::new();
        for (bi, _) in &travel {
            if named.len() < 3 && !named.iter().any(|k| related(*k, *bi)) {
                named.push(*bi);
            }
        }
        for bi in &named {
            let total = travel.iter().find(|t| t.0 == *bi).map(|t| t.1).unwrap_or(0.0);
            let net = Vec2::new(tips[*bi][b].x - tips[*bi][a].x, tips[*bi][b].y - tips[*bi][a].y);
            let name = &p.bones[*bi].name;
            let net_len = (net.x * net.x + net.y * net.y).sqrt();
            parts.push(match direction(net, diag) {
                // it went somewhere: say where, unless it mostly went to and fro on the way
                Some(d) if net_len > 0.5 * total => format!("{name} moves{} {d}", amount(net_len, diag)),
                Some(d) => format!("{name} swings and ends {d}"),
                None => format!("{name} swings back and forth"),
            });
        }
        let more = travel.iter().filter(|t| !named.iter().any(|k| related(*k, t.0) || *k == t.0)).count();
        if more > 0 {
            parts.push(format!("{more} more part(s) move"));
        }
        // layers fading in or out
        let (la, lb) = (layer_levels(&frames[a]), layer_levels(&frames[b]));
        for ((name, x), (_, y)) in la.iter().zip(&lb) {
            if *x < 0.05 && *y >= 0.5 {
                parts.push(format!("{name} appears"));
            } else if *x >= 0.5 && *y < 0.05 {
                parts.push(format!("{name} disappears"));
            }
        }
        // camera
        let pan = Vec2::new(cam[b].0.x - cam[a].0.x, cam[b].0.y - cam[a].0.y);
        // the picture moving right on screen means the view moved left
        if let Some(d) = direction(Vec2::new(-pan.x, -pan.y), diag) {
            parts.push(format!("the view moves {d}"));
        }
        let zoom = cam[b].1 / cam[a].1.max(1e-6);
        if zoom > 1.1 {
            parts.push("the view zooms in".into());
        } else if zoom < 0.9 {
            parts.push("the view zooms out".into());
        }
        let text = if parts.is_empty() { "Nothing moves.".to_string() } else { let mut t = list(&parts); t.push('.'); let mut c = t.chars(); c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or(t) };
        cues.push(Cue { from_frame: a as u32, to_frame: b as u32, start_seconds: a as f32 / p.fps, end_seconds: b as f32 / p.fps, text });
    }
    let visible: Vec<String> = layer_levels(&frames[0]).into_iter().filter(|l| l.1 >= 0.05).map(|l| l.0).collect();
    let shown = if visible.len() > 8 { format!("{}, and {} more", visible[..8].join(", "), visible.len() - 8) } else { list(&visible) };
    let summary = format!(
        "{}: an animation of {:.1} seconds, {} by {} units{}",
        if p.name.trim().is_empty() { "Untitled" } else { p.name.trim() },
        p.frames as f32 / p.fps,
        p.width,
        p.height,
        if visible.is_empty() { ", with nothing visible at the start.".to_string() } else { format!(". At the start it shows {shown}.") }
    );
    Ok(Description { summary, cues })
}

fn stamp(seconds: f32) -> String {
    let ms = (seconds.max(0.0) as f64 * 1000.0).round() as u64;
    format!("{:02}:{:02}:{:02}.{:03}", ms / 3_600_000, ms / 60_000 % 60, ms / 1000 % 60, ms % 1000)
}

/// The description as a WebVTT file. Cue text never contains the sequence `-->` and has `&`, `<`, `>` escaped,
/// as the format requires.
pub fn to_webvtt(d: &Description) -> String {
    let clean = |s: &str| s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace(['\n', '\r'], " ");
    let mut out = String::from("WEBVTT\n\nNOTE\n");
    out.push_str(&clean(&d.summary));
    out.push_str("\n\n");
    for (i, c) in d.cues.iter().enumerate() {
        // a cue must not have zero length
        let end = if c.end_seconds > c.start_seconds { c.end_seconds } else { c.start_seconds + 0.001 };
        out.push_str(&format!("{}\n{} --> {}\n{}\n\n", i + 1, stamp(c.start_seconds), stamp(end), clean(&c.text)));
    }
    out
}

#[derive(Clone, Debug, PartialEq)]
pub struct TactileOptions {
    /// Printed width of the stage, millimetres.
    pub width_mm: f32,
    /// Line width, millimetres.
    pub line_mm: f32,
    /// Shapes whose larger side is under this many millimetres are left out.
    pub min_mm: f32,
}

impl Default for TactileOptions {
    fn default() -> Self {
        TactileOptions { width_mm: 180.0, line_mm: 1.0, min_mm: 6.0 }
    }
}

#[derive(Clone, Debug, PartialEq, serde::Serialize)]
pub struct TactileReport {
    pub outlines: usize,
    /// Shapes left out because they would print too small to feel.
    pub skipped_small: usize,
    pub width_mm: f32,
    pub height_mm: f32,
    /// Names of the layers that were drawn, bottom to top.
    pub layers: Vec<String>,
}

/// One frame as a line drawing for raised-line printing.
pub fn tactile_svg(e: &Engine, frame: f32, o: &TactileOptions) -> Result<(String, TactileReport), String> {
    let p = &e.project;
    if !(frame.is_finite() && frame >= 0.0 && frame <= p.frames as f32) {
        return Err(format!("frame {frame} is outside 0..{}", p.frames));
    }
    if !(o.width_mm.is_finite() && (20.0..=2000.0).contains(&o.width_mm) && o.line_mm.is_finite() && (0.2..=5.0).contains(&o.line_mm) && o.min_mm.is_finite() && o.min_mm >= 0.0) {
        return Err("the width must be 20..2000 mm, the line 0.2..5 mm and the smallest shape not negative".into());
    }
    let f = e.evaluate_checked(frame)?;
    let k = o.width_mm / p.width.max(1e-6); // millimetres per stage unit
    let height_mm = p.height * k;
    let mut body = String::new();
    let mut report = TactileReport { outlines: 0, skipped_small: 0, width_mm: o.width_mm, height_mm, layers: vec![] };
    // draw order: depth-first from the roots, children bottom to top
    let mut stack: Vec<usize> = f.roots.iter().rev().copied().collect();
    while let Some(id) = stack.pop() {
        let Some(n) = f.nodes.get(id) else { continue };
        if !n.visible || n.opacity < 0.05 {
            continue;
        }
        stack.extend(n.children.iter().rev().copied());
        let mut polys: Vec<(Vec<Vec2>, bool)> = Vec::new();
        if n.kind == NodeKind::Image {
            if let Some(img) = &n.image {
                let (a, s) = (img.origin, img.size);
                polys.push((vec![a, Vec2::new(a.x + s.x, a.y), Vec2::new(a.x + s.x, a.y + s.y), Vec2::new(a.x, a.y + s.y)], true));
            }
        }
        for path in &n.paths {
            polys.push((path.flatten(0.5 / k.max(1e-6)), path.closed));
        }
        let mut drew = false;
        for (pts, closed) in polys {
            let pts: Vec<Vec2> = pts.iter().map(|q| n.world.apply(*q)).filter(|q| q.x.is_finite() && q.y.is_finite()).collect();
            if pts.len() < 2 {
                continue;
            }
            let (mut lo, mut hi) = (pts[0], pts[0]);
            for q in &pts {
                lo = Vec2::new(lo.x.min(q.x), lo.y.min(q.y));
                hi = Vec2::new(hi.x.max(q.x), hi.y.max(q.y));
            }
            if (hi.x - lo.x).max(hi.y - lo.y) * k < o.min_mm {
                report.skipped_small += 1;
                continue;
            }
            let coords: Vec<String> = pts.iter().map(|q| format!("{:.2},{:.2}", q.x * k, q.y * k)).collect();
            body.push_str(&format!("<{} points=\"{}\"/>\n", if closed { "polygon" } else { "polyline" }, coords.join(" ")));
            report.outlines += 1;
            drew = true;
        }
        if drew {
            report.layers.push(n.name.clone());
        }
    }
    let title = crate::svg::esc(&p.name);
    let svg = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w:.2}mm\" height=\"{h:.2}mm\" viewBox=\"0 0 {w:.2} {h:.2}\">\n<title>{title}, frame {frame}, tactile outline</title>\n<desc>Outlines of: {layers}. {skipped} small shape(s) left out.</desc>\n<rect width=\"{w:.2}\" height=\"{h:.2}\" fill=\"#fff\"/>\n<g fill=\"none\" stroke=\"#000\" stroke-width=\"{line}\" stroke-linejoin=\"round\" stroke-linecap=\"round\">\n{body}</g>\n</svg>\n",
        w = o.width_mm,
        h = height_mm,
        layers = crate::svg::esc(&report.layers.join(", ")),
        skipped = report.skipped_small,
        line = o.line_mm,
    );
    Ok((svg, report))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::anim::{Ease, Track};
    use crate::path::VPath;
    use crate::project::{Bone, Channel, Layer, Project, Prop};

    fn scene() -> Project {
        let mut p = Project::new("Wave & <co>", 400.0, 300.0, 24.0, 72);
        p.bones.push(Bone::new("arm", None, 80.0, Vec2::new(200.0, 200.0), 0.0));
        p.bones.push(Bone::new("hand", Some("arm"), 20.0, Vec2::new(80.0, 0.0), 0.0));
        p.layers.push(Layer::vector("body", vec![VPath::polygon("b", &[Vec2::new(150.0, 100.0), Vec2::new(250.0, 100.0), Vec2::new(250.0, 280.0), Vec2::new(150.0, 280.0)])]));
        p.layers.push(Layer::vector("dot", vec![VPath::polygon("d", &[Vec2::new(10.0, 10.0), Vec2::new(14.0, 10.0), Vec2::new(14.0, 14.0), Vec2::new(10.0, 14.0)])]));
        // hold for a second, raise the arm for a second, hold for a second
        p.channels.push(Channel::keys("arm", Prop::BoneAngle, Track::with_keys(&[(0.0, 0.0, Ease::Linear), (24.0, 0.0, Ease::Linear), (48.0, -90.0, Ease::Linear), (72.0, -90.0, Ease::Linear)])));
        p
    }

    #[test]
    fn a_hold_a_move_and_a_hold_become_three_cues() {
        let e = Engine::new(scene()).unwrap();
        let d = describe(&e, &DescribeOptions::default()).unwrap();
        assert_eq!(d.cues.len(), 3, "{:#?}", d.cues);
        assert_eq!((d.cues[0].from_frame, d.cues[0].to_frame), (0, 24));
        assert_eq!(d.cues[0].text, "Nothing moves.");
        assert_eq!((d.cues[1].from_frame, d.cues[1].to_frame), (24, 48));
        // the arm's tip goes from (280,200) to (200,120): up and to the left; the hand rides on the arm and is not named again
        assert!(d.cues[1].text.starts_with("Hand moves") || d.cues[1].text.starts_with("Arm moves"), "{}", d.cues[1].text);
        assert!(d.cues[1].text.contains("up and to the left"), "{}", d.cues[1].text);
        assert_eq!(d.cues[1].text.matches("moves").count(), 1, "one chain, one sentence: {}", d.cues[1].text);
        assert_eq!(d.cues[2].text, "Nothing moves.");
        assert!(d.summary.contains("3.0 seconds") && d.summary.contains("body and dot"), "{}", d.summary);
        assert_eq!(d, describe(&e, &DescribeOptions::default()).unwrap(), "deterministic");
    }

    #[test]
    fn swings_camera_and_fades_are_named() {
        let mut p = scene();
        p.channels.clear();
        p.channels.push(Channel::keys("arm", Prop::BoneAngle, Track::with_keys(&[(0.0, 0.0, Ease::Linear), (18.0, -60.0, Ease::Linear), (36.0, 0.0, Ease::Linear), (54.0, -60.0, Ease::Linear), (72.0, 0.0, Ease::Linear)])));
        p.channels.push(Channel::keys("body", Prop::LayerOpacity, Track::with_keys(&[(0.0, 1.0, Ease::Linear), (72.0, 0.0, Ease::Linear)])));
        p.channels.push(Channel::keys("", Prop::CameraZoom, Track::with_keys(&[(0.0, 1.0, Ease::Linear), (72.0, 2.0, Ease::Linear)])));
        let d = describe(&Engine::new(p).unwrap(), &DescribeOptions::default()).unwrap();
        let all: String = d.cues.iter().map(|c| c.text.clone()).collect::<Vec<_>>().join(" ");
        assert!(all.contains("swings back and forth"), "{all}");
        assert!(all.contains("body disappears"), "{all}");
        assert!(all.contains("the view zooms in"), "{all}");
    }

    #[test]
    fn webvtt_is_well_formed() {
        let d = describe(&Engine::new(scene()).unwrap(), &DescribeOptions::default()).unwrap();
        let v = to_webvtt(&d);
        assert!(v.starts_with("WEBVTT\n\n"));
        assert!(v.contains("Wave &amp; &lt;co&gt;"), "the summary is escaped: {v}");
        assert!(v.contains("1\n00:00:00.000 --> 00:00:01.000\nNothing moves.\n\n"));
        assert!(v.contains("2\n00:00:01.000 --> 00:00:02.000\n"));
        assert!(v.contains("3\n00:00:02.000 --> 00:00:03.000\n"));
        // every timing line has a start before its end and no cue text contains the arrow
        for block in v.split("\n\n").skip(2).filter(|b| !b.trim().is_empty()) {
            let lines: Vec<&str> = block.lines().collect();
            assert_eq!(lines.len(), 3, "{block:?}");
            let (a, b) = lines[1].split_once(" --> ").unwrap();
            assert!(a < b);
            assert!(!lines[2].contains("-->"));
        }
        assert_eq!(stamp(3723.4567), "01:02:03.457");
    }

    #[test]
    fn the_tactile_frame_has_outlines_only_and_drops_what_is_too_small() {
        let e = Engine::new(scene()).unwrap();
        let (svg, r) = tactile_svg(&e, 0.0, &TactileOptions::default()).unwrap();
        assert_eq!((r.outlines, r.skipped_small), (1, 1), "the body is drawn, the 4-unit dot (1.8 mm) is not");
        assert_eq!(r.layers, vec!["body"]);
        assert!((r.height_mm - 135.0).abs() < 1e-3);
        assert!(svg.contains("width=\"180.00mm\"") && svg.contains("fill=\"none\" stroke=\"#000\" stroke-width=\"1\""));
        assert_eq!(svg.matches("<polygon").count(), 1);
        // the body's corner (150,100) lands at 67.5 mm, 45 mm
        assert!(svg.contains("67.50,45.00"), "{svg}");
        assert!(svg.contains("Wave &amp; &lt;co&gt;"));
        assert!(!svg.contains("gradient") && !svg.contains("<image"));
        // with no size limit the dot is drawn too
        let (_, all) = tactile_svg(&e, 0.0, &TactileOptions { min_mm: 0.0, ..Default::default() }).unwrap();
        assert_eq!((all.outlines, all.skipped_small), (2, 0));
        assert!(tactile_svg(&e, 999.0, &TactileOptions::default()).is_err());
        assert!(tactile_svg(&e, 0.0, &TactileOptions { width_mm: 1.0, ..Default::default() }).is_err());
        // the demo projects draw something
        for p in [crate::demo::project(), crate::demo::person()] {
            let (s, r) = tactile_svg(&Engine::new(p).unwrap(), 3.0, &TactileOptions::default()).unwrap();
            assert!(r.outlines > 0 && s.ends_with("</svg>\n"));
        }
    }

    #[test]
    fn the_demo_projects_are_described() {
        for p in [crate::demo::project(), crate::demo::person(), crate::demo::fx_project()] {
            let d = describe(&Engine::new(p).unwrap(), &DescribeOptions::default()).unwrap();
            assert!(!d.cues.is_empty() && d.cues.iter().all(|c| c.to_frame > c.from_frame && c.text.ends_with('.')));
            assert!(d.cues.windows(2).all(|w| w[0].to_frame == w[1].from_frame), "cues tile the timeline");
        }
    }
}
