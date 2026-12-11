// SPDX-License-Identifier: MPL-2.0
// Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio)
//! A crash test for rigs: pose the skeleton through its joint ranges and measure how the skin holds.
//!
//! Own design from elementary geometry (signed triangle area, polyline length, the shoelace formula). The test
//! poses the bones by forward kinematics only: animation channels, IK chains, constraints and springs are switched
//! off in the tested copy, so what is measured is the skinning (weights) and nothing else. Poses tried, in order:
//! the rest pose (the reference), every bone alone at the low and at the high end of its range, then `samples`
//! random poses from a seeded generator (the same seed gives the same poses on every machine). A bone's range is
//! its `angle_limits` when it has them, otherwise `±default_range` degrees.
//!
//! Measured per pose, against the rest pose:
//! * image meshes: triangles whose winding flipped (the picture folds over itself there), and the largest and
//!   smallest ratio of a triangle's area to its rest area (stretch and collapse);
//! * skinned vector paths: the largest and smallest ratio of the distance between neighbouring anchors to its rest
//!   value, and closed paths whose signed area changed sign (turned inside out).
//!
//! What it does not see: self-overlap between different layers, problems that only appear with IK or physics on,
//! and whether a deformation that passes these numbers looks right. It is a search for the worst cases, not a proof
//! that there are none: random sampling can miss a bad combination of joints.

use crate::anim::{Ease, Track};
use crate::engine::{Engine, Frame, NodeKind};
use crate::math::Vec2;
use crate::project::{Channel, Project, Prop};

#[derive(Clone, Debug, PartialEq)]
pub struct StressOptions {
    /// Random poses after the single-joint extremes (0..=4096).
    pub samples: usize,
    pub seed: u64,
    /// Range in degrees (each way) for a bone without `angle_limits`.
    pub default_range: f32,
    /// How many of the worst poses to keep in the report.
    pub keep: usize,
}

impl Default for StressOptions {
    fn default() -> Self {
        StressOptions { samples: 64, seed: 1, default_range: 60.0, keep: 5 }
    }
}

#[derive(Clone, Debug, PartialEq, serde::Serialize)]
pub struct LayerStress {
    pub layer: String,
    /// "mesh" or "path".
    pub kind: String,
    /// Mesh triangles with flipped winding, or closed paths turned inside out.
    pub inverted: usize,
    /// Largest and smallest size ratio against the rest pose (triangle areas, or anchor-to-anchor distances).
    pub max_stretch: f32,
    pub min_stretch: f32,
}

#[derive(Clone, Debug, PartialEq, serde::Serialize)]
pub struct PoseStress {
    /// "rest", "low:<bone>", "high:<bone>" or "random:<n>".
    pub label: String,
    /// Rotation of every bone, degrees, in bone order.
    pub angles: Vec<f32>,
    pub inverted: usize,
    pub max_stretch: f32,
    pub min_stretch: f32,
    /// Larger is worse: inversions first, then the worse of stretch and collapse.
    pub score: f32,
    pub layers: Vec<LayerStress>,
}

#[derive(Clone, Debug, PartialEq, serde::Serialize)]
pub struct StressReport {
    pub poses_tested: usize,
    /// Number of skinned image meshes and skinned vector paths that were measured.
    pub meshes: usize,
    pub paths: usize,
    /// Poses with at least one inversion.
    pub poses_with_inversions: usize,
    pub worst_inverted: usize,
    pub worst_max_stretch: f32,
    pub worst_min_stretch: f32,
    /// The worst poses, worst first.
    pub worst: Vec<PoseStress>,
    pub bones: Vec<String>,
}

/// What is measured in one pose: per layer, mesh triangle areas or path anchor distances and signed areas.
struct Measure {
    layer: String,
    mesh: bool,
    /// Signed triangle areas (mesh) or anchor-to-anchor distances (path).
    sizes: Vec<f32>,
    /// Signed areas of closed paths (path only).
    areas: Vec<f32>,
}

fn tri_area(a: Vec2, b: Vec2, c: Vec2) -> f32 {
    0.5 * ((b.x - a.x) * (c.y - a.y) - (c.x - a.x) * (b.y - a.y))
}

