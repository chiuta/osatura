// SPDX-License-Identifier: MPL-2.0
// Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio)
//! Collective puppetry, offline: many people each drive one named control of one character, and their input is merged
//! into the single performance that [`crate::liveinput::bake`] turns into keys.
//!
//! A *crowd file* names the controls (*slots*: a bone rotation or any other parameter, with its output range), who may
//! drive which slot (*seats*), and how several people on one slot are combined (mean or median). A *log* is a list of
//! `{who, slot, value, time}` entries, from any source: a relay, a script, a spreadsheet. This module checks the log
//! strictly and merges it; it does not open a network connection. A live relay is a separate piece of work that needs
//! its own security review (authentication, rate limits at the socket, abuse handling); everything it would have to
//! enforce is enforced here as well, so a log recorded from any relay can be replayed safely.
//!
//! Rules: unknown people and people writing to a slot that is not theirs are dropped; values must be finite and within
//! 0..1; more than `max_rate` entries per second from one person are dropped; one person has one seat.

use crate::liveinput::{InputEvent, InputSource, Mapping, ParamMap};
use crate::project::Prop;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub const MAX_SEATS: usize = 1000;
pub const MAX_SLOTS: usize = 64;
pub const MAX_LOG: usize = 2_000_000;
const MAX_TIME: f32 = 86400.0;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Slot {
    pub name: String,
    pub target: String,
    pub prop: Prop,
    #[serde(default)]
    pub out_min: f32,
    #[serde(default = "one")]
    pub out_max: f32,
    /// One-pole smoothing 0..1 (1 excluded) applied when baking.
    #[serde(default)]
    pub smooth: f32,
}

