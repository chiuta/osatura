// SPDX-License-Identifier: MPL-2.0
// Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio)
//! Skeleton roles and motion packs.
//!
//! A *role map* names the anatomical job of a bone (`hips`, `spine.0`, `head`, `thigh.l`, `foot.r` ...), guessed from
//! bone names with the same classifier the mocap importer uses, or given by hand. A *motion pack* is an ordinary
//! take library whose tracks are keyed by role instead of by bone name, so a walk recorded on one rig plays on any
//! other rig that has the same roles. Only bone rotation is carried: positions and scales depend on the size of the
//! rig and do not transfer. The two rigs should stand in a similar rest pose; the rotations are deltas from rest.

use crate::mocap::{classify, Role, Side};
use crate::motionlib::{self, Library};
use crate::project::{Mode, Project, Prop, Source};
use std::collections::BTreeMap;

/// Role name -> bone name.
pub type RoleMap = BTreeMap<String, String>;

#[derive(Clone, Debug, PartialEq, serde::Serialize)]
pub struct Detection {
    pub roles: RoleMap,
    /// Bones that matched no role (props, hair, fingers, face ...).
    pub unassigned: Vec<String>,
    /// Roles with several candidates: the shallowest bone was kept, the others are listed here.
    pub ambiguous: Vec<(String, Vec<String>)>,
}

fn depth(p: &Project, name: &str) -> usize {
    let mut d = 0;
    let mut cur = name.to_string();
    while let Some(par) = p.bones.iter().find(|b| b.name == cur).and_then(|b| b.parent.clone()) {
        d += 1;
        cur = par;
        if d > p.bones.len() {
            break;
        }
    }
    d
}

fn base(role: Role) -> Option<&'static str> {
    Some(match role {
        Role::Hips => "hips",
        Role::Spine => "spine",
        Role::Neck => "neck",
        Role::Head => "head",
        Role::Clavicle => "clavicle",
        Role::UpperArm => "upper_arm",
        Role::ForeArm => "fore_arm",
        Role::Hand => "hand",
        Role::Thigh => "thigh",
        Role::Shin => "shin",
        Role::Foot => "foot",
        Role::Toe => "toe",
        Role::Finger | Role::Other => return None,
    })
}

/// Guess a role for every bone. Sided roles get `.l` or `.r` (side views: `.far` and `.near`); several spine bones become `spine.0`, `spine.1` ... from the root up.
pub fn detect(p: &Project) -> Detection {
    let mut groups: BTreeMap<String, Vec<(usize, f32, String)>> = BTreeMap::new();
    let mut unassigned = Vec::new();
    for b in &p.bones {
        let t = classify(&b.name);
        let Some(r) = base(t.role).filter(|_| t.conf >= 0.5) else {
            unassigned.push(b.name.clone());
            continue;
        };
        let sided = !matches!(t.role, Role::Hips | Role::Spine | Role::Neck | Role::Head);
        let key = match (sided, t.side) {
            (true, Some(Side::Left)) => format!("{r}.l"),
            (true, Some(Side::Right)) => format!("{r}.r"),
            // side views have no left and right: the far limb is marked `far` in its name, the other one is the near limb
            (true, None) => {
                if crate::mocap::normalize_name(&b.name).iter().any(|w| w == "far") {
                    format!("{r}.far")
                } else {
                    format!("{r}.near")
                }
            }
            _ => r.to_string(),
        };
        groups.entry(key).or_default().push((depth(p, &b.name), t.conf, b.name.clone()));
    }
    let mut roles = RoleMap::new();
    let mut ambiguous = Vec::new();
    for (key, mut v) in groups {
        v.sort_by(|a, b| a.0.cmp(&b.0).then(b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal)).then(a.2.cmp(&b.2)));
        if key == "spine" {
            for (i, (_, _, n)) in v.iter().enumerate() {
                roles.insert(format!("spine.{i}"), n.clone());
            }
            continue;
        }
        if v.len() > 1 {
            ambiguous.push((key.clone(), v.iter().skip(1).map(|x| x.2.clone()).collect()));
            unassigned.extend(v.iter().skip(1).map(|x| x.2.clone()));
        }
        roles.insert(key, v[0].2.clone());
    }
    Detection { roles, unassigned, ambiguous }
}

