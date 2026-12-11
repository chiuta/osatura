// SPDX-License-Identifier: MPL-2.0
// Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio)
//! Edit by pointing: say where the tip of a bone should be at one frame and get the smallest change in bone rotation
//! keys that puts it there.
//!
//! The unknowns are the animated rotations, at that frame, of the bone and of up to `through - 1` of its ancestors.
//! A damped least-squares loop (Levenberg-Marquardt, finite-difference Jacobian taken through the whole engine, so IK,
//! constraints and springs are respected as they act) minimises the distance to the target plus a small penalty on the
//! size of the change. Angle limits clamp the result. Nothing is written when the target cannot be reached within the
//! tolerance: the report then says how close the pose can get.

use crate::anim::{Ease, Track};
use crate::engine::Engine;
use crate::math::Vec2;
use crate::project::{Channel, Mode, Project, Prop, Source};

#[derive(Clone, Debug, PartialEq)]
pub struct ReachOptions {
    /// The bone itself plus this many bones in total, walking up the parent chain (1 = the bone alone).
    pub through: usize,
    /// How close, in stage units, counts as reached.
    pub tolerance: f32,
    pub max_iterations: usize,
    /// Wall-clock budget in milliseconds; every step compiles the project again, so a very large project would
    /// otherwise take minutes.
    pub max_millis: u64,
}

impl Default for ReachOptions {
    fn default() -> Self {
        ReachOptions { through: 2, tolerance: 0.5, max_iterations: 40, max_millis: 20_000 }
    }
}

#[derive(Clone, Debug, PartialEq, serde::Serialize)]
pub struct Move {
    pub bone: String,
    pub from: f32,
    pub to: f32,
    /// The new value sits on one of the bone's angle limits.
    pub at_limit: bool,
}

#[derive(Clone, Debug, PartialEq, serde::Serialize)]
pub struct ReachReport {
    pub reached: bool,
    pub start_distance: f32,
    pub final_distance: f32,
    pub moves: Vec<Move>,
    pub iterations: usize,
}

fn current(p: &Project, bone: &str, frame: f32) -> f32 {
    p.channels
        .iter()
        .find(|c| c.target == bone && c.prop == Prop::BoneAngle && c.mode == Mode::Replace)
        .and_then(|c| match &c.source {
            Source::Keys { track } => track.eval(frame),
            _ => None,
        })
        .unwrap_or(0.0)
}

/// Put a key with `value` at `frame` on the bone's rotation channel; a bone with no keyed rotation gets a channel that
/// holds 0 at the first and last frame so only the neighbourhood of `frame` changes.
fn put(p: &mut Project, bone: &str, frame: f32, value: f32) -> Result<(), String> {
    crate::chanmeta::assert_unlocked(p, bone, Prop::BoneAngle)?;
    let last = p.frames.saturating_sub(1) as f32;
    let idx = p.channels.iter().position(|c| c.target == bone && c.prop == Prop::BoneAngle && c.mode == Mode::Replace && matches!(c.source, Source::Keys { .. }));
    match idx {
        Some(i) => {
            if let Source::Keys { track } = &mut p.channels[i].source {
                track.set_key(frame, value, Ease::default());
            }
        }
        None => {
            if p.channels.iter().any(|c| c.target == bone && c.prop == Prop::BoneAngle && c.mode == Mode::Replace) {
                return Err(format!("the rotation of '{bone}' is driven by an expression, noise or another bone, not by keys; change that instead"));
            }
            let mut t = Track::new();
            t.set_key(0.0, 0.0, Ease::default());
            t.set_key(last, 0.0, Ease::default());
            t.set_key(frame, value, Ease::default());
            p.channels.push(Channel::keys(bone, Prop::BoneAngle, t));
        }
    }
    Ok(())
}

fn tip_of(p: &Project, bone: usize, frame: f32) -> Result<Vec2, String> {
    let e = Engine::new(p.clone()).map_err(|e| e.join("; "))?;
    let f = e.evaluate(frame);
    let v = f.world[bone].apply(Vec2::new(p.bones[bone].length, 0.0));
    if !(v.x.is_finite() && v.y.is_finite()) {
        return Err("the pose has a non-finite position".into());
    }
    Ok(v)
}