fn one() -> f32 {
    1.0
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Seat {
    pub who: String,
    pub slot: String,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Aggregate {
    #[default]
    Mean,
    /// Resists one person pushing a control to an extreme.
    Median,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Crowd {
    pub slots: Vec<Slot>,
    pub seats: Vec<Seat>,
    #[serde(default)]
    pub aggregate: Aggregate,
    /// Entries per second one person may send; the rest are dropped.
    #[serde(default = "rate")]
    pub max_rate: f32,
    /// Merge window in seconds: entries of one slot inside it are combined into one value.
    #[serde(default = "window")]
    pub window: f32,
}

fn rate() -> f32 {
    30.0
}
fn window() -> f32 {
    1.0 / 24.0
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    pub who: String,
    pub slot: String,
    pub value: f32,
    pub time: f32,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct CrowdReport {
    pub entries: usize,
    pub accepted: usize,
    pub unknown_person: usize,
    pub wrong_slot: usize,
    pub bad_value: usize,
    pub rate_limited: usize,
    pub merged_values: usize,
    pub per_slot: BTreeMap<String, usize>,
    /// Slots that received nothing: they keep whatever the project animates.
    pub silent_slots: Vec<String>,
}

fn ident(s: &str, what: &str) -> Result<(), String> {
    if s.is_empty() || s.len() > 48 || !s.chars().all(|c| c.is_alphanumeric() || matches!(c, '_' | '-' | '.' | ' ')) {
        return Err(format!("{what} '{}' must be 1..48 letters, digits, spaces, '_', '-' or '.'", s.chars().take(60).collect::<String>()));
    }
    Ok(())
}

impl Crowd {
    pub fn from_json(s: &str) -> Result<Crowd, String> {
        let c: Crowd = serde_json::from_str(s).map_err(|e| format!("bad crowd file: {e}"))?;
        c.validate()?;
        Ok(c)
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.slots.is_empty() || self.slots.len() > MAX_SLOTS {
            return Err(format!("a crowd has 1..{MAX_SLOTS} slots"));
        }
        if self.seats.is_empty() || self.seats.len() > MAX_SEATS {
            return Err(format!("a crowd has 1..{MAX_SEATS} seats"));
        }
        let mut names = BTreeSet::new();
        let mut targets = BTreeSet::new();
        for s in &self.slots {
            ident(&s.name, "slot name")?;
            if !names.insert(s.name.as_str()) {
                return Err(format!("slot '{}' is listed twice", s.name));
            }
            if !targets.insert((s.target.as_str(), format!("{:?}", s.prop))) {
                return Err(format!("two slots drive {}.{:?}", s.target, s.prop));
            }
            if !(s.out_min.is_finite() && s.out_max.is_finite() && s.smooth.is_finite()) || !(0.0..1.0).contains(&s.smooth) {
                return Err(format!("slot '{}': range must be finite and smooth within 0..1", s.name));
            }
        }
        let mut who = BTreeSet::new();
        for s in &self.seats {
            ident(&s.who, "person")?;
            if !names.contains(s.slot.as_str()) {
                return Err(format!("{} sits at slot '{}', which does not exist", s.who, s.slot));
            }
            if !who.insert(s.who.as_str()) {
                return Err(format!("{} has more than one seat", s.who));
            }
        }
        if !(self.max_rate.is_finite() && self.max_rate >= 1.0 && self.max_rate <= 1000.0) {
            return Err("max_rate is 1..1000 entries per second".into());
        }
        if !(self.window.is_finite() && self.window >= 0.005 && self.window <= 5.0) {
            return Err("window is 0.005..5 seconds".into());
        }
        Ok(())
    }

    /// The live-input mapping that turns the merged values into parameters.
    pub fn mapping(&self) -> Mapping {
        Mapping {
            params: self
                .slots
                .iter()
                .enumerate()
                .map(|(i, s)| ParamMap { out_min: s.out_min, out_max: s.out_max, smooth: s.smooth, ..ParamMap::new(InputSource::GamepadAxis, &format!("0:{i}"), &s.target, s.prop) })
                .collect(),
            triggers: vec![],
        }
    }
}

/// Check and merge a log. Entries need not be sorted.
pub fn merge(c: &Crowd, log: &[Entry]) -> Result<(Vec<InputEvent>, CrowdReport), String> {
    c.validate()?;
    if log.len() > MAX_LOG {
        return Err(format!("the log has more than {MAX_LOG} entries"));
    }
    let seat: BTreeMap<&str, &str> = c.seats.iter().map(|s| (s.who.as_str(), s.slot.as_str())).collect();
    let slot_idx: BTreeMap<&str, usize> = c.slots.iter().enumerate().map(|(i, s)| (s.name.as_str(), i)).collect();
    let mut rep = CrowdReport { entries: log.len(), ..Default::default() };
    let mut sorted: Vec<&Entry> = log.iter().collect();
    sorted.sort_by(|a, b| a.time.total_cmp(&b.time));
    // rate limit: per person, count entries in the current whole second
    let mut sec: BTreeMap<&str, (i64, u32)> = BTreeMap::new();
    // bucket -> slot -> person -> latest value
    let mut buckets: BTreeMap<i64, BTreeMap<usize, BTreeMap<&str, f32>>> = BTreeMap::new();
    for e in sorted {
        if !e.time.is_finite() || e.time < 0.0 || e.time > MAX_TIME || !e.value.is_finite() || !(0.0..=1.0).contains(&e.value) {
            rep.bad_value += 1;
            continue;
        }
        let Some(&my) = seat.get(e.who.as_str()) else {
            rep.unknown_person += 1;
            continue;
        };
        if my != e.slot {
            rep.wrong_slot += 1;
            continue;
        }
        let s = e.time.floor() as i64;
        let ent = sec.entry(e.who.as_str()).or_insert((s, 0));
        if ent.0 != s {
            *ent = (s, 0);
        }
        ent.1 += 1;
        if ent.1 as f32 > c.max_rate {
            rep.rate_limited += 1;
            continue;
        }
        rep.accepted += 1;
        *rep.per_slot.entry(e.slot.clone()).or_default() += 1;
        let b = (e.time / c.window).floor() as i64;
        buckets.entry(b).or_default().entry(slot_idx[e.slot.as_str()]).or_default().insert(e.who.as_str(), e.value);
    }
    let mut out = Vec::new();
    for (b, slots) in buckets {
        for (i, people) in slots {
            let mut v: Vec<f32> = people.values().copied().collect();
            let val = match c.aggregate {
                Aggregate::Mean => v.iter().sum::<f32>() / v.len() as f32,
                Aggregate::Median => {
                    v.sort_by(|a, b| a.total_cmp(b));
                    let n = v.len();
                    if n % 2 == 1 { v[n / 2] } else { (v[n / 2 - 1] + v[n / 2]) / 2.0 }
                }
            };
            out.push(InputEvent { source: InputSource::GamepadAxis, id: format!("0:{i}"), value: val, time: b as f32 * c.window });
        }
    }
    rep.merged_values = out.len();
    rep.silent_slots = c.slots.iter().filter(|s| !rep.per_slot.contains_key(&s.name)).map(|s| s.name.clone()).collect();
    Ok((out, rep))
}

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    fn unit(&mut self) -> f32 {
        (self.next() >> 40) as f32 / (1u64 << 24) as f32
    }
}

/// A made-up performance for trying a crowd file: everybody wanders on their own slot at 10 Hz. With `abusive`, three
/// more senders try what a hostile crowd would: an unknown person flooding, a seated person writing to somebody
/// else's slot, and out-of-range and non-finite-looking values.
pub fn simulate(c: &Crowd, seconds: f32, seed: u64, abusive: bool) -> Result<Vec<Entry>, String> {
    c.validate()?;
    if !(seconds.is_finite() && seconds > 0.0 && seconds <= 600.0) {
        return Err("seconds is 0..600".into());
    }
    let mut rng = Rng(seed ^ 0xC0FF_EE00);
    let steps = (seconds * 10.0) as usize;
    let mut out = Vec::new();
    for s in &c.seats {
        let mut v = rng.unit();
        for k in 0..steps {
            v = (v + (rng.unit() - 0.5) * 0.2).clamp(0.0, 1.0);
            out.push(Entry { who: s.who.clone(), slot: s.slot.clone(), value: v, time: k as f32 / 10.0 });
        }
    }
    if abusive {
        for k in 0..(seconds * 1000.0) as usize {
            out.push(Entry { who: "mallory".into(), slot: c.slots[0].name.clone(), value: 1.0, time: k as f32 / 1000.0 });
        }
        if c.slots.len() > 1 {
            let s = &c.seats[0];
            let Some(other) = c.slots.iter().find(|x| x.name != s.slot) else { return Ok(out) };
            for k in 0..(seconds * 10.0) as usize {
                out.push(Entry { who: s.who.clone(), slot: other.name.clone(), value: 1.0, time: k as f32 / 10.0 });
            }
        }
        for k in 0..(seconds * 10.0) as usize {
            out.push(Entry { who: c.seats[0].who.clone(), slot: c.seats[0].slot.clone(), value: if k % 2 == 0 { 7.5 } else { -3.0 }, time: k as f32 / 10.0 + 0.05 });
        }
    }
    out.sort_by(|a, b| a.time.total_cmp(&b.time));
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn crowd() -> Crowd {
        Crowd::from_json(r#"{"slots":[{"name":"arm","target":"arm_up","prop":"bone_angle","out_min":-40,"out_max":60},{"name":"head","target":"head","prop":"bone_angle","out_min":-20,"out_max":20}],
            "seats":[{"who":"ana","slot":"arm"},{"who":"bo","slot":"arm"},{"who":"cy","slot":"arm"},{"who":"di","slot":"head"}]}"#)
        .unwrap()
    }

    fn e(who: &str, slot: &str, value: f32, time: f32) -> Entry {
        Entry { who: who.into(), slot: slot.into(), value, time }
    }

    #[test]
    fn median_resists_one_extreme_and_mean_does_not() {
        let log = vec![e("ana", "arm", 0.4, 0.0), e("bo", "arm", 0.5, 0.0), e("cy", "arm", 1.0, 0.0)];
        let mut c = crowd();
        let (ev, _) = merge(&c, &log).unwrap();
        assert!((ev[0].value - (0.4 + 0.5 + 1.0) / 3.0).abs() < 1e-6);
        c.aggregate = Aggregate::Median;
        let (ev, _) = merge(&c, &log).unwrap();
        assert!((ev[0].value - 0.5).abs() < 1e-6);
    }

    #[test]
    fn hostile_entries_are_counted_and_dropped() {
        let c = crowd();
        let mut log = vec![e("ana", "arm", 0.5, 0.0), e("zed", "arm", 0.9, 0.0), e("di", "arm", 0.9, 0.0), e("ana", "arm", 5.0, 0.1), e("ana", "arm", f32::NAN, 0.2), e("ana", "arm", 0.5, -1.0), e("ana", "arm", 0.5, f32::INFINITY)];
        for k in 0..100 {
            log.push(e("bo", "arm", 0.5, 2.0 + k as f32 * 0.005));
        }
        let (_, r) = merge(&c, &log).unwrap();
        assert_eq!(r.unknown_person, 1);
        assert_eq!(r.wrong_slot, 1);
        assert_eq!(r.bad_value, 4);
        assert_eq!(r.rate_limited, 70, "{r:?}");
        assert_eq!(r.accepted, 31);
        assert_eq!(r.silent_slots, vec!["head".to_string()]);
    }

    #[test]
    fn the_file_is_checked() {
        let bad = |s: &str| Crowd::from_json(s).unwrap_err();
        let slot = r#"{"name":"a","target":"t","prop":"bone_angle"}"#;
        assert!(bad(&format!(r#"{{"slots":[{slot},{slot}],"seats":[{{"who":"x","slot":"a"}}]}}"#)).contains("twice"));
        assert!(bad(&format!(r#"{{"slots":[{slot}],"seats":[{{"who":"x","slot":"zz"}}]}}"#)).contains("does not exist"));
        assert!(bad(&format!(r#"{{"slots":[{slot}],"seats":[{{"who":"x","slot":"a"}},{{"who":"x","slot":"a"}}]}}"#)).contains("more than one seat"));
        assert!(bad(&format!(r#"{{"slots":[{slot}],"seats":[{{"who":"x\n","slot":"a"}}]}}"#)).contains("person"));
        assert!(bad(&format!(r#"{{"slots":[{slot}],"seats":[{{"who":"x","slot":"a"}}],"max_rate":0}}"#)).contains("max_rate"));
        assert!(bad(&format!(r#"{{"slots":[{slot}],"seats":[{{"who":"x","slot":"a"}}],"surprise":1}}"#)).contains("bad crowd file"));
    }

    #[test]
    fn the_abusive_simulation_cannot_change_the_result() {
        let c = crowd();
        let calm = simulate(&c, 5.0, 3, false).unwrap();
        let rough = simulate(&c, 5.0, 3, true).unwrap();
        let (a, _) = merge(&c, &calm).unwrap();
        let (b, r) = merge(&c, &rough).unwrap();
        assert!(r.unknown_person >= 4000 && r.wrong_slot > 0 && r.bad_value > 0);
        // the seated person's out-of-range entries are dropped; what they send inside the range is unchanged,
        // so the merged performance is the same
        assert_eq!(a.len(), b.len());
        assert!(a.iter().zip(&b).all(|(x, y)| x.id == y.id && (x.value - y.value).abs() < 1e-6));
    }

    #[test]
    fn simulation_is_deterministic_and_bounded() {
        let c = crowd();
        assert_eq!(simulate(&c, 2.0, 9, false).unwrap(), simulate(&c, 2.0, 9, false).unwrap());
        assert!(simulate(&c, 0.0, 9, false).is_err());
        assert!(simulate(&c, 601.0, 9, false).is_err());
    }
}
