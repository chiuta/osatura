// SPDX-License-Identifier: MPL-2.0
// Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio)
//! A timeline you can hear: the motion of bone tips as sound.
//!
//! Own design from textbook pieces (a phase-accumulating sine oscillator, the equal-power pan law already used by
//! [`crate::stereopan`], a pentatonic scale in equal temperament). Each chosen bone is one voice:
//!
//! * **loudness** follows the speed of the bone's tip, so a hold is silence and an even move is an even tone;
//! * **pitch** starts from the voice's own note and rises up to a fifth as the tip moves up the stage;
//! * **pan** follows the tip from the left to the right edge of the stage;
//! * a short **tick** marks every key frame of a keyed channel that targets the bone.
//!
//! An abrupt change of speed (a "stumble") is audible as a jump in loudness; the same frames are listed in the
//! returned report as text, so the result is usable without hearing it and without seeing the screen.
//!
//! What this is not: it has not been tried with blind or low-vision animators, the mapping is one fixed choice
//! (not configurable beyond the options below), and it sonifies bone tips only (not layers, cameras or effects).

use crate::engine::Engine;
use crate::math::Vec2;
use crate::project::Source;

#[derive(Clone, Debug, PartialEq)]
pub struct SonifyOptions {
    /// Samples per second of the output (8000..=96000).
    pub rate: u32,
    /// Bones to voice; empty = the bones whose tips travel the furthest, at most `max_voices` and one per chain
    /// (a bone is passed over when a bone above or below it in the hierarchy already has a voice, or when its tip
    /// makes nearly the same moves as one that has).
    pub bones: Vec<String>,
    pub max_voices: usize,
    /// Mark key frames with ticks.
    pub ticks: bool,
    /// Playback speed: 1 = the project's frame rate, 0.5 = half speed (twice as long).
    pub speed: f32,
}

impl Default for SonifyOptions {
    fn default() -> Self {
        SonifyOptions { rate: 44_100, bones: vec![], max_voices: 5, ticks: true, speed: 1.0 }
    }
}

#[derive(Clone, Debug, PartialEq, serde::Serialize)]
pub struct Voice {
    pub bone: String,
    /// The voice's note at the bottom of the stage, Hz (a fifth above it at the top).
    pub base_hz: f32,
    /// Stage units the tip travels over the whole timeline.
    pub travel: f32,
    /// Fastest tip speed, stage units per frame.
    pub peak_speed: f32,
    /// Key frames that got a tick.
    pub key_frames: Vec<f32>,
}