/// A role map given by hand must name existing bones, one role per bone.
pub fn check_map(p: &Project, m: &RoleMap) -> Result<(), String> {
    let mut seen: BTreeMap<&str, &str> = BTreeMap::new();
    for (r, b) in m {
        if !p.bones.iter().any(|x| &x.name == b) {
            return Err(format!("role '{r}' names the bone '{b}', which this project does not have"));
        }
        if let Some(prev) = seen.insert(b.as_str(), r.as_str()) {
            return Err(format!("the bone '{b}' is given two roles ('{prev}' and '{r}')"));
        }
    }
    Ok(())
}

#[derive(Clone, Debug, PartialEq, serde::Serialize)]
pub struct PackReport {
    pub tracks: usize,
    /// Keyed targets that were not stored: not a bone rotation, or a bone without a role.
    pub skipped: Vec<String>,
}

/// Record `[from, to]` of the project as the take `name`, keyed by role.
pub fn pack_record(lib: &mut Library, p: &Project, roles: &RoleMap, name: &str, from: f32, to: f32) -> Result<PackReport, String> {
    check_map(p, roles)?;
    let by_bone: BTreeMap<&str, &str> = roles.iter().map(|(r, b)| (b.as_str(), r.as_str())).collect();
    let mut keep: Vec<String> = Vec::new();
    let mut skipped = Vec::new();
    for c in &p.channels {
        if !matches!(c.source, Source::Keys { .. }) || !(c.mode == Mode::Replace || c.mode == Mode::Add) {
            continue;
        }
        // an additive track would come back as a replacing one, which is a different motion: leave it out and say so
        if c.prop == Prop::BoneAngle && c.mode == Mode::Replace && by_bone.contains_key(c.target.as_str()) {
            keep.push(c.target.clone());
        } else {
            let s = format!("{}:{:?}", c.target, c.prop);
            if !skipped.contains(&s) {
                skipped.push(s);
            }
        }
    }
    if keep.is_empty() {
        return Err("no keyed bone rotation with a role in this project".into());
    }
    let mut q = p.clone();
    q.channels.retain(|c| c.prop == Prop::BoneAngle && keep.contains(&c.target));
    let mut tmp = Library::default();
    motionlib::record(&mut tmp, &q, name, from, to, &[])?;
    let mut take = tmp.takes.remove(0);
    take.tracks.retain(|t| t.prop == Prop::BoneAngle);
    for t in &mut take.tracks {
        t.target = by_bone[t.target.as_str()].to_string();
    }
    let tracks = take.tracks.len();
    match lib.takes.iter_mut().find(|t| t.name == name) {
        Some(t) => *t = take,
        None => lib.takes.push(take),
    }
    Ok(PackReport { tracks, skipped })
}

#[derive(Clone, Debug, PartialEq, serde::Serialize)]
pub struct ApplyReport {
    pub played: usize,
    /// Roles in the take that this rig does not have.
    pub missing_roles: Vec<String>,
}

