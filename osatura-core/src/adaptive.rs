// SPDX-License-Identifier: MPL-2.0
// Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio)
//! One HTML player that adapts to the person and the device in front of it.
//!
//! Own design, assembled from pieces this crate already has: the reduced-motion twin of [`crate::safety`] and the
//! level-of-detail builder of [`crate::lod`]. The page holds up to three versions of the animation as inline SVG
//! frames, stored once where they are identical:
//!
//! * **full**: the project as authored;
//! * **calm**: the reduced-motion twin (camera moves and layer wobble scaled by `calm_factor`);
//! * **light**: level 1 of the level-of-detail build (simplified outlines and keys within `light_tolerance_px`).
//!
//! In its automatic mode the page picks at run time, using only what the browser tells it (public web platform
//! features, each one feature-detected and optional):
//!
//! * `prefers-reduced-motion: reduce` (CSS Media Queries Level 5) → the calm version, and the animation does not
//!   start by itself: the visitor presses Play;
//! * `navigator.connection.saveData` (Network Information API) → the light version;
//! * the time it actually takes to show frames: when the average over a second of playback is more than one and
//!   a half frame periods, it steps down, first to the light version, then to every second frame;
//! * a battery below 20 % that is not charging (Battery Status API, where it exists) → every second frame.
//!
//! The visitor can override the choice with a labelled menu (Automatic, Full, Calm, Light), and the page says
//! which version is showing in a status line that assistive technology announces.
//!
//! What it is not: it carries no sound (use the plain HTML export for that), it is larger than the plain player
//! (up to three sets of frames), the step-down thresholds are fixed choices that have been exercised in headless
//! Chromium only, and "calm" changes nothing for a project without camera moves or wobble (the page then only
//! holds back autoplay for visitors who asked for reduced motion).

use crate::engine::Engine;
use crate::project::Project;
use crate::svg::{render_frame, RenderOptions};

#[derive(Clone, Debug, PartialEq)]
pub struct AdaptiveOptions {
    /// Scale of camera moves and wobble in the calm version (0 = none, 1 = unchanged).
    pub calm_factor: f32,
    /// Pixel tolerance of the light version at scale 1.
    pub light_tolerance_px: f64,
}

impl Default for AdaptiveOptions {
    fn default() -> Self {
        AdaptiveOptions { calm_factor: 0.25, light_tolerance_px: 1.0 }
    }
}

#[derive(Clone, Debug, PartialEq, serde::Serialize)]
pub struct AdaptiveReport {
    pub frames: u32,
    /// Distinct frame strings stored in the page.
    pub unique_frames: usize,
    /// Whether the calm and light versions differ from the full one in at least one frame.
    pub calm_differs: bool,
    pub light_differs: bool,
    /// Bytes of SVG text per version (before sharing identical frames).
    pub full_bytes: usize,
    pub calm_bytes: usize,
    pub light_bytes: usize,
    pub html_bytes: usize,
    /// Why the light version equals the full one, when the level-of-detail build could not run.
    pub light_note: String,
}

fn frames_of(p: &Project) -> Result<Vec<String>, String> {
    let e = Engine::new(p.clone()).map_err(|e| e.join("; "))?;
    e.check_all_frames_finite()?;
    Ok((0..p.frames).map(|f| render_frame(&e, f as f32, &RenderOptions { show_bones: false })).collect())
}

/// Largest size of one version's frames (the page holds three versions, identical frames stored once).
pub const MAX_VERSION_BYTES: usize = 80 * 1024 * 1024;