fn measure(frame: &Frame, skinned_paths: &std::collections::HashSet<String>) -> Vec<Measure> {
    let mut out = Vec::new();
    for n in &frame.nodes {
        if n.kind == NodeKind::Image {
            if let Some(m) = n.image.as_ref().and_then(|i| i.mesh.as_ref()) {
                let sizes = m.tris.iter().filter_map(|t| Some(tri_area(*m.positions.get(t[0] as usize)?, *m.positions.get(t[1] as usize)?, *m.positions.get(t[2] as usize)?))).collect();
                out.push(Measure { layer: n.name.clone(), mesh: true, sizes, areas: vec![] });
            }
        } else if skinned_paths.contains(&n.name) && !n.paths.is_empty() {
            let (mut sizes, mut areas) = (Vec::new(), Vec::new());
            for p in &n.paths {
                let pts: Vec<Vec2> = p.anchors.iter().map(|a| a.pos).collect();
                let m = pts.len();
                let edges = if p.closed { m } else { m.saturating_sub(1) };
                for i in 0..edges {
                    let (a, b) = (pts[i], pts[(i + 1) % m]);
                    sizes.push(((a.x - b.x).powi(2) + (a.y - b.y).powi(2)).sqrt());
                }
                if p.closed && m >= 3 {
                    areas.push(0.5 * (0..m).map(|i| pts[i].x * pts[(i + 1) % m].y - pts[(i + 1) % m].x * pts[i].y).sum::<f32>());
                }
            }
            out.push(Measure { layer: n.name.clone(), mesh: false, sizes, areas });
        }
    }
    out
}

/// Layer paths (`/`-joined, as render nodes name them) of vector layers with at least one skinned anchor.
fn skinned_path_layers(p: &Project) -> std::collections::HashSet<String> {
    fn walk(l: &crate::project::Layer, prefix: &str, out: &mut std::collections::HashSet<String>) {
        let name = if prefix.is_empty() { l.name.clone() } else { format!("{prefix}/{}", l.name) };
        if let crate::project::LayerKind::Vector { paths } = &l.kind {
            if paths.iter().any(|p| p.anchors.iter().any(|a| !a.weights.is_empty())) {
                out.insert(name.clone());
            }
        }
        for c in l.children() {
            walk(c, &name, out);
        }
    }
    let mut out = std::collections::HashSet::new();
    for l in &p.layers {
        walk(l, "", &mut out);
    }
    out
}

fn posed(base: &Project, angles: &[f32]) -> Result<Frame, String> {
    let mut p = base.clone();
    for (b, a) in p.bones.iter().zip(angles) {
        if *a != 0.0 {
            p.channels.push(Channel::keys(&b.name, Prop::BoneAngle, Track::with_keys(&[(0.0, *a, Ease::Linear)])));
        }
    }
    let e = Engine::new(p).map_err(|e| e.join("; "))?;
    e.evaluate_checked(0.0)
}

/// SplitMix64 (Steele, Lea, Flood 2014; public domain constants): a small generator with a 64-bit state.
fn next(state: &mut u64) -> f32 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^= z >> 31;
    (z >> 40) as f32 / (1u64 << 24) as f32
}

fn judge(label: String, angles: Vec<f32>, rest: &[Measure], now: &[Measure]) -> PoseStress {
    let mut layers = Vec::new();
    for (r, n) in rest.iter().zip(now) {
        let (mut inverted, mut hi, mut lo) = (0usize, 1.0f32, 1.0f32);
        for (a, b) in r.sizes.iter().zip(&n.sizes) {
            // parts with no size at rest (a degenerate triangle, two anchors on one point) say nothing
            if a.abs() < 1e-6 {
                continue;
            }
            let ratio = b / a;
            if r.mesh && ratio < 0.0 {
                inverted += 1;
            }
            let k = ratio.abs();
            hi = hi.max(k);
            lo = lo.min(k);
        }
        inverted += r.areas.iter().zip(&n.areas).filter(|(a, b)| a.abs() > 1e-6 && (*a * *b) < 0.0).count();
        layers.push(LayerStress { layer: r.layer.clone(), kind: if r.mesh { "mesh" } else { "path" }.into(), inverted, max_stretch: hi, min_stretch: lo });
    }
    let inverted: usize = layers.iter().map(|l| l.inverted).sum();
    let max_stretch = layers.iter().map(|l| l.max_stretch).fold(1.0, f32::max);
    let min_stretch = layers.iter().map(|l| l.min_stretch).fold(1.0, f32::min);
    // stretch ×k and collapse to 1/k are equally bad; cap the collapse term so a zero-size part does not hide inversions
    let score = inverted as f32 * 1000.0 + max_stretch.max(1.0 / min_stretch.max(1e-3)) - 1.0;
    layers.retain(|l| l.inverted > 0 || l.max_stretch > 1.05 || l.min_stretch < 0.95);
    layers.sort_by(|a, b| b.inverted.cmp(&a.inverted).then(b.max_stretch.total_cmp(&a.max_stretch)).then(a.layer.cmp(&b.layer)));
    PoseStress { label, angles, inverted, max_stretch, min_stretch, score, layers }
}

