// SPDX-License-Identifier: MPL-2.0
// Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio)
//! Motion bisect: find the commit after which a rendered frame stopped looking like it did at a known-good commit.
//!
//! Own design on top of this module's history and [`crate::percep`]; the search is the textbook binary search over
//! an ordered list. It walks the first-parent chain from the bad commit back to the good one, renders the chosen
//! frame at each tested commit and calls a commit "changed" when at least `min_pixels` pixels of the (optionally
//! cropped) image differ from the good commit's image by more than `pixel_de` (CIEDE2000).
//!
//! Limits, stated plainly: the answer is the first commit *on the first-parent chain* whose picture differs from
//! the good picture, which is the cause only if the picture did not change and change back in between (the report
//! says whether the commit just before the answer was itself tested and looked unchanged, which a binary search
//! always guarantees, but commits further back are not all tested). A commit whose project does not validate or
//! render cannot be judged; when one is met the search falls back to testing every commit in order. Merges are
//! followed through their first parent only.

use super::*;
use crate::percep::{self, CompareOptions, Img};
use crate::raster::{render_rgba, RasterOptions};

#[derive(Clone, Debug, PartialEq)]
pub struct BisectOptions {
    pub frame: f32,
    pub scale: f32,
    /// `[x, y, w, h]` in pixels of the rendered image; `None` = the whole frame.
    pub region: Option<[usize; 4]>,
    /// A pixel differs when its CIEDE2000 distance exceeds this.
    pub pixel_de: f64,
    /// A commit counts as changed when at least this many pixels differ.
    pub min_pixels: usize,
}

