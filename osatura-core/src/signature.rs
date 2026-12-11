// SPDX-License-Identifier: MPL-2.0
// Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio)
//! A hand signature: a small statistical fingerprint of how one animator keys, learned only from their own projects and
//! kept in a plain JSON file that never leaves the machine.
//!
//! It measures, over keyed bone rotations: how keys are spaced in time, how fast the moves are, how often a pose is held,
//! which easing is used, how often a move overshoots and settles back, and how often a big move is prepared by a small
//! counter-move (anticipation). It is plain statistics, not a trained network, so it needs no data beyond the projects it
//! is given and can say exactly what it measured. [`check`] compares a project with the signature and names the measures
//! that fall outside the animator's usual range.

use crate::anim::Ease;
use crate::project::{Mode, Project, Prop, Source};
use std::collections::BTreeMap;

pub const METRICS: &[(&str, &str)] = &[
    ("key_spacing_s", "typical time between keys (seconds, median)"),
    ("speed_deg_s", "typical speed of a move (degrees per second, median)"),
    ("hold_share", "share of key pairs that hold the same value"),
    ("eased_share", "share of keys with an ease-in/out, smooth, back, spring or bounce curve"),
    ("bezier_share", "share of keys with a hand-shaped bezier curve"),
    ("step_share", "share of keys that step (no in-between)"),
    ("settle_share", "share of moves that overshoot and come back a little"),
    ("settle_ratio", "how far they come back, as a share of the move (median)"),
    ("anticipation_share", "share of big moves that start with a small move the other way"),
];

/// Measures of one project. A measure that has nothing to measure is left out.
pub fn measure(p: &Project) -> BTreeMap<String, f32> {
    let fps = if p.fps > 0.0 { p.fps } else { 24.0 };
    let (mut gaps, mut speeds) = (Vec::new(), Vec::new());
    let (mut pairs, mut holds) = (0usize, 0usize);
    let (mut keys, mut eased, mut bez, mut step) = (0usize, 0usize, 0usize, 0usize);
    let (mut triples, mut settles, mut ratios) = (0usize, 0usize, Vec::new());
    let (mut big, mut anticip) = (0usize, 0usize);
    for c in &p.channels {
        let Source::Keys { track } = &c.source else { continue };
        if c.prop != Prop::BoneAngle || !(c.mode == Mode::Replace || c.mode == Mode::Add) || track.keys.len() < 2 {
            continue;
        }
        let k = &track.keys;
        for w in k.windows(2) {
            pairs += 1;
            let df = w[1].frame - w[0].frame;
            if df <= 0.0 {
                continue;
            }
            let dv = (w[1].value - w[0].value).abs();
            if dv < 1e-3 {
                holds += 1;
            } else {
                gaps.push(df / fps);
                speeds.push(dv / (df / fps));
            }
        }
        for key in &k[..k.len() - 1] {
            keys += 1;
            match key.ease {
                Ease::Linear => {}
                Ease::Step => step += 1,
                Ease::CubicBezier { .. } => bez += 1,
                _ => eased += 1,
            }
        }
        for w in k.windows(3) {
            let (a, b, c3) = (w[0].value, w[1].value, w[2].value);
            let (m1, m2) = (b - a, c3 - b);
            if m1.abs() < 1.0 {
                continue;
            }
            triples += 1;
            if m2 * m1 < 0.0 && m2.abs() < m1.abs() * 0.5 {
                settles += 1;
                ratios.push(m2.abs() / m1.abs());
            }
            if m2.abs() >= 15.0 {
                big += 1;
                if m1 * m2 < 0.0 && m1.abs() <= m2.abs() * 0.3 && m1.abs() >= 1.0 {
                    anticip += 1;
                }
            }
        }
    }
    let median = |v: &mut Vec<f32>| -> Option<f32> {
        if v.is_empty() {
            return None;
        }
        v.sort_by(|a, b| a.total_cmp(b));
        Some(v[v.len() / 2])
    };
    let mut out = BTreeMap::new();
    let share = |n: usize, d: usize| if d == 0 { None } else { Some(n as f32 / d as f32) };
    if let Some(v) = median(&mut gaps) {
        out.insert("key_spacing_s".into(), v);
    }
    if let Some(v) = median(&mut speeds) {
        out.insert("speed_deg_s".into(), v);
    }
    for (name, v) in [("hold_share", share(holds, pairs)), ("eased_share", share(eased, keys)), ("bezier_share", share(bez, keys)), ("step_share", share(step, keys)), ("settle_share", share(settles, triples)), ("anticipation_share", share(anticip, big))] {
        if let Some(v) = v {
            out.insert(name.into(), v);
        }
    }
    if let Some(v) = median(&mut ratios) {
        out.insert("settle_ratio".into(), v);
    }
    out
}

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Signature {
    /// Names of the projects it was learned from, as given.
    pub sources: Vec<String>,
    /// Per measure: one value per project that had it.
    pub values: BTreeMap<String, Vec<f32>>,
}

impl Signature {
    pub fn from_json(s: &str) -> Result<Signature, String> {
        let g: Signature = serde_json::from_str(s).map_err(|e| format!("not a signature file: {e}"))?;
        if g.values.values().any(|v| v.is_empty() || v.iter().any(|x| !x.is_finite())) {
            return Err("the signature holds an empty or non-finite measure".into());
        }
        Ok(g)
    }
    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).expect("signature serialises")
    }
}

