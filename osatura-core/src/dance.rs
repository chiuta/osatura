// SPDX-License-Identifier: MPL-2.0
// Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio)
//! Dance scores: a small, line-based text notation for foot work that compiles to rotation keys on the leg bones of any
//! rig whose roles are known (see [`crate::roles`]), and prints as a text staff.
//!
//! The notation is inspired by movement notation, with one column per leg and time running down, but it is not
//! Labanotation and does not read or write it: it has a handful of actions, three directions, and no turns, arm work or
//! body levels. It is made for side-view rigs. The step patterns in [`library`] are short illustrations of the kind of
//! pattern named, written for tests and demos; they are not an authoritative record of any regional dance.
//!
//! ```text
//! # comments start with #
//! name hora-basic
//! tempo 120
//! 0   left  step forward
//! 1   right step forward
//! 2   left  step forward
//! 3   right lift
//! ```

use crate::anim::Ease;
use crate::project::{Project, Prop};
use crate::roles::{ApplyReport, RoleMap};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Limb {
    Left,
    Right,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Step,
    Lift,
    Stamp,
    Close,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dir {
    Forward,
    Back,
    Place,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Event {
    pub beat: f32,
    pub limb: Limb,
    pub action: Action,
    pub dir: Dir,
    pub line: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Score {
    pub name: String,
    pub tempo: f32,
    pub events: Vec<Event>,
}

pub const MAX_EVENTS: usize = 4096;

/// Parse a score. Every error names its line.
pub fn parse(text: &str) -> Result<Score, String> {
    let mut s = Score { name: String::new(), tempo: 120.0, events: Vec::new() };
    for (i, raw) in text.lines().enumerate() {
        let n = i + 1;
        let line = raw.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        let w: Vec<&str> = line.split_whitespace().collect();
        match w[0] {
            "name" => s.name = w[1..].join(" "),
            "tempo" => {
                let t: f32 = w.get(1).and_then(|x| x.parse().ok()).ok_or(format!("line {n}: 'tempo' needs a number of beats per minute"))?;
                if !(20.0..=300.0).contains(&t) {
                    return Err(format!("line {n}: tempo {t} is outside 20..300 beats per minute"));
                }
                s.tempo = t;
            }
            first => {
                let beat: f32 = first.parse().map_err(|_| format!("line {n}: expected 'name', 'tempo' or a beat number, found '{first}'"))?;
                if !beat.is_finite() || !(0.0..=4096.0).contains(&beat) {
                    return Err(format!("line {n}: beat {beat} is outside 0..4096"));
                }
                let limb = match w.get(1).copied() {
                    Some("left") => Limb::Left,
                    Some("right") => Limb::Right,
                    other => return Err(format!("line {n}: the limb is 'left' or 'right', found {}", other.map_or("nothing".to_string(), |o| format!("'{o}'")))),
                };
                let action = match w.get(2).copied() {
                    Some("step") => Action::Step,
                    Some("lift") => Action::Lift,
                    Some("stamp") => Action::Stamp,
                    Some("close") => Action::Close,
                    other => return Err(format!("line {n}: the action is step, lift, stamp or close, found {}", other.map_or("nothing".to_string(), |o| format!("'{o}'")))),
                };
                let dir = match w.get(3).copied() {
                    None => Dir::Place,
                    Some("forward") => Dir::Forward,
                    Some("back") => Dir::Back,
                    Some("place") => Dir::Place,
                    Some(o) => return Err(format!("line {n}: the direction is forward, back or place, found '{o}'")),
                };
                if w.len() > 4 {
                    return Err(format!("line {n}: unexpected '{}' after the direction", w[4]));
                }
                if s.events.len() >= MAX_EVENTS {
                    return Err(format!("line {n}: a score has at most {MAX_EVENTS} events"));
                }
                s.events.push(Event { beat, limb, action, dir, line: n });
            }
        }
    }
    if s.events.is_empty() {
        return Err("the score has no events".into());
    }
    s.events.sort_by(|a, b| a.beat.total_cmp(&b.beat));
    Ok(s)
}

/// Short illustrative patterns, as score text.
pub fn library() -> Vec<(&'static str, &'static str)> {
    vec![
        ("hora-basic", "name hora-basic\ntempo 112\n0 left step forward\n1 right step forward\n2 left step forward\n3 right lift\n4 right step forward\n5 left step forward\n6 right step forward\n7 left lift\n"),
        ("sarba-basic", "name sarba-basic\ntempo 150\n0 right step forward\n0.5 left step forward\n1 right step forward\n1.5 left stamp\n2 left step forward\n2.5 right step forward\n3 left step forward\n3.5 right stamp\n"),
        ("batuta-stamps", "name batuta-stamps\ntempo 132\n0 right stamp\n1 left stamp\n2 right stamp\n2.5 left stamp\n3 right stamp\n"),
    ]
}

/// Thigh and shin rotation (degrees from rest) for a pose of one leg.
fn pose(a: Action, d: Dir) -> (f32, f32) {
    let sign = match d {
        Dir::Forward => 1.0,
        Dir::Back => -1.0,
        Dir::Place => 0.0,
    };
    match a {
        Action::Step => (22.0 * sign, -4.0 * sign.abs()),
        Action::Close => (0.0, 0.0),
        Action::Lift => (45.0 + 10.0 * sign, -70.0),
        Action::Stamp => (8.0 * sign, 0.0),
    }
}

fn leg_roles(roles: &RoleMap, l: Limb) -> Result<(String, String), String> {
    let (a, b) = match l {
        Limb::Left => ("l", "near"),
        Limb::Right => ("r", "far"),
    };
    for s in [a, b] {
        let (t, sh) = (format!("thigh.{s}"), format!("shin.{s}"));
        if let (Some(tb), Some(sb)) = (roles.get(&t), roles.get(&sh)) {
            return Ok((tb.clone(), sb.clone()));
        }
    }
    Err(format!("this rig has no thigh and shin for the {} leg (roles thigh.{a}/shin.{a} or thigh.{b}/shin.{b}; give a map with --map)", if l == Limb::Left { "left" } else { "right" }))
}

/// Compile a score to rotation keys at frame `at`, `tempo` overriding the score's if given. The leg returns to rest one
/// beat after its last event. Existing keys of the two bones inside the span are replaced.
pub fn apply(p: &mut Project, roles: &RoleMap, s: &Score, at: f32, tempo: Option<f32>) -> Result<ApplyReport, String> {
    crate::roles::check_map(p, roles)?;
    let tempo = tempo.unwrap_or(s.tempo);
    if !(20.0..=300.0).contains(&tempo) || !at.is_finite() || at < 0.0 {
        return Err("tempo must be 20..300 and the start frame 0 or more".into());
    }
    if at > p.frames as f32 {
        return Err(format!("the start frame {at} is after the last frame of the project ({})", p.frames));
    }
    let fpb = p.fps * 60.0 / tempo;
    let mut played = 0;
    for limb in [Limb::Left, Limb::Right] {
        let evs: Vec<&Event> = s.events.iter().filter(|e| e.limb == limb).collect();
        if evs.is_empty() {
            continue;
        }
        let (thigh, shin) = leg_roles(roles, limb)?;
        let first = at + evs[0].beat * fpb;
        let Some(last_ev) = evs.last() else { continue };
        let end = at + (last_ev.beat + 1.0) * fpb;
        let mut keys: Vec<(f32, f32, f32)> = vec![(first, 0.0, 0.0)];
        for e in &evs {
            let (t, sh) = pose(e.action, e.dir);
            let f = at + e.beat * fpb;
            if e.action == Action::Stamp {
                // lift a little, then strike on the beat
                keys.push((f - fpb * 0.25, 18.0, -25.0));
            }
            keys.push((f, t, sh));
        }
        keys.push((end, 0.0, 0.0));
        for (name, idx) in [(thigh, 1usize), (shin, 2usize)] {
            let ch = p.channels.iter().position(|c| c.target == name && c.prop == Prop::BoneAngle && c.mode == crate::project::Mode::Replace && matches!(c.source, crate::project::Source::Keys { .. }));
            crate::chanmeta::assert_unlocked(p, &name, Prop::BoneAngle)?;
            let track = match ch {
                Some(i) => match &mut p.channels[i].source {
                    crate::project::Source::Keys { track } => track,
                    _ => unreachable!(),
                },
                None => {
                    p.channels.push(crate::project::Channel::keys(&name, Prop::BoneAngle, crate::anim::Track::new()));
                    let n = p.channels.len() - 1;
                    match &mut p.channels[n].source {
                        crate::project::Source::Keys { track } => track,
                        _ => unreachable!(),
                    }
                }
            };
            track.keys.retain(|k| k.frame < first - 1e-3 || k.frame > end + 1e-3);
            for k in &keys {
                let v = if idx == 1 { k.1 } else { k.2 };
                track.set_key(k.0, v, Ease::EaseInOut);
            }
            played += 1;
        }
    }
    Ok(ApplyReport { played, missing_roles: vec![] })
}

/// The score as a text staff: one row per half beat, one column per leg.
pub fn staff(s: &Score) -> String {
    let last = s.events.last().map_or(0.0, |e| e.beat);
    let rows = ((last * 2.0).ceil() as usize + 1).min(1024);
    let sym = |e: &Event| -> &'static str {
        match (e.action, e.dir) {
            (Action::Step, Dir::Forward) => "^ step",
            (Action::Step, Dir::Back) => "v step",
            (Action::Step, Dir::Place) => "o step",
            (Action::Lift, _) => "~ lift",
            (Action::Stamp, _) => "* stamp",
            (Action::Close, _) => "= close",
        }
    };
    let mut out = format!("{}{} beats per minute\n  beat | left     | right\n -----+----------+---------\n", if s.name.is_empty() { String::new() } else { format!("{}, ", s.name) }, s.tempo);
    for r in 0..rows {
        let beat = r as f32 / 2.0;
        let cell = |l: Limb| s.events.iter().filter(|e| e.limb == l && (e.beat - beat).abs() < 0.25).map(sym).collect::<Vec<_>>().join(",");
        out += &format!(" {beat:>4} | {:<8} | {}\n", cell(Limb::Left), cell(Limb::Right));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_the_library_and_names_errors_by_line() {
        for (n, t) in library() {
            let s = parse(t).unwrap_or_else(|e| panic!("{n}: {e}"));
            assert_eq!(s.name, n);
        }
        assert!(parse("tempo 5\n0 left step").unwrap_err().contains("line 1"));
        assert!(parse("0 up step").unwrap_err().contains("'up'"));
        assert!(parse("0 left jump").unwrap_err().contains("'jump'"));
        assert!(parse("0 left step sideways").unwrap_err().contains("'sideways'"));
        assert!(parse("0 left step forward now").unwrap_err().contains("'now'"));
        assert!(parse("# nothing").unwrap_err().contains("no events"));
        assert!(parse("-1 left step").is_err());
        assert!(parse("nan left step").is_err());
    }

    #[test]
    fn compiles_to_keys_on_the_legs_and_only_there() {
        let mut p = crate::demo::person();
        let roles = crate::roles::detect(&p).roles;
        let before = p.channels.len();
        let s = parse(library()[0].1).unwrap();
        let r = apply(&mut p, &roles, &s, 0.0, None).unwrap();
        assert_eq!(r.played, 4);
        assert!(p.channels.len() >= before);
        crate::Engine::new(p.clone()).expect("the edited project still compiles");
        let thigh = roles["thigh.near"].clone();
        let ch = p.channels.iter().find(|c| c.target == thigh && c.prop == Prop::BoneAngle).unwrap();
        if let crate::project::Source::Keys { track } = &ch.source {
            assert!(track.keys.iter().any(|k| (k.value - 22.0).abs() < 1e-3));
        }
    }

    #[test]
    fn a_rig_without_legs_is_refused_and_tempo_changes_the_timing() {
        let mut p = crate::demo::person();
        let s = parse("0 left step forward").unwrap();
        assert!(apply(&mut p, &RoleMap::new(), &s, 0.0, None).unwrap_err().contains("no thigh and shin"));
        let roles = crate::roles::detect(&p).roles;
        assert!(apply(&mut p, &roles, &s, 0.0, Some(5.0)).is_err());
        let mut a = crate::demo::person();
        let mut b = crate::demo::person();
        let s2 = parse("0 left step forward\n2 left lift").unwrap();
        apply(&mut a, &roles, &s2, 0.0, Some(60.0)).unwrap();
        apply(&mut b, &roles, &s2, 0.0, Some(120.0)).unwrap();
        let last = |p: &Project| {
            let t = &roles["thigh.near"];
            match &p.channels.iter().find(|c| &c.target == t && c.prop == Prop::BoneAngle).unwrap().source {
                crate::project::Source::Keys { track } => track.keys.iter().map(|k| k.frame).fold(0.0, f32::max),
                _ => 0.0,
            }
        };
        assert!(last(&a) > last(&b) * 1.5);
    }

    #[test]
    fn the_staff_shows_each_event_in_its_column() {
        let s = parse(library()[1].1).unwrap();
        let t = staff(&s);
        assert!(t.contains("* stamp") && t.contains("^ step"));
        assert!(t.lines().count() > 8);
    }
}