/// A frame where a tip's speed changes abruptly compared with the frame before.
#[derive(Clone, Debug, PartialEq, serde::Serialize)]
pub struct Stumble {
    pub bone: String,
    pub frame: u32,
    /// Speed before and after, stage units per frame.
    pub before: f32,
    pub after: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Sonification {
    pub rate: u32,
    /// Interleaved stereo samples in -1..1.
    pub samples: Vec<f32>,
    pub voices: Vec<Voice>,
    pub stumbles: Vec<Stumble>,
    pub seconds: f32,
}

/// Longest output accepted, seconds (a guard on memory: 10 minutes of stereo float at 96 kHz is 460 MB).
pub const MAX_SECONDS: f32 = 600.0;

/// Major pentatonic steps in semitones, repeated over octaves: voices never clash harshly.
const SCALE: [i32; 5] = [0, 2, 4, 7, 9];

fn tips(e: &Engine, bone: usize) -> Vec<Vec2> {
    let len = e.project.bones[bone].length;
    (0..=e.project.frames).map(|f| e.evaluate(f as f32).world[bone].apply(Vec2::new(len, 0.0))).collect()
}

fn dist(a: Vec2, b: Vec2) -> f32 {
    ((a.x - b.x).powi(2) + (a.y - b.y).powi(2)).sqrt()
}

pub fn sonify(e: &Engine, o: &SonifyOptions) -> Result<Sonification, String> {
    let p = &e.project;
    if !(8_000..=96_000).contains(&o.rate) {
        return Err(format!("the sample rate must be 8000..96000, got {}", o.rate));
    }
    if !(o.speed.is_finite() && o.speed >= 0.05 && o.speed <= 8.0) {
        return Err(format!("the speed must be 0.05..8, got {}", o.speed));
    }
    if p.frames == 0 || !(p.fps.is_finite() && p.fps > 0.0) {
        return Err("the project has no frames to play".into());
    }
    let seconds = p.frames as f32 / p.fps / o.speed;
    if seconds > MAX_SECONDS {
        return Err(format!("the sound would last {seconds:.0} s, over the {MAX_SECONDS:.0} s limit (raise the speed)"));
    }
    e.check_all_frames_finite()?;
    // choose the bones
    let mut chosen: Vec<(usize, Vec<Vec2>, f32)> = Vec::new();
    if o.bones.is_empty() {
        for b in 0..p.bones.len() {
            let t = tips(e, b);
            let travel: f32 = t.windows(2).map(|w| dist(w[0], w[1])).sum();
            if travel > 1e-3 {
                chosen.push((b, t, travel));
            }
        }
        chosen.sort_by(|a, b| b.2.total_cmp(&a.2).then(a.0.cmp(&b.0)));
        // one voice per limb: a bone is skipped when a bone above or below it in the same chain already has a voice
        // (a hand and its fingers travel together and would only double each other)
        let parent = |b: usize| p.bones[b].parent.as_ref().and_then(|n| p.bones.iter().position(|x| &x.name == n));
        let is_ancestor = |a: usize, mut b: usize| {
            while let Some(q) = parent(b) {
                if q == a {
                    return true;
                }
                b = q;
            }
            false
        };
        let mut kept: Vec<(usize, Vec<Vec2>, f32)> = Vec::new();
        for c in chosen {
            // ... or when its tip makes nearly the same moves as a kept voice (two fingers of one hand): the mean
            // difference between their frame-to-frame steps is under a quarter of the mean step
            let same_moves = |k: &(usize, Vec<Vec2>, f32)| {
                let diff: f32 = c.1.windows(2).zip(k.1.windows(2)).map(|(a, b)| dist(Vec2::new(a[1].x - a[0].x, a[1].y - a[0].y), Vec2::new(b[1].x - b[0].x, b[1].y - b[0].y))).sum();
                diff < 0.25 * c.2
            };
            if kept.len() < o.max_voices.clamp(1, 16) && !kept.iter().any(|k| is_ancestor(k.0, c.0) || is_ancestor(c.0, k.0) || same_moves(k)) {
                kept.push(c);
            }
        }
        chosen = kept;
        chosen.sort_by_key(|c| c.0);
    } else {
        if o.bones.len() > 16 {
            return Err("at most 16 bones can be voiced at once".into());
        }
        for name in &o.bones {
            let b = p.bones.iter().position(|x| &x.name == name).ok_or_else(|| format!("no bone named '{name}'"))?;
            if chosen.iter().any(|c| c.0 == b) {
                return Err(format!("bone '{name}' is listed twice"));
            }
            let t = tips(e, b);
            let travel = t.windows(2).map(|w| dist(w[0], w[1])).sum();
            chosen.push((b, t, travel));
        }
    }
    let n = (seconds * o.rate as f32).ceil() as usize;
    let mut samples = vec![0.0f32; n * 2];
    let mut voices = Vec::new();
    let mut stumbles = Vec::new();
    let peak_all = chosen.iter().flat_map(|c| c.1.windows(2).map(|w| dist(w[0], w[1]))).fold(0.0f32, f32::max).max(1e-6);
    let gain = 0.8 / chosen.len().max(1) as f32;
    let (w, h) = (p.width.max(1.0), p.height.max(1.0));
    let frames_per_sample = p.fps * o.speed / o.rate as f32;
    for (vi, (b, t, travel)) in chosen.iter().enumerate() {
        let name = p.bones[*b].name.clone();
        let semis = SCALE[vi % 5] + 12 * (vi / 5) as i32;
        let base_hz = 220.0 * 2f32.powf(semis as f32 / 12.0);
        // speed[f] = distance covered between frame f and f+1
        let speed: Vec<f32> = t.windows(2).map(|x| dist(x[0], x[1])).collect();
        let peak = speed.iter().copied().fold(0.0, f32::max);
        for f in 1..speed.len() {
            let (a, c) = (speed[f - 1], speed[f]);
            let floor = 0.02 * peak_all;
            // a jump by a factor of three or more, between two speeds that are not both near rest
            if a.max(c) > 0.15 * peak_all && (a.max(floor) / c.max(floor)).max(c.max(floor) / a.max(floor)) >= 3.0 {
                stumbles.push(Stumble { bone: name.clone(), frame: f as u32, before: a, after: c });
            }
        }
        let mut phase = 0.0f64;
        for i in 0..n {
            let ff = (i as f32 * frames_per_sample).min(p.frames as f32 - 1e-4);
            let k = ff.floor() as usize;
            let u = ff - k as f32;
            let k1 = (k + 1).min(speed.len() - 1);
            // loudness: speed, linearly interpolated between frame midpoints, on a square-root curve so slow moves stay audible
            let s = speed[k.min(speed.len() - 1)] * (1.0 - u) + speed[k1] * u;
            let amp = (s / peak_all).sqrt() * gain;
            let pos = Vec2::new(t[k].x * (1.0 - u) + t[k + 1].x * u, t[k].y * (1.0 - u) + t[k + 1].y * u);
            // stage y grows downward: the top of the stage is the high note
            let up = (1.0 - pos.y / h).clamp(0.0, 1.0);
            let hz = base_hz * 2f32.powf(up * 7.0 / 12.0);
            phase += hz as f64 / o.rate as f64;
            phase -= phase.floor();
            let v = (phase * std::f64::consts::TAU).sin() as f32 * amp;
            let pan = (pos.x / w).clamp(0.0, 1.0) * std::f32::consts::FRAC_PI_2;
            samples[i * 2] += v * pan.cos();
            samples[i * 2 + 1] += v * pan.sin();
        }
        let mut key_frames: Vec<f32> = Vec::new();
        if o.ticks {
            for c in p.channels.iter().filter(|c| c.target == name) {
                if let Source::Keys { track } = &c.source {
                    key_frames.extend(track.keys.iter().map(|k| k.frame).filter(|f| f.is_finite() && *f >= 0.0 && *f <= p.frames as f32));
                }
            }
            key_frames.sort_by(f32::total_cmp);
            key_frames.dedup();
            let tick_len = (o.rate as f32 * 0.012) as usize;
            for kf in &key_frames {
                let start = (kf / frames_per_sample) as usize;
                for j in 0..tick_len {
                    let Some(i) = Some(start + j).filter(|i| *i < n) else { break };
                    let env = 1.0 - j as f32 / tick_len as f32;
                    let v = (j as f32 * base_hz * 4.0 * std::f32::consts::TAU / o.rate as f32).sin() * env * env * gain * 0.6;
                    samples[i * 2] += v * std::f32::consts::FRAC_1_SQRT_2;
                    samples[i * 2 + 1] += v * std::f32::consts::FRAC_1_SQRT_2;
                }
            }
        }
        voices.push(Voice { bone: name, base_hz, travel: *travel, peak_speed: peak, key_frames });
    }
    // 5 ms fades at both ends so the file does not click; then a hard safety clamp
    let fade = ((o.rate as f32 * 0.005) as usize).min(n / 2);
    for j in 0..fade {
        let g = j as f32 / fade as f32;
        for c in 0..2 {
            samples[j * 2 + c] *= g;
            samples[(n - 1 - j) * 2 + c] *= g;
        }
    }
    for s in &mut samples {
        *s = s.clamp(-1.0, 1.0);
    }
    stumbles.sort_by(|a, b| a.frame.cmp(&b.frame).then(a.bone.cmp(&b.bone)));
    Ok(Sonification { rate: o.rate, samples, voices, stumbles, seconds })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::anim::{Ease, Key, Track};
    use crate::project::{Bone, Channel, Project, Prop};

    /// One bone that turns through `keys` (frame, degrees).
    fn arm(keys: &[(f32, f32)], ease: Ease) -> Engine {
        let mut p = Project::new("s", 200.0, 200.0, 24.0, 48);
        p.bones.push(Bone::new("arm", None, 60.0, Vec2::new(100.0, 100.0), 0.0));
        p.bones.push(Bone::new("still", None, 30.0, Vec2::new(20.0, 20.0), 0.0));
        let track = Track { keys: keys.iter().map(|(f, v)| Key { frame: *f, value: *v, ease }).collect(), extrapolate: Default::default() };
        p.channels.push(Channel { target: "arm".into(), prop: Prop::BoneAngle, source: Source::Keys { track }, mode: Default::default(), weight: 1.0 });
        Engine::new(p).unwrap()
    }

    fn rms(s: &[f32]) -> f32 {
        (s.iter().map(|x| x * x).sum::<f32>() / s.len().max(1) as f32).sqrt()
    }

    #[test]
    fn a_hold_is_silent_and_a_move_sounds() {
        // moves over frames 0..24, holds 24..48
        let e = arm(&[(0.0, 0.0), (24.0, 90.0), (48.0, 90.0)], Ease::Linear);
        let s = sonify(&e, &SonifyOptions { ticks: false, ..Default::default() }).unwrap();
        assert_eq!(s.voices.len(), 1, "the still bone travels nowhere and gets no voice");
        assert_eq!(s.voices[0].bone, "arm");
        assert_eq!(s.samples.len(), 2 * 44_100 * 2);
        let half = s.samples.len() / 2;
        let (moving, held) = (rms(&s.samples[half / 8..half * 7 / 8]), rms(&s.samples[half + half / 8..half * 2 - half / 8]));
        assert!(moving > 0.05, "moving part rms {moving}");
        assert!(held < 1e-4, "held part rms {held}");
        assert!(s.samples.iter().all(|x| x.is_finite() && x.abs() <= 1.0));
        // deterministic
        assert_eq!(s, sonify(&e, &SonifyOptions { ticks: false, ..Default::default() }).unwrap());
    }

    #[test]
    fn an_abrupt_change_of_speed_is_reported_and_an_even_move_is_not() {
        let even = arm(&[(0.0, 0.0), (48.0, 90.0)], Ease::Linear);
        assert!(sonify(&even, &Default::default()).unwrap().stumbles.is_empty());
        // slow for 30 frames, then five times faster
        let jerky = arm(&[(0.0, 0.0), (30.0, 15.0), (48.0, 60.0)], Ease::Linear);
        let s = sonify(&jerky, &Default::default()).unwrap();
        assert!(s.stumbles.iter().any(|x| x.bone == "arm" && (29..=31).contains(&x.frame) && x.after > x.before * 3.0), "{:?}", s.stumbles);
        // the start of a move after a hold is a start, not a stumble worth hiding: it is reported too
        let start = arm(&[(0.0, 0.0), (24.0, 0.0), (48.0, 90.0)], Ease::Linear);
        assert!(sonify(&start, &Default::default()).unwrap().stumbles.iter().any(|x| (23..=25).contains(&x.frame)));
    }

    #[test]
    fn ticks_mark_key_frames_and_options_are_checked() {
        let e = arm(&[(0.0, 0.0), (24.0, 0.0), (48.0, 0.0)], Ease::Linear);
        // nothing moves: with a named bone the only sound is the ticks
        let o = SonifyOptions { bones: vec!["arm".into()], ..Default::default() };
        let s = sonify(&e, &o).unwrap();
        assert_eq!(s.voices[0].key_frames, vec![0.0, 24.0, 48.0]);
        let at = |sec: f32| rms(&s.samples[(sec * 44_100.0) as usize * 2..(sec * 44_100.0) as usize * 2 + 400]);
        assert!(at(1.0) > 0.01, "tick at the key on frame 24");
        assert!(at(0.5) < 1e-6, "silence between keys");
        let silent = sonify(&e, &SonifyOptions { ticks: false, ..o.clone() }).unwrap();
        assert!(rms(&silent.samples) < 1e-9);
        assert!(sonify(&e, &SonifyOptions { bones: vec!["nope".into()], ..Default::default() }).unwrap_err().contains("no bone"));
        assert!(sonify(&e, &SonifyOptions { bones: vec!["arm".into(), "arm".into()], ..Default::default() }).is_err());
        assert!(sonify(&e, &SonifyOptions { rate: 100, ..Default::default() }).is_err());
        assert!(sonify(&e, &SonifyOptions { speed: 0.0, ..Default::default() }).is_err());
        let slow = sonify(&e, &SonifyOptions { speed: 0.5, ..o }).unwrap();
        assert_eq!(slow.samples.len(), s.samples.len() * 2);
    }

    #[test]
    fn bones_that_move_together_share_one_voice() {
        let mut p = Project::new("s", 200.0, 200.0, 24.0, 24);
        p.bones.push(Bone::new("hand", None, 40.0, Vec2::new(100.0, 100.0), 0.0));
        p.bones.push(Bone::new("finger1", Some("hand"), 10.0, Vec2::new(40.0, -2.0), 0.0));
        p.bones.push(Bone::new("finger2", Some("hand"), 10.0, Vec2::new(40.0, 2.0), 0.0));
        p.bones.push(Bone::new("other", None, 30.0, Vec2::new(30.0, 30.0), 0.0));
        let turn = |b: &str, deg: f32| Channel { target: b.into(), prop: Prop::BoneAngle, source: Source::Keys { track: Track { keys: vec![Key { frame: 0.0, value: 0.0, ease: Ease::Linear }, Key { frame: 24.0, value: deg, ease: Ease::Linear }], extrapolate: Default::default() } }, mode: Default::default(), weight: 1.0 };
        p.channels = vec![turn("hand", 90.0), turn("other", -40.0)];
        let s = sonify(&Engine::new(p).unwrap(), &Default::default()).unwrap();
        let names: Vec<&str> = s.voices.iter().map(|v| v.bone.as_str()).collect();
        assert_eq!(names.len(), 2, "{names:?}");
        assert!(names.contains(&"other") && names.iter().filter(|n| n.starts_with("finger") || **n == "hand").count() == 1, "{names:?}");
    }

    #[test]
    fn the_demo_projects_sonify_without_clipping() {
        for p in [crate::demo::project(), crate::demo::person()] {
            let e = Engine::new(p).unwrap();
            let s = sonify(&e, &Default::default()).unwrap();
            assert!(!s.voices.is_empty() && s.voices.len() <= 5);
            let peak = s.samples.iter().fold(0.0f32, |m, x| m.max(x.abs()));
            assert!(peak > 0.01 && peak <= 1.0, "peak {peak}");
        }
    }
}