fn solve(a: &mut [Vec<f32>], b: &mut [f32]) -> Option<Vec<f32>> {
    let n = b.len();
    for i in 0..n {
        let mut piv = i;
        for r in i + 1..n {
            if a[r][i].abs() > a[piv][i].abs() {
                piv = r;
            }
        }
        if a[piv][i].abs() < 1e-12 {
            return None;
        }
        a.swap(i, piv);
        b.swap(i, piv);
        for r in i + 1..n {
            let f = a[r][i] / a[i][i];
            let row_i: Vec<f32> = a[i].clone();
            for (x, y) in a[r].iter_mut().zip(row_i.iter()).skip(i) {
                *x -= f * y;
            }
            b[r] -= f * b[i];
        }
    }
    let mut x = vec![0.0; n];
    for i in (0..n).rev() {
        let s: f32 = (i + 1..n).map(|c| a[i][c] * x[c]).sum();
        x[i] = (b[i] - s) / a[i][i];
    }
    Some(x)
}

/// Returns the edited project and a report. The project is `None` when the target was not reached.
pub fn reach(project: &Project, bone: &str, frame: f32, target: Vec2, o: &ReachOptions) -> Result<(Option<Project>, ReachReport), String> {
    if !(frame.is_finite() && target.x.is_finite() && target.y.is_finite()) || frame < 0.0 || frame > project.frames as f32 {
        return Err(format!("the frame must be within 0..{} and the target finite", project.frames));
    }
    if o.through == 0 || o.through > 8 {
        return Err("--through is 1 to 8".into());
    }
    let bi = project.bones.iter().position(|b| b.name == bone).ok_or_else(|| format!("no bone '{bone}'"))?;
    let mut chain = vec![bi];
    while chain.len() < o.through {
        let Some(par) = chain.last().and_then(|&i| project.bones[i].parent.as_ref()) else { break };
        chain.push(project.bones.iter().position(|b| &b.name == par).ok_or("broken parent chain")?);
    }
    let names: Vec<String> = chain.iter().map(|&i| project.bones[i].name.clone()).collect();
    let v0: Vec<f32> = names.iter().map(|n| current(project, n, frame)).collect();
    let k0 = names.len();
    let lim = |i: usize, v: f32| -> f32 {
        match project.bones[chain[i]].angle_limits {
            Some([lo, hi]) => v.clamp(lo, hi),
            None => v,
        }
    };
    let apply = |vals: &[f32]| -> Result<Project, String> {
        let mut q = project.clone();
        for (i, n) in names.iter().enumerate() {
            put(&mut q, n, frame, vals[i])?;
        }
        Ok(q)
    };
    let err_of = |vals: &[f32]| -> Result<(f32, Vec2), String> {
        let q = apply(vals)?;
        let t = tip_of(&q, bi, frame)?;
        Ok((t.distance(target), t))
    };
    // the starting pose is judged without writing any key, so a bone with no keys is not touched yet
    let start_tip = tip_of(project, bi, frame)?;
    let start_distance = start_tip.distance(target);
    let mut vals: Vec<f32> = (0..k0).map(|i| lim(i, v0[i])).collect();
    let (mut d, mut tip) = if start_distance <= o.tolerance { (start_distance, start_tip) } else { err_of(&vals)? };
    let mut mu = 1.0_f32;
    let mut it = 0;
    let started = crate::clock::Stamp::now();
    let k = names.len();
    while it < o.max_iterations && d > o.tolerance {
        if started.elapsed().as_millis() as u64 > o.max_millis {
            break;
        }
        it += 1;
        let mut jac = vec![[0.0_f32; 2]; k];
        for i in 0..k {
            let mut w = vals.clone();
            w[i] += 0.5;
            let t = tip_of(&apply(&w)?, bi, frame)?;
            jac[i] = [(t.x - tip.x) / 0.5, (t.y - tip.y) / 0.5];
        }
        let e = [target.x - tip.x, target.y - tip.y];
        let mut accepted = false;
        for _ in 0..8 {
            if started.elapsed().as_millis() as u64 > o.max_millis {
                break;
            }
            let mut a = vec![vec![0.0_f32; k]; k];
            let mut b = vec![0.0_f32; k];
            for i in 0..k {
                for j in 0..k {
                    a[i][j] = jac[i][0] * jac[j][0] + jac[i][1] * jac[j][1];
                }
                a[i][i] += mu;
                b[i] = jac[i][0] * e[0] + jac[i][1] * e[1];
            }
            let Some(step) = solve(&mut a, &mut b) else {
                mu *= 10.0;
                continue;
            };
            let step_cap = 30.0_f32;
            let w: Vec<f32> = (0..k).map(|i| lim(i, vals[i] + step[i].clamp(-step_cap, step_cap))).collect();
            let (nd, nt) = err_of(&w)?;
            if nd < d {
                vals = w;
                d = nd;
                tip = nt;
                mu = (mu * 0.3).max(1e-4);
                accepted = true;
                break;
            }
            mu *= 4.0;
        }
        if !accepted {
            break;
        }
    }
    let moves: Vec<Move> = (0..k)
        .map(|i| {
            let at_limit = project.bones[chain[i]].angle_limits.is_some_and(|[lo, hi]| (vals[i] - lo).abs() < 1e-3 || (vals[i] - hi).abs() < 1e-3);
            Move { bone: names[i].clone(), from: v0[i], to: vals[i], at_limit }
        })
        .collect();
    let reached = d <= o.tolerance;
    let report = ReachReport { reached, start_distance, final_distance: d, moves, iterations: it };
    if !reached {
        return Ok((None, report));
    }
    let mut out = project.clone();
    for (i, n) in names.iter().enumerate() {
        if (vals[i] - v0[i]).abs() > 1e-4 {
            put(&mut out, n, frame, vals[i])?;
        }
    }
    Ok((Some(out), report))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn arm() -> Project {
        crate::demo::person()
    }
    fn tip_at(p: &Project, b: &str, f: f32) -> Vec2 {
        tip_of(p, p.bones.iter().position(|x| x.name == b).unwrap(), f).unwrap()
    }

    #[test]
    fn moves_a_tip_to_the_pointed_place_and_changes_only_what_is_needed() {
        let p = arm();
        let t0 = tip_at(&p, "arm_low", 6.0);
        let target = Vec2::new(t0.x + 12.0, t0.y - 9.0);
        let (q, r) = reach(&p, "arm_low", 6.0, target, &ReachOptions::default()).unwrap();
        let q = q.expect("reachable");
        assert!(r.reached && r.final_distance <= 0.5 && r.start_distance > 10.0, "{r:?}");
        assert!(tip_at(&q, "arm_low", 6.0).distance(target) <= 0.6);
        // far from the edited frame the animation is the same as before
        let far = if p.frames > 20 { 20.0 } else { 0.0 };
        assert!(tip_at(&q, "arm_low", far).distance(tip_at(&p, "arm_low", far)) < 1e-3 || far == 0.0);
        assert!(r.moves.len() <= 2);
    }

    #[test]
    fn an_unreachable_target_writes_nothing_and_says_how_close() {
        let p = arm();
        let (q, r) = reach(&p, "hand", 3.0, Vec2::new(5000.0, 5000.0), &ReachOptions::default()).unwrap();
        assert!(q.is_none() && !r.reached && r.final_distance > 100.0 && r.final_distance < r.start_distance);
    }

    #[test]
    fn already_there_changes_nothing() {
        let p = arm();
        let t = tip_at(&p, "hand", 3.0);
        let (q, r) = reach(&p, "hand", 3.0, t, &ReachOptions::default()).unwrap();
        assert!(r.reached && r.iterations == 0);
        assert_eq!(q.unwrap().channels.len(), p.channels.len());
    }

    #[test]
    fn the_time_budget_stops_the_search() {
        let p = arm();
        let t0 = tip_at(&p, "arm_low", 6.0);
        let o = ReachOptions { max_millis: 0, ..Default::default() };
        let t = std::time::Instant::now();
        let (q, r) = reach(&p, "arm_low", 6.0, Vec2::new(t0.x + 12.0, t0.y - 9.0), &o).unwrap();
        assert!(q.is_none() && !r.reached && t.elapsed().as_secs() < 5);
    }

    #[test]
    fn bad_input_is_refused() {
        let p = arm();
        assert!(reach(&p, "nope", 0.0, Vec2::new(0.0, 0.0), &ReachOptions::default()).is_err());
        assert!(reach(&p, "hand", f32::NAN, Vec2::new(0.0, 0.0), &ReachOptions::default()).is_err());
        assert!(reach(&p, "hand", 0.0, Vec2::new(f32::INFINITY, 0.0), &ReachOptions::default()).is_err());
        assert!(reach(&p, "hand", 0.0, Vec2::new(1.0, 1.0), &ReachOptions { through: 0, ..Default::default() }).is_err());
    }

    #[test]
    fn angle_limits_hold() {
        let mut p = arm();
        for b in &mut p.bones {
            if b.name == "arm_low" {
                b.angle_limits = Some([-5.0, 5.0]);
            }
        }
        let t0 = tip_at(&p, "arm_low", 6.0);
        let (_, r) = reach(&p, "arm_low", 6.0, Vec2::new(t0.x + 60.0, t0.y), &ReachOptions { through: 1, ..Default::default() }).unwrap();
        assert!(r.moves[0].to >= -5.0 - 1e-3 && r.moves[0].to <= 5.0 + 1e-3);
    }
}