/// Play a take of a pack on a project, through its role map.
pub fn pack_apply(p: &mut Project, roles: &RoleMap, lib: &Library, name: &str, at: f32, speed: f32, blend: f32) -> Result<ApplyReport, String> {
    check_map(p, roles)?;
    let take = lib.find(name).ok_or_else(|| format!("no take '{name}' in the pack"))?;
    if !take.length.is_finite() || take.length < 0.0 || take.length > 1.0e6 {
        return Err(format!("the take '{name}' has a length of {} frames; it must be 0 to 1000000", take.length));
    }
    for t in &take.tracks {
        if t.keys.iter().any(|k| !k.frame.is_finite() || k.frame < 0.0 || k.frame > take.length.max(1.0e6) || !k.value.is_finite() || k.value.abs() > 1.0e4) {
            return Err(format!("the take '{name}' has a key with a frame outside 0..1000000 or a rotation beyond 10000 degrees on '{}'", t.target));
        }
    }
    let mut missing = Vec::new();
    let mut t = take.clone();
    t.tracks.retain(|tr| {
        let ok = roles.contains_key(&tr.target);
        if !ok && !missing.contains(&tr.target) {
            missing.push(tr.target.clone());
        }
        ok
    });
    if t.tracks.is_empty() {
        return Err(format!("this rig has none of the roles of '{name}' (it needs {})", missing.join(", ")));
    }
    let rename: Vec<(String, String)> = roles.iter().map(|(r, b)| (r.clone(), b.clone())).collect();
    let played = motionlib::apply_blended(p, &t, at, &rename, speed, blend)?;
    Ok(ApplyReport { played, missing_roles: missing })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn person() -> Project {
        crate::demo::person()
    }

    #[test]
    fn detects_the_walking_person() {
        let d = detect(&person());
        for r in ["hips", "thigh.far", "thigh.near", "shin.far", "foot.near", "head", "upper_arm.near", "hand.far"] {
            assert!(d.roles.contains_key(r), "missing {r}: {:?}", d.roles);
        }
        assert!(d.roles.values().collect::<std::collections::BTreeSet<_>>().len() == d.roles.len(), "one bone, one role");
    }

    #[test]
    fn a_pack_made_on_one_rig_plays_on_a_renamed_one() {
        let p = person();
        let roles = detect(&p).roles;
        let mut lib = Library::default();
        let r = pack_record(&mut lib, &p, &roles, "walk", 0.0, 24.0).unwrap();
        assert!(r.tracks > 0);
        assert!(lib.takes[0].tracks.iter().all(|t| roles.contains_key(&t.target)), "tracks are keyed by role");
        // rename every bone in a copy and drop its animation
        let mut q = p.clone();
        let mut map = RoleMap::new();
        for (role, bone) in &roles {
            let new = format!("zz_{bone}");
            for b in &mut q.bones {
                if b.parent.as_deref() == Some(bone.as_str()) {
                    b.parent = Some(new.clone());
                }
                if &b.name == bone {
                    b.name = new.clone();
                }
            }
            for c in &mut q.channels {
                if &c.target == bone {
                    c.target = new.clone();
                }
            }
            map.insert(role.clone(), new);
        }
        q.channels.clear();
        let rep = pack_apply(&mut q, &map, &lib, "walk", 0.0, 1.0, 0.0).unwrap();
        assert_eq!(rep.played, r.tracks);
        assert!(q.channels.iter().all(|c| c.target.starts_with("zz_")));
    }

    #[test]
    fn a_hostile_pack_is_refused_before_anything_changes() {
        let mut p = person();
        let roles = detect(&p).roles;
        let mut lib = Library::default();
        pack_record(&mut lib, &p, &roles, "walk", 0.0, 24.0).unwrap();
        let before = p.clone();
        let mut bad = lib.clone();
        bad.takes[0].length = -5.0;
        assert!(pack_apply(&mut p, &roles, &bad, "walk", 0.0, 1.0, 0.0).is_err());
        let mut bad = lib.clone();
        bad.takes[0].tracks[0].keys[0].value = f32::MAX;
        assert!(pack_apply(&mut p, &roles, &bad, "walk", 0.0, 1.0, 0.0).is_err());
        let mut bad = lib.clone();
        bad.takes[0].tracks[0].keys[0].frame = f32::NAN;
        assert!(pack_apply(&mut p, &roles, &bad, "walk", 0.0, 1.0, 0.0).is_err());
        assert_eq!(p, before, "a refused pack leaves the project alone");
    }

    #[test]
    fn a_hand_made_map_is_checked() {
        let p = person();
        let mut m = RoleMap::new();
        m.insert("head".into(), "nope".into());
        assert!(check_map(&p, &m).unwrap_err().contains("nope"));
        let b = p.bones[0].name.clone();
        let mut m = RoleMap::new();
        m.insert("hips".into(), b.clone());
        m.insert("head".into(), b);
        assert!(check_map(&p, &m).unwrap_err().contains("two roles"));
    }

    #[test]
    fn a_rig_without_the_roles_is_refused() {
        let mut p = person();
        let roles = detect(&p).roles;
        let mut lib = Library::default();
        pack_record(&mut lib, &p, &roles, "walk", 0.0, 24.0).unwrap();
        let none = RoleMap::new();
        assert!(pack_apply(&mut p, &none, &lib, "walk", 0.0, 1.0, 0.0).unwrap_err().contains("none of the roles"));
    }
}