impl Default for BisectOptions {
    fn default() -> Self {
        BisectOptions { frame: 0.0, scale: 1.0, region: None, pixel_de: 2.0, min_pixels: 1 }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct BisectStep {
    pub hash: String,
    /// `None` = the commit could not be rendered (see `note`).
    pub changed: Option<bool>,
    pub diff_pixels: usize,
    pub max_de: f64,
    pub note: String,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct BisectReport {
    pub good: String,
    pub bad: String,
    /// Number of commits after `good` up to and including `bad` on the first-parent chain.
    pub commits_between: usize,
    /// The first commit whose picture differs from the good one; `None` when the bad commit looks like the good one.
    pub first_changed: Option<String>,
    /// The commit just before it on the chain (its picture was tested and matched the good one).
    pub last_unchanged: Option<String>,
    /// Semantic changes that commit made relative to the commit before it.
    pub changes: Vec<String>,
    /// Every commit tested, in the order tested.
    pub steps: Vec<BisectStep>,
    /// The search tested every commit in order because some commit could not be rendered.
    pub linear: bool,
}

fn picture(repo: &Repo, hash: &str, o: &BisectOptions) -> Result<Img, String> {
    let doc = repo.read_tree(&repo.read_commit(hash)?.tree)?;
    let project = crate::Project::from_json(&doc.to_string()).map_err(|e| format!("not a valid project: {e}"))?;
    let engine = crate::Engine::new(project).map_err(|e| format!("does not validate: {}", e.join("; ")))?;
    if o.frame < 0.0 || o.frame > engine.project.frames as f32 {
        return Err(format!("frame {} is outside 0..{}", o.frame, engine.project.frames));
    }
    let (w, h, rgba) = render_rgba(&engine, o.frame, &RasterOptions { scale: o.scale, ..Default::default() });
    let img = Img::new(w as usize, h as usize, rgba)?;
    match o.region {
        None => Ok(img),
        Some(r) if r[2] > 0 && r[3] > 0 && r[0].saturating_add(r[2]) <= img.w && r[1].saturating_add(r[3]) <= img.h => img.crop(r).ok_or_else(|| "empty region".to_string()),
        Some(r) => Err(format!("region {r:?} is not inside the {w}x{h} frame")),
    }
}

impl Repo {
    /// See the module text. `good` must be an ancestor of `bad` through first parents.
    pub fn motion_bisect(&self, good: &str, bad: &str, o: &BisectOptions) -> Result<BisectReport, String> {
        if !(o.scale.is_finite() && o.scale > 0.0 && o.frame.is_finite() && o.pixel_de.is_finite() && o.pixel_de >= 0.0) {
            return Err("bisect needs a positive scale, a finite frame and a non-negative threshold".into());
        }
        let good_h = self.resolve_rev(good)?;
        let bad_h = self.resolve_rev(bad)?;
        // chain[0] = good ... chain[n] = bad
        let mut chain = vec![bad_h.clone()];
        while chain.last() != Some(&good_h) {
            match self.read_commit(chain.last().ok_or("empty history")?)?.parents.first() {
                Some(p) => chain.push(p.clone()),
                None => {
                    return Err(if self.is_ancestor(&good_h, &bad_h)? {
                        format!("{good} is an ancestor of {bad} only through a merged branch; bisect follows first parents (pick a good commit on the main line)")
                    } else {
                        format!("{good} is not an ancestor of {bad}")
                    })
                }
            }
        }
        chain.reverse();
        let n = chain.len() - 1;
        let reference = picture(self, &good_h, o).map_err(|e| format!("the good commit cannot be rendered: {e}"))?;
        let copts = CompareOptions { pixel_de: o.pixel_de, aa_isolated: 0, aa_edge_de: 0.0, ..Default::default() };
        let mut steps: Vec<BisectStep> = Vec::new();
        let test = |i: usize, steps: &mut Vec<BisectStep>| -> Option<bool> {
            let hash = chain[i].clone();
            let step = match picture(self, &hash, o) {
                Err(e) => BisectStep { hash, changed: None, diff_pixels: 0, max_de: 0.0, note: e },
                Ok(img) if (img.w, img.h) != (reference.w, reference.h) => {
                    BisectStep { hash, changed: Some(true), diff_pixels: img.w * img.h, max_de: 0.0, note: format!("frame size changed to {}x{}", img.w, img.h) }
                }
                Ok(img) => match percep::compare(&reference, &img, &copts) {
                    Ok(d) => BisectStep { hash, changed: Some(d.diff_pixels >= o.min_pixels.max(1)), diff_pixels: d.diff_pixels, max_de: d.max_de_raw, note: String::new() },
                    Err(e) => BisectStep { hash, changed: None, diff_pixels: 0, max_de: 0.0, note: e },
                },
            };
            let r = step.changed;
            steps.push(step);
            r
        };
        let mut report = BisectReport { good: good_h.clone(), bad: bad_h.clone(), commits_between: n, first_changed: None, last_unchanged: None, changes: vec![], steps: vec![], linear: false };
        if n == 0 {
            return Ok(report);
        }
        let mut found: Option<usize> = None;
        let mut need_linear = false;
        match test(n, &mut steps) {
            Some(false) => {}
            None => need_linear = true,
            Some(true) => {
                let (mut lo, mut hi) = (0usize, n);
                while hi - lo > 1 {
                    let mid = lo + (hi - lo) / 2;
                    match test(mid, &mut steps) {
                        Some(true) => hi = mid,
                        Some(false) => lo = mid,
                        None => {
                            need_linear = true;
                            break;
                        }
                    }
                }
                if !need_linear {
                    found = Some(hi);
                }
            }
        }
        if need_linear {
            report.linear = true;
            for (i, hash) in chain.iter().enumerate().take(n + 1).skip(1) {
                let known = steps.iter().find(|s| &s.hash == hash).map(|s| s.changed);
                let r = match known {
                    Some(r) => r,
                    None => test(i, &mut steps),
                };
                if r == Some(true) {
                    found = Some(i);
                    break;
                }
            }
        }
        if let Some(i) = found {
            report.first_changed = Some(chain[i].clone());
            // the commit before it counts as "unchanged" only if it was tested and matched (or is the good commit)
            let before = &chain[i - 1];
            if i == 1 || steps.iter().any(|s| &s.hash == before && s.changed == Some(false)) {
                report.last_unchanged = Some(before.clone());
            }
            report.changes = self.diff(Some(before), Some(&chain[i]))?.into_iter().map(|c| c.description).collect();
        }
        report.steps = steps;
        Ok(report)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn repo(tag: &str) -> (Repo, crate::fsutil::ScratchDir) {
        let d = crate::fsutil::ScratchDir::new(&format!("osabisect_{tag}"));
        let f = d.join("p.json");
        let mut p = crate::demo::project();
        p.frames = 4;
        fs::write(&f, p.to_json_pretty()).unwrap();
        let mut r = Repo::init(&f, Some("ana")).unwrap();
        r.fixed_time = Some(1_000);
        (r, d)
    }

    fn commit(r: &mut Repo, msg: &str, f: impl FnOnce(&mut Value)) -> String {
        let mut d = r.read_working().unwrap();
        f(&mut d);
        r.write_working(&d).unwrap();
        r.fixed_time = Some(r.fixed_time.unwrap() + 10);
        r.commit(Some(msg), None).unwrap()
    }

    #[test]
    fn finds_the_commit_that_changed_the_picture_among_invisible_ones() {
        let (mut r, _d) = repo("find");
        let c0 = r.commit(Some("start"), None).unwrap();
        let mut hashes = vec![c0.clone()];
        // seven commits; only the fifth changes what frame 0 looks like (the arm layer turns mostly transparent)
        for i in 1..=7 {
            hashes.push(commit(&mut r, &format!("c{i}"), |d| {
                if i == 5 {
                    d["layers"][5]["opacity"] = json!(0.25);
                } else {
                    d["name"] = json!(format!("rename {i}"));
                }
            }));
        }
        let o = BisectOptions { scale: 0.5, ..Default::default() };
        let rep = r.motion_bisect(&c0, "HEAD", &o).unwrap();
        assert_eq!(rep.first_changed.as_deref(), Some(hashes[5].as_str()), "{rep:?}");
        assert_eq!(rep.last_unchanged.as_deref(), Some(hashes[4].as_str()));
        assert!(!rep.linear && rep.commits_between == 7);
        assert!(rep.steps.len() <= 4, "binary search tests at most 1 + log2(7) commits, tested {}", rep.steps.len());
        assert!(rep.changes.iter().any(|c| c.contains("opacity")), "{:?}", rep.changes);
        // between two commits that look the same there is nothing to find
        let none = r.motion_bisect(&c0, &hashes[4], &o).unwrap();
        assert!(none.first_changed.is_none() && none.steps.len() == 1);
        // a region away from the change sees nothing; a huge pixel requirement sees nothing either
        let far = r.motion_bisect(&c0, "HEAD", &BisectOptions { region: Some([0, 0, 4, 4]), ..o.clone() }).unwrap();
        assert!(far.first_changed.is_none());
        let strict = r.motion_bisect(&c0, "HEAD", &BisectOptions { min_pixels: usize::MAX, ..o.clone() }).unwrap();
        assert!(strict.first_changed.is_none());
    }

    #[test]
    fn refuses_bad_input_and_survives_an_unrenderable_commit() {
        let (mut r, _d) = repo("bad");
        let c0 = r.commit(Some("start"), None).unwrap();
        let c1 = commit(&mut r, "break", |d| d["bones"][1]["parent"] = json!("no-such-bone"));
        let c2 = commit(&mut r, "fix and change", |d| {
            d["bones"][1]["parent"] = d["bones"][0]["name"].clone();
            d["width"] = json!(d["width"].as_f64().unwrap() + 20.0);
        });
        let o = BisectOptions { scale: 0.5, ..Default::default() };
        assert!(r.motion_bisect(&c2, &c0, &o).unwrap_err().contains("not an ancestor"));
        assert!(r.motion_bisect(&c0, &c2, &BisectOptions { frame: 99.0, ..o.clone() }).unwrap_err().contains("good commit"));
        assert!(r.motion_bisect(&c0, &c2, &BisectOptions { region: Some([0, 0, 9999, 9999]), ..o.clone() }).is_err());
        assert!(r.motion_bisect(&c0, &c2, &BisectOptions { scale: 0.0, ..o.clone() }).is_err());
        let rep = r.motion_bisect(&c0, &c2, &o).unwrap();
        assert_eq!(rep.first_changed.as_deref(), Some(c2.as_str()));
        assert!(rep.linear, "an unrenderable commit forces the in-order search");
        assert!(rep.last_unchanged.is_none(), "the commit before the answer could not be judged");
        assert!(rep.steps.iter().any(|s| s.hash == c1 && s.changed.is_none() && !s.note.is_empty()));
    }
}