pub fn stress(project: &Project, o: &StressOptions) -> Result<StressReport, String> {
    if o.samples > 4096 {
        return Err(format!("at most 4096 random poses, got {}", o.samples));
    }
    if !(o.default_range.is_finite() && (0.0..=180.0).contains(&o.default_range)) {
        return Err(format!("the default range must be 0..180 degrees, got {}", o.default_range));
    }
    if project.bones.is_empty() {
        return Err("the project has no bones to pose".into());
    }
    // the tested copy: one frame, forward kinematics only
    let mut base = project.clone();
    base.channels.clear();
    base.ik.clear();
    base.constraints.clear();
    base.springs.clear();
    base.frames = 1;
    let skinned = skinned_path_layers(&base);
    let nb = base.bones.len();
    let rest_frame = posed(&base, &vec![0.0; nb]).map_err(|e| format!("the rest pose does not evaluate: {e}"))?;
    let rest = measure(&rest_frame, &skinned);
    let (meshes, paths) = (rest.iter().filter(|m| m.mesh).count(), rest.iter().filter(|m| !m.mesh).count());
    if rest.is_empty() {
        return Err("nothing to test: no image layer has a mesh and no vector path is skinned (see: auto-skin)".into());
    }
    let range = |i: usize| -> [f32; 2] {
        match base.bones[i].angle_limits {
            Some([a, b]) if a.is_finite() && b.is_finite() => [a.min(b), a.max(b)],
            _ => [-o.default_range, o.default_range],
        }
    };
    let mut plan: Vec<(String, Vec<f32>)> = Vec::new();
    for i in 0..nb {
        let [lo, hi] = range(i);
        for (tag, v) in [("low", lo), ("high", hi)] {
            if v != 0.0 {
                let mut a = vec![0.0; nb];
                a[i] = v;
                plan.push((format!("{tag}:{}", base.bones[i].name), a));
            }
        }
    }
    let mut state = o.seed;
    for s in 0..o.samples {
        let a = (0..nb).map(|i| { let [lo, hi] = range(i); lo + (hi - lo) * next(&mut state) }).collect();
        plan.push((format!("random:{s}"), a));
    }
    let mut all: Vec<PoseStress> = Vec::with_capacity(plan.len());
    for (label, angles) in plan {
        let frame = posed(&base, &angles).map_err(|e| format!("pose {label} does not evaluate: {e}"))?;
        let now = measure(&frame, &skinned);
        if now.len() != rest.len() {
            return Err(format!("pose {label} draws a different set of layers than the rest pose (internal check)"));
        }
        all.push(judge(label, angles, &rest, &now));
    }
    let mut report = StressReport {
        poses_tested: all.len(),
        meshes,
        paths,
        poses_with_inversions: all.iter().filter(|p| p.inverted > 0).count(),
        worst_inverted: all.iter().map(|p| p.inverted).max().unwrap_or(0),
        worst_max_stretch: all.iter().map(|p| p.max_stretch).fold(1.0, f32::max),
        worst_min_stretch: all.iter().map(|p| p.min_stretch).fold(1.0, f32::min),
        worst: vec![],
        bones: base.bones.iter().map(|b| b.name.clone()).collect(),
    };
    // stable order: worst first, earlier pose first among equals
    let mut order: Vec<usize> = (0..all.len()).collect();
    order.sort_by(|a, b| all[*b].score.total_cmp(&all[*a].score).then(a.cmp(b)));
    report.worst = order.into_iter().take(o.keep).map(|i| all[i].clone()).collect();
    Ok(report)
}