pub fn adaptive_player(engine: &Engine, o: &AdaptiveOptions) -> Result<(String, AdaptiveReport), String> {
    let p = &engine.project;
    if !(o.calm_factor.is_finite() && (0.0..=1.0).contains(&o.calm_factor)) {
        return Err(format!("the calm factor must be 0..1, got {}", o.calm_factor));
    }
    if !(o.light_tolerance_px.is_finite() && o.light_tolerance_px > 0.0 && o.light_tolerance_px <= 64.0) {
        return Err(format!("the light tolerance must be over 0 and at most 64 px, got {}", o.light_tolerance_px));
    }
    if p.frames == 0 {
        return Err("the project has no frames".into());
    }
    crate::export::check_budget(p)?;
    let full = frames_of(p)?;
    // three versions are held at once; refuse before the work and memory triple
    let full_bytes: usize = full.iter().map(|f| f.len()).sum();
    if full_bytes > MAX_VERSION_BYTES {
        return Err(format!("one version of the animation is {} MB of vector frames, over the {} MB limit for a page that holds three; shorten it, simplify it or use `export` with a smaller scale", full_bytes / 1_000_000, MAX_VERSION_BYTES / 1_000_000));
    }
    let calm = frames_of(&crate::safety::reduced_motion_twin(p, o.calm_factor))?;
    let (light, light_note) = match crate::lod::build(p, &crate::lod::LodOptions::new(o.light_tolerance_px, 1.0, 2)) {
        Ok(levels) if levels.len() > 1 => match frames_of(&levels[1].project) {
            Ok(f) if f.len() == full.len() => (f, String::new()),
            Ok(_) => (full.clone(), "the level-of-detail build changed the number of frames".to_string()),
            Err(e) => (full.clone(), format!("the simplified project does not render: {e}")),
        },
        Ok(_) => (full.clone(), "the level-of-detail build produced no simpler level".to_string()),
        Err(e) => (full.clone(), format!("the level-of-detail build failed: {e}")),
    };
    // store each distinct frame once
    let mut table: Vec<&str> = Vec::new();
    let mut index: std::collections::HashMap<&str, usize> = std::collections::HashMap::new();
    let mut ids: Vec<Vec<usize>> = Vec::new();
    for set in [&full, &calm, &light] {
        let mut v = Vec::with_capacity(set.len());
        for f in set.iter() {
            let id = *index.entry(f.as_str()).or_insert_with(|| {
                table.push(f.as_str());
                table.len() - 1
            });
            v.push(id);
        }
        ids.push(v);
    }
    // `</` must not appear inside a <script>; JSON escaping of '/' avoids it
    let data = serde_json::to_string(&table).map_err(|e| e.to_string())?.replace("</", "<\\/");
    let idx = |v: &Vec<usize>| serde_json::to_string(v).unwrap_or_else(|_| "[]".into());
    let (ia, ib, ic) = (idx(&ids[0]), idx(&ids[1]), idx(&ids[2]));
    let title = crate::svg::esc(&p.name);
    let html = format!(
        r##"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>{title}</title>
<style>
:root{{color-scheme:light dark}}
body{{margin:0;font:15px/1.4 system-ui,sans-serif;background:#14161c;color:#e8e8ee;display:flex;flex-direction:column;align-items:center;min-height:100vh}}
#stage{{margin:16px;max-width:96vw;background:#fff;line-height:0;box-shadow:0 8px 30px #0008}}
#stage svg{{max-width:96vw;height:auto}}
#bar{{display:flex;flex-wrap:wrap;gap:12px;align-items:center;width:min(96vw,{w}px);margin-bottom:8px}}
button,select{{font:inherit;background:#3a4156;color:#fff;border:1px solid #6b7391;border-radius:6px;padding:6px 14px}}
button:focus-visible,select:focus-visible,input:focus-visible{{outline:3px solid #9cc4ff;outline-offset:2px}}
input[type=range]{{flex:1;min-width:120px}}
#status{{width:min(96vw,{w}px);margin:0 0 20px;color:#b9bdcc;min-height:1.4em}}
</style></head><body>
<div id="stage" role="img" aria-label="{title}, animation"></div>
<div id="bar"><button id="pp">Pause</button><input id="sl" type="range" min="0" max="{max}" value="0" aria-label="Frame"><span id="lab">0</span>
<label for="mode">Motion</label><select id="mode"><option value="auto">Automatic</option><option value="full">Full</option><option value="calm">Calm</option><option value="light">Light</option></select></div>
<p id="status" role="status" aria-live="polite"></p>
<script>
const T={data},V={{full:{ia},calm:{ib},light:{ic}}},FPS={fps},N=V.full.length;
const st=document.getElementById('stage'),sl=document.getElementById('sl'),lab=document.getElementById('lab'),pp=document.getElementById('pp'),mode=document.getElementById('mode'),status=document.getElementById('status');
let i=0,playing=true,last=performance.now(),acc=0,tier='full',step=1,why='',cost=0,shown=0,auto=true;
const rm=window.matchMedia?matchMedia('(prefers-reduced-motion: reduce)'):null;
function say(){{status.textContent='Showing the '+tier+' version'+(step>1?', every second frame':'')+(why?' ('+why+')':'')+'.';}}
function show(n){{const t0=performance.now();i=n;st.innerHTML=T[V[tier][n]];sl.value=n;lab.textContent=n+' / '+(N-1);cost+=performance.now()-t0;shown++;}}
function setPlaying(b){{playing=b;pp.textContent=b?'Pause':'Play';}}
function choose(){{
  step=1;why='';
  if(!auto){{tier=mode.value;why='chosen by you';}}
  else if(rm&&rm.matches){{tier='calm';why='your device asks for reduced motion';}}
  else if(navigator.connection&&navigator.connection.saveData){{tier='light';why='data saver is on';}}
  else{{tier='full';}}
  cost=0;shown=0;show(i);say();
}}
function measure(){{
  if(!auto||!playing||shown<Math.max(8,Math.round(FPS)))return;
  const avg=cost/shown;cost=0;shown=0;
  if(avg>1500/FPS){{
    if(tier==='full'){{tier='light';why='this device was slow to draw';}}
    else if(step===1){{step=2;why='this device was slow to draw';}}
    say();
  }}
}}
function tick(t){{if(playing){{acc+=(t-last)/1000*FPS;if(acc>=step){{const s=Math.floor(acc/step)*step;acc-=s;show((i+s)%N);measure();}}}}last=t;requestAnimationFrame(tick);}}
pp.onclick=()=>setPlaying(!playing);
sl.oninput=()=>{{setPlaying(false);show(+sl.value);}};
mode.onchange=()=>{{auto=mode.value==='auto';choose();}};
if(rm){{const f=()=>{{if(auto)choose();}};if(rm.addEventListener)rm.addEventListener('change',f);else if(rm.addListener)rm.addListener(f);}}
if(navigator.getBattery)navigator.getBattery().then(b=>{{const f=()=>{{if(auto&&!b.charging&&b.level<0.2&&step===1){{step=2;why='the battery is low';say();}}}};f();b.addEventListener('levelchange',f);b.addEventListener('chargingchange',f);}}).catch(()=>{{}});
choose();
if(rm&&rm.matches)setPlaying(false);
window.__osa={{state:()=>({{tier,step,playing,auto,why,frame:i}}),slow:()=>{{cost=1e6;shown=1e3;measure();}}}};
requestAnimationFrame(tick);
</script>
<noscript><p>This animation needs JavaScript to play.</p></noscript>
</body></html>
"##,
        title = title,
        w = p.width,
        max = p.frames.saturating_sub(1),
        data = data,
        ia = ia,
        ib = ib,
        ic = ic,
        fps = p.fps
    );
    let bytes = |v: &[String]| v.iter().map(String::len).sum();
    let report = AdaptiveReport {
        frames: p.frames,
        unique_frames: table.len(),
        calm_differs: calm != full,
        light_differs: light != full,
        full_bytes: bytes(&full),
        calm_bytes: bytes(&calm),
        light_bytes: bytes(&light),
        html_bytes: html.len(),
        light_note,
    };
    Ok((html, report))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::demo;

    fn small(p: Project) -> Engine {
        let mut p = p;
        p.frames = p.frames.min(6);
        Engine::new(p).unwrap()
    }

    #[test]
    fn the_page_holds_the_versions_and_shares_identical_frames() {
        let e = small(demo::project());
        let (html, r) = adaptive_player(&e, &AdaptiveOptions::default()).unwrap();
        assert!(html.starts_with("<!doctype html>") && html.contains("prefers-reduced-motion: reduce"));
        assert!(html.contains("<label for=\"mode\">Motion</label>") && html.contains("role=\"status\""));
        assert!(!html.contains("http://") || html.contains("http://www.w3.org/"), "no network resources (the SVG namespace is a name, not a request)");
        assert!(!html.contains("src=\"http") && !html.contains("href=\"http"));
        assert_eq!(r.frames, 6);
        assert!(r.unique_frames >= 6 && r.unique_frames <= 18);
        assert_eq!(r.html_bytes, html.len());
        // sharing: the page is smaller than three full copies whenever some version repeats frames of another
        if !r.calm_differs {
            assert!(r.unique_frames <= 12);
        }
        assert_eq!(adaptive_player(&e, &AdaptiveOptions::default()).unwrap().0, html, "deterministic");
    }

    #[test]
    fn calm_differs_when_the_camera_moves_and_light_is_not_larger() {
        use crate::anim::{Ease, Track};
        use crate::project::{Channel, Prop};
        let mut p = demo::project();
        p.frames = 6;
        p.channels.push(Channel::keys("", Prop::CameraX, Track::with_keys(&[(0.0, 0.0, Ease::Linear), (5.0, 120.0, Ease::Linear)])));
        let e = Engine::new(p).unwrap();
        let (_, r) = adaptive_player(&e, &AdaptiveOptions::default()).unwrap();
        assert!(r.calm_differs, "a camera pan is calmed");
        assert!(r.light_bytes <= r.full_bytes, "the light version is not larger: {} vs {}", r.light_bytes, r.full_bytes);
        // factor 1 leaves the camera alone
        let (_, same) = adaptive_player(&e, &AdaptiveOptions { calm_factor: 1.0, ..Default::default() }).unwrap();
        assert!(!same.calm_differs);
    }

    #[test]
    fn options_are_checked() {
        let e = small(demo::project());
        assert!(adaptive_player(&e, &AdaptiveOptions { calm_factor: 1.5, ..Default::default() }).is_err());
        assert!(adaptive_player(&e, &AdaptiveOptions { light_tolerance_px: 0.0, ..Default::default() }).is_err());
        assert!(adaptive_player(&e, &AdaptiveOptions { light_tolerance_px: f64::NAN, ..Default::default() }).is_err());
    }
}