/// Learn from several projects: `(name, project)`.
pub fn learn(projects: &[(String, Project)]) -> Result<Signature, String> {
    if projects.is_empty() {
        return Err("give at least one project".into());
    }
    let mut values: BTreeMap<String, Vec<f32>> = BTreeMap::new();
    let mut used = Vec::new();
    for (n, p) in projects {
        let m = measure(p);
        if m.is_empty() {
            continue;
        }
        used.push(n.clone());
        for (k, v) in m {
            values.entry(k).or_default().push(v);
        }
    }
    if used.is_empty() {
        return Err("none of the projects has keyed bone rotations with at least two keys to learn from".into());
    }
    Ok(Signature { sources: used, values })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub enum Verdict {
    Usual,
    Below,
    Above,
}

#[derive(Clone, Debug, PartialEq, serde::Serialize)]
pub struct Line {
    pub metric: String,
    pub what: String,
    pub yours: f32,
    pub usual: f32,
    /// Lowest and highest value the signature allows before it calls a measure unusual.
    pub range: [f32; 2],
    pub verdict: Verdict,
    /// How many projects the usual value is based on.
    pub based_on: usize,
}

/// Compare a project with a signature. With three or more projects behind a measure the usual range is mean ± 2 standard
/// deviations (at least 15 % of the mean wide each side); with fewer it is the mean ± 35 %, because a spread cannot be
/// estimated from one or two projects.
pub fn check(p: &Project, g: &Signature) -> Vec<Line> {
    let m = measure(p);
    let mut out = Vec::new();
    for (name, what) in METRICS {
        let (Some(&yours), Some(vals)) = (m.get(*name), g.values.get(*name)) else { continue };
        let n = vals.len() as f32;
        let mean = vals.iter().sum::<f32>() / n;
        let half = if vals.len() >= 3 {
            let sd = (vals.iter().map(|v| (v - mean) * (v - mean)).sum::<f32>() / (n - 1.0)).sqrt();
            (2.0 * sd).max(0.15 * mean.abs())
        } else {
            0.35 * mean.abs()
        };
        // shares near zero need a floor or any single key is "unusual"
        let half = if name.ends_with("_share") { half.max(0.05) } else { half };
        let (lo, hi) = ((mean - half).max(0.0), if name.ends_with("_share") { (mean + half).min(1.0) } else { mean + half });
        let verdict = if yours < lo { Verdict::Below } else if yours > hi { Verdict::Above } else { Verdict::Usual };
        out.push(Line { metric: (*name).into(), what: (*what).into(), yours, usual: mean, range: [lo, hi], verdict, based_on: vals.len() });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::anim::Track;
    use crate::project::Channel;

    fn project(keys: &[(f32, f32, Ease)]) -> Project {
        let mut p = crate::demo::person();
        p.channels.clear();
        p.channels.push(Channel::keys("hips", Prop::BoneAngle, Track::with_keys(keys)));
        p
    }

    #[test]
    fn measures_spacing_speed_holds_and_settles() {
        let p = project(&[(0.0, 0.0, Ease::Linear), (12.0, 40.0, Ease::EaseInOut), (24.0, 34.0, Ease::Linear), (36.0, 34.0, Ease::Linear), (48.0, 0.0, Ease::Step)]);
        let m = measure(&p);
        assert!((m["key_spacing_s"] - 12.0 / p.fps).abs() < 1e-4);
        assert!(m["hold_share"] > 0.2 && m["hold_share"] < 0.3, "{m:?}");
        assert!((m["settle_share"] - 0.5).abs() < 0.01, "{m:?}");
        assert!((m["settle_ratio"] - 0.15).abs() < 0.01, "{m:?}");
        assert!(m["eased_share"] > 0.0 && m["step_share"] == 0.0);
    }

    #[test]
    fn anticipation_is_seen() {
        let p = project(&[(0.0, 0.0, Ease::Linear), (4.0, -6.0, Ease::Linear), (12.0, 50.0, Ease::Linear)]);
        assert_eq!(measure(&p)["anticipation_share"], 1.0);
    }

    #[test]
    fn a_project_like_the_source_is_usual_and_a_very_different_one_is_not() {
        let a = project(&[(0.0, 0.0, Ease::EaseInOut), (12.0, 30.0, Ease::EaseInOut), (24.0, 0.0, Ease::EaseInOut)]);
        let b = project(&[(0.0, 0.0, Ease::EaseInOut), (13.0, 32.0, Ease::EaseInOut), (26.0, 0.0, Ease::EaseInOut)]);
        let g = learn(&[("a".into(), a.clone()), ("b".into(), b)]).unwrap();
        assert!(check(&a, &g).iter().all(|l| l.verdict == Verdict::Usual));
        let jumpy = project(&[(0.0, 0.0, Ease::Step), (2.0, 80.0, Ease::Step), (4.0, -80.0, Ease::Step), (6.0, 80.0, Ease::Step)]);
        let lines = check(&jumpy, &g);
        let get = |n: &str| lines.iter().find(|l| l.metric == n).unwrap();
        assert_eq!(get("key_spacing_s").verdict, Verdict::Below);
        assert_eq!(get("speed_deg_s").verdict, Verdict::Above);
        assert_eq!(get("step_share").verdict, Verdict::Above);
    }

    #[test]
    fn nothing_to_learn_from_is_refused_and_files_are_checked() {
        let mut p = crate::demo::person();
        p.channels.clear();
        assert!(learn(&[("x".into(), p)]).is_err());
        assert!(learn(&[]).is_err());
        assert!(Signature::from_json("{}").is_err());
        assert!(Signature::from_json(r#"{"sources":[],"values":{"hold_share":[]}}"#).is_err());
        let g = Signature { sources: vec!["a".into()], values: BTreeMap::new() };
        assert_eq!(Signature::from_json(&g.to_json()).unwrap(), g);
    }
}