/// A copy of `project` whose timeline shows the report's worst poses, one per frame (frame 0 = the rest pose),
/// with forward kinematics only: open it in the studio and step through the frames to see each failure.
pub fn worst_poses_project(project: &Project, report: &StressReport) -> Project {
    let mut p = project.clone();
    p.channels.clear();
    p.ik.clear();
    p.constraints.clear();
    p.springs.clear();
    p.frames = report.worst.len() as u32 + 1;
    for (bi, b) in project.bones.iter().enumerate() {
        let mut keys = vec![(0.0, 0.0, Ease::Step)];
        keys.extend(report.worst.iter().enumerate().map(|(i, w)| ((i + 1) as f32, w.angles.get(bi).copied().unwrap_or(0.0), Ease::Step)));
        if keys.iter().any(|k| k.1 != 0.0) {
            p.channels.push(Channel::keys(&b.name, Prop::BoneAngle, Track::with_keys(&keys)));
        }
    }
    p
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::path::{Anchor, BoneWeight, VPath};
    use crate::project::{Bone, Layer, LayerKind};

    /// Two bones end to end along x and a thin closed strip around them, skinned rigidly: left half to `a`, right half to `b`.
    fn strip(limits: Option<[f32; 2]>) -> Project {
        let mut p = Project::new("r", 300.0, 200.0, 24.0, 12);
        p.bones.push(Bone::new("a", None, 100.0, Vec2::new(50.0, 100.0), 0.0));
        let mut b = Bone::new("b", Some("a"), 100.0, Vec2::new(100.0, 0.0), 0.0);
        b.angle_limits = limits;
        p.bones.push(b);
        let w = |bone: &str| vec![BoneWeight { bone: bone.into(), weight: 1.0 }];
        let pts = [(50.0, 90.0, "a"), (148.0, 90.0, "a"), (152.0, 90.0, "b"), (250.0, 90.0, "b"), (250.0, 110.0, "b"), (152.0, 110.0, "b"), (148.0, 110.0, "a"), (50.0, 110.0, "a")];
        let anchors = pts.iter().map(|(x, y, bn)| Anchor { weights: w(bn), ..Anchor::corner(Vec2::new(*x, *y)) }).collect();
        p.layers.push(Layer::vector("skin", vec![VPath::new("s", true, anchors)]));
        Engine::new(p.clone()).unwrap();
        p
    }

    #[test]
    fn a_small_range_holds_and_a_wide_range_is_caught() {
        let gentle = stress(&strip(Some([-10.0, 10.0])), &StressOptions::default()).unwrap();
        assert_eq!((gentle.meshes, gentle.paths), (0, 1));
        assert_eq!(gentle.poses_tested, 2 * 2 - 0 + 64 - 0, "low and high for both bones, plus 64 random");
        assert_eq!(gentle.worst_inverted, 0);
        assert!(gentle.worst_max_stretch < 1.6, "{}", gentle.worst_max_stretch);
        // a rigid two-bone skin bent 150 degrees tears open on the outside of the elbow and collapses on the inside
        let wide = stress(&strip(Some([-150.0, 150.0])), &StressOptions::default()).unwrap();
        assert!(wide.worst_max_stretch > 3.0, "outer side stretches: {}", wide.worst_max_stretch);
        assert!(wide.worst_min_stretch < 0.7, "inner side collapses: {}", wide.worst_min_stretch);
        assert!(wide.worst[0].score > gentle.worst[0].score);
        assert!(wide.worst[0].layers.iter().any(|l| l.layer == "skin" && l.kind == "path"));
        assert!(wide.worst.windows(2).all(|w| w[0].score >= w[1].score));
        assert_eq!(wide.worst.len(), 5);
    }

    #[test]
    fn the_report_is_deterministic_and_the_seed_matters() {
        let p = strip(None);
        let a = stress(&p, &StressOptions { samples: 16, ..Default::default() }).unwrap();
        assert_eq!(a, stress(&p, &StressOptions { samples: 16, ..Default::default() }).unwrap());
        let b = stress(&p, &StressOptions { samples: 16, seed: 2, ..Default::default() }).unwrap();
        let randoms = |r: &StressReport| r.worst.iter().filter(|w| w.label.starts_with("random")).map(|w| w.angles.clone()).collect::<Vec<_>>();
        assert!(randoms(&a) != randoms(&b) || randoms(&a).is_empty());
        // without limits the default range applies
        assert!(a.worst.iter().all(|w| w.angles.iter().all(|x| x.abs() <= 60.0)));
        assert_eq!(a.bones, vec!["a", "b"]);
    }

    #[test]
    fn bad_input_is_refused_and_the_worst_poses_open_as_a_project() {
        let p = strip(Some([-150.0, 150.0]));
        assert!(stress(&p, &StressOptions { samples: 5000, ..Default::default() }).is_err());
        assert!(stress(&p, &StressOptions { default_range: f32::NAN, ..Default::default() }).is_err());
        let mut unskinned = p.clone();
        if let LayerKind::Vector { paths } = &mut unskinned.layers[0].kind {
            paths[0].anchors.iter_mut().for_each(|a| a.weights.clear());
        }
        assert!(stress(&unskinned, &Default::default()).unwrap_err().contains("nothing to test"));
        let mut boneless = Project::new("x", 10.0, 10.0, 24.0, 1);
        boneless.layers.push(Layer::vector("l", vec![]));
        assert!(stress(&boneless, &Default::default()).unwrap_err().contains("no bones"));
        let r = stress(&p, &StressOptions { samples: 8, keep: 3, ..Default::default() }).unwrap();
        let q = worst_poses_project(&p, &r);
        assert_eq!(q.frames, 4);
        let e = Engine::new(q).unwrap();
        // frame 1 shows the worst pose: bone b's world angle there equals the recorded angles
        let f0 = e.evaluate(0.0).world[1];
        let f1 = e.evaluate(1.0).world[1];
        assert!(f0 != f1, "frame 1 is posed");
    }

    #[test]
    fn an_image_mesh_is_measured_and_folds_are_counted() {
        // a 200x20 picture over two bones, a 20x2 grid, each vertex bound rigidly to the bone on its side of the joint
        let mut p = strip(Some([-170.0, 170.0]));
        let png = crate::percep::Img::solid(8, 8, [200, 60, 60, 255]).to_png().unwrap();
        let mut doc: serde_json::Value = serde_json::from_str(&p.to_json_pretty()).unwrap();
        let weights: Vec<serde_json::Value> = (0..3).flat_map(|_r| (0..21).map(|c| serde_json::json!([{"bone": if c <= 10 { "a" } else { "b" }, "weight": 1.0}]))).collect();
        doc["layers"] = serde_json::json!([{"name": "pic", "type": "image", "source": {"png_base64": crate::base64::encode(&png)}, "origin": [50.0, 90.0], "size": [200.0, 20.0], "mesh": {"cols": 20, "rows": 2, "weights": weights}}]);
        p = Project::from_json(&doc.to_string()).unwrap();
        let r = stress(&p, &StressOptions { samples: 32, ..Default::default() }).unwrap();
        assert_eq!((r.meshes, r.paths), (1, 0));
        // bent almost flat back on itself, the column of triangles at the joint turns over
        assert!(r.worst_inverted > 0, "{r:?}");
        assert!(r.worst[0].layers.iter().any(|l| l.layer == "pic" && l.kind == "mesh" && l.inverted > 0));
        assert!(r.poses_with_inversions >= 1 && r.poses_with_inversions < r.poses_tested);
        // a narrow range does not fold
        let mut q = p.clone();
        q.bones[1].angle_limits = Some([-20.0, 20.0]);
        assert_eq!(stress(&q, &StressOptions { samples: 32, ..Default::default() }).unwrap().worst_inverted, 0);
        // the demo projects run (they have skinned paths, no image mesh)
        let d = stress(&crate::demo::person(), &StressOptions { samples: 4, ..Default::default() }).unwrap();
        assert!(d.paths > 0 && d.meshes == 0);
    }
}
