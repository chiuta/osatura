// SPDX-License-Identifier: MPL-2.0
// Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio)
//! A project that teaches itself: its own history as a step-by-step lesson.
//!
//! Own design on top of this module's history. Every commit on the first-parent line, oldest first, becomes one
//! step: the commit message is the instruction, the semantic changes are the answer, and a rendered frame shows
//! what the project looks like after the step. The lesson is written as one self-contained HTML page with no
//! script from the network: the reader sees the goal picture and the instruction, tries the step in their own
//! copy, then reveals the answer. When the embedded projects stay under [`MAX_EMBED_BYTES`] in total, each step
//! also offers its project file as a download, so a reader can start from any step.
//!
//! What it is not: the page does not check the reader's attempt (it cannot run the engine), the quality of the
//! lesson is the quality of the commit messages, and merges are followed through their first parent only. The
//! page text is English.

use super::*;
use crate::percep::Img;
use crate::raster::{render_rgba, RasterOptions};

/// Total size of project files a lesson may embed; above it the per-step downloads are left out.
pub const MAX_EMBED_BYTES: usize = 2 * 1024 * 1024;
pub const MAX_STEPS: usize = 200;

#[derive(Clone, Debug, PartialEq)]
pub struct LessonOptions {
    /// The frame pictured after each step.
    pub frame: f32,
    pub scale: f32,
}

impl Default for LessonOptions {
    fn default() -> Self {
        LessonOptions { frame: 0.0, scale: 0.5 }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct LessonStep {
    pub hash: String,
    pub message: String,
    pub author: String,
    /// What the commit changed, in words (everything, for the first step).
    pub changes: Vec<String>,
    /// The pictured frame as PNG; `None` when the step's project does not render (see `note`).
    pub png: Option<Vec<u8>>,
    pub size: (u32, u32),
    pub note: String,
    /// The project file after the step.
    pub project: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Lesson {
    pub title: String,
    pub frame: f32,
    pub steps: Vec<LessonStep>,
    /// Whether the page offers each step's project as a download.
    pub embeds_projects: bool,
}

impl Repo {
    /// The lesson for the history that ends at `rev`.
    pub fn lesson(&self, rev: &str, o: &LessonOptions) -> Result<Lesson, String> {
        if !(o.scale.is_finite() && o.scale > 0.0 && o.scale <= 4.0 && o.frame.is_finite() && o.frame >= 0.0) {
            return Err("a lesson needs a scale in 0..4 and a frame that is not negative".into());
        }
        let mut chain = vec![self.resolve_rev(rev)?];
        while let Some(p) = self.read_commit(chain.last().ok_or("empty history")?)?.parents.first() {
            chain.push(p.clone());
        }
        chain.reverse();
        if chain.len() > MAX_STEPS {
            return Err(format!("the history has {} commits on its main line; a lesson holds at most {MAX_STEPS} (pick an earlier revision)", chain.len()));
        }
        let mut steps = Vec::new();
        let mut title = String::new();
        let mut prev: Option<Value> = None;
        for h in &chain {
            let c = self.read_commit(h)?;
            let doc = self.read_tree(&c.tree)?;
            let changes: Vec<String> = match &prev {
                Some(p) => semdiff::diff_docs(p, &doc).into_iter().map(|x| x.description).collect(),
                None => vec![],
            };
            let text = serde_json::to_string_pretty(&doc).map_err(|e| e.to_string())?;
            let rendered = crate::Project::from_json(&text).map_err(|e| format!("not a valid project: {e}")).and_then(|p| {
                title = p.name.clone();
                let e = crate::Engine::new(p).map_err(|e| format!("does not validate: {}", e.join("; ")))?;
                let f = o.frame.min(e.project.frames as f32);
                e.evaluate_checked(f)?;
                let (w, hh, rgba) = render_rgba(&e, f, &RasterOptions { scale: o.scale, ..Default::default() });
                Ok(((w, hh), Img::new(w as usize, hh as usize, rgba)?.to_png()?))
            });
            let (png, size, note) = match rendered {
                Ok((s, b)) => (Some(b), s, String::new()),
                Err(e) => (None, (0, 0), e),
            };
            steps.push(LessonStep { hash: h.clone(), message: c.message.clone(), author: c.author.clone(), changes, png, size, note, project: text });
            prev = Some(doc);
        }
        let embeds_projects = steps.iter().map(|s| s.project.len()).sum::<usize>() <= MAX_EMBED_BYTES;
        Ok(Lesson { title, frame: o.frame, steps, embeds_projects })
    }
}

fn esc(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => o.push_str("&amp;"),
            '<' => o.push_str("&lt;"),
            '>' => o.push_str("&gt;"),
            '"' => o.push_str("&quot;"),
            '\'' => o.push_str("&#39;"),
            _ => o.push(c),
        }
    }
    o
}

const STYLE: &str = "
:root{color-scheme:light dark;--bg:#fbfaf7;--fg:#1c1b19;--mut:#5f5b53;--line:#d9d5cc;--acc:#0b5cad;--card:#fff}
@media(prefers-color-scheme:dark){:root{--bg:#161514;--fg:#ece9e2;--mut:#a8a399;--line:#3a3833;--acc:#7db8f0;--card:#1f1e1c}}
*{box-sizing:border-box}body{margin:0;background:var(--bg);color:var(--fg);font:16px/1.55 system-ui,sans-serif}
main{max-width:860px;margin:0 auto;padding:24px 16px 64px}h1{font-size:1.6rem;margin:.2em 0}h2{font-size:1.2rem;margin:0 0 .4em}
.lead{color:var(--mut)}section{background:var(--card);border:1px solid var(--line);border-radius:10px;padding:16px;margin:18px 0}
img{max-width:100%;height:auto;border:1px solid var(--line);border-radius:6px;background:repeating-conic-gradient(#8882 0 25%,#0000 0 50%) 0/16px 16px}
.pair{display:grid;grid-template-columns:repeat(auto-fit,minmax(240px,1fr));gap:12px}figure{margin:0}figcaption{color:var(--mut);font-size:.9rem}
button,a.dl{font:inherit;padding:.45em .9em;border-radius:8px;border:1px solid var(--acc);background:none;color:var(--acc);cursor:pointer;text-decoration:none;display:inline-block;margin:.5em .5em 0 0}
button:focus-visible,a:focus-visible{outline:3px solid var(--acc);outline-offset:2px}.who{color:var(--mut);font-size:.9rem}
.note{color:#b3261e}nav{position:sticky;top:0;background:var(--bg);padding:8px 0;border-bottom:1px solid var(--line)}
";

/// The lesson as one self-contained HTML page.
pub fn lesson_html(l: &Lesson) -> String {
    let n = l.steps.len();
    let mut h = String::new();
    h.push_str("<!doctype html>\n<html lang=\"en\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width,initial-scale=1\">\n");
    h.push_str(&format!("<title>{} — lesson in {n} steps</title><style>{STYLE}</style></head><body><main>\n", esc(&l.title)));
    h.push_str(&format!("<h1>{}: how it was built</h1>\n<p class=\"lead\">{n} step(s), taken from the project's own history. Each step shows the goal first. Try it in your own copy, then reveal what was changed. Pictures show frame {}.</p>\n", esc(&l.title), l.frame));
    h.push_str("<nav><button id=\"prev\">Previous step</button><button id=\"next\">Next step</button> <span id=\"where\" aria-live=\"polite\"></span></nav>\n");
    let pic = |s: &LessonStep, k: usize, what: &str| -> String {
        match &s.png {
            Some(b) => format!(
                "<figure><img width=\"{}\" height=\"{}\" alt=\"Frame {} of the project {what} step {k}\" src=\"data:image/png;base64,{}\"><figcaption>{what} step {k}</figcaption></figure>",
                s.size.0, s.size.1, l.frame, crate::base64::encode(b)
            ),
            None => format!("<p class=\"note\">No picture {what} step {k}: {}</p>", esc(&s.note)),
        }
    };
    for (i, s) in l.steps.iter().enumerate() {
        let k = i + 1;
        let first_line = s.message.lines().next().unwrap_or("(no message)");
        let rest: Vec<&str> = s.message.lines().skip(1).filter(|x| !x.trim().is_empty()).collect();
        h.push_str(&format!("<section id=\"step{k}\" class=\"step\" aria-labelledby=\"h{k}\"{}>\n<h2 id=\"h{k}\">Step {k} of {n}: {}</h2>\n", if i == 0 { "" } else { " hidden" }, esc(first_line)));
        for line in rest {
            h.push_str(&format!("<p>{}</p>\n", esc(line)));
        }
        h.push_str(&format!("<p class=\"who\">by {} · commit {}</p>\n<div class=\"pair\">", esc(&s.author), esc(&s.hash[..s.hash.len().min(10)])));
        if i > 0 {
            h.push_str(&pic(&l.steps[i - 1], k, "before"));
        }
        h.push_str(&pic(s, k, "after"));
        h.push_str("</div>\n");
        if i == 0 {
            h.push_str("<p>This is the starting point of the lesson.</p>\n");
        } else {
            h.push_str(&format!("<button class=\"reveal\" aria-expanded=\"false\" aria-controls=\"ans{k}\">Show what was changed</button>\n<div id=\"ans{k}\" hidden>"));
            if s.changes.is_empty() {
                h.push_str("<p>Nothing in the project changed in this step.</p>");
            } else {
                h.push_str("<ul>");
                for c in &s.changes {
                    h.push_str(&format!("<li>{}</li>", esc(c)));
                }
                h.push_str("</ul>");
            }
            h.push_str("</div>\n");
        }
        if l.embeds_projects {
            h.push_str(&format!(
                "<a class=\"dl\" download=\"step-{k}.json\" href=\"data:application/json;base64,{}\">Download the project after step {k}</a>\n",
                crate::base64::encode(s.project.as_bytes())
            ));
        }
        h.push_str("</section>\n");
    }
    h.push_str(
        "<script>
(function(){var s=[].slice.call(document.querySelectorAll('.step')),i=0,w=document.getElementById('where'),p=document.getElementById('prev'),n=document.getElementById('next');
function show(k,focus){i=Math.max(0,Math.min(s.length-1,k));s.forEach(function(e,j){e.hidden=j!==i});p.disabled=i===0;n.disabled=i===s.length-1;w.textContent='Step '+(i+1)+' of '+s.length;if(focus){var h=s[i].querySelector('h2');h.tabIndex=-1;h.focus()}}
p.onclick=function(){show(i-1,true)};n.onclick=function(){show(i+1,true)};
[].forEach.call(document.querySelectorAll('.reveal'),function(b){b.onclick=function(){var a=document.getElementById(b.getAttribute('aria-controls'));a.hidden=!a.hidden;b.setAttribute('aria-expanded',String(!a.hidden));b.textContent=a.hidden?'Show what was changed':'Hide what was changed'}});
show(0,false)})();
</script>
<noscript><style>.step[hidden],div[hidden]{display:block!important}nav{display:none}</style></noscript>
</main></body></html>\n",
    );
    h
}

#[cfg(test)]
mod tests {
    use super::*;

    fn repo(tag: &str) -> (Repo, crate::fsutil::ScratchDir) {
        let d = crate::fsutil::ScratchDir::new(&format!("osalesson_{tag}"));
        let f = d.join("p.json");
        let mut p = crate::demo::project();
        p.frames = 4;
        p.name = "Wave <demo>".into();
        fs::write(&f, p.to_json_pretty()).unwrap();
        let mut r = Repo::init(&f, Some("ana & co")).unwrap();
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
    fn history_becomes_steps_and_a_page() {
        let (mut r, _d) = repo("steps");
        r.commit(Some("Start: the drawing"), None).unwrap();
        commit(&mut r, "Fade the arm\n\nSet its opacity to a quarter.", |d| d["layers"][5]["opacity"] = json!(0.25));
        commit(&mut r, "Break it <script>alert(1)</script>", |d| d["bones"][1]["parent"] = json!("nope"));
        let l = r.lesson("HEAD", &LessonOptions::default()).unwrap();
        assert_eq!(l.steps.len(), 3);
        assert!(l.steps[0].changes.is_empty() && l.steps[0].png.is_some());
        assert!(l.steps[1].changes.iter().any(|c| c.contains("opacity")));
        assert_ne!(l.steps[0].png, l.steps[1].png, "the picture changed with the step");
        assert!(l.steps[2].png.is_none() && !l.steps[2].note.is_empty(), "a step that does not validate has a note, not a picture");
        assert!(l.embeds_projects);
        let html = lesson_html(&l);
        assert!(html.starts_with("<!doctype html>") && html.contains("<html lang=\"en\">"));
        assert!(html.contains("Step 2 of 3: Fade the arm") && html.contains("Set its opacity to a quarter."));
        assert!(html.contains("Wave &lt;demo&gt;") && !html.contains("Wave <demo>"));
        assert!(html.contains("&lt;script&gt;alert(1)&lt;/script&gt;") && !html.contains("<script>alert(1)"), "commit text is escaped");
        assert!(html.contains("ana &amp; co"));
        assert_eq!(html.matches("data:image/png;base64,").count(), 4, "after 1; before + after 2; before 3 (its own picture is missing)");
        assert_eq!(html.matches("download=\"step-").count(), 3);
        assert!(!html.contains("http://") && !html.contains("https://"), "nothing is loaded from the network");
        assert_eq!(html.matches("alt=\"Frame 0 of the project").count(), 4);
        // the embedded project of step 2 is the real file after that step
        let p2 = crate::Project::from_json(&l.steps[1].project).unwrap();
        assert!((p2.layers[5].opacity - 0.25).abs() < 1e-6);
        assert_eq!(lesson_html(&l), html, "deterministic");
    }

    #[test]
    fn refusals_and_the_embed_limit() {
        let (r, _d) = repo("lim");
        assert!(r.lesson("HEAD", &Default::default()).is_err(), "no commits yet");
        r.commit(Some("start"), None).unwrap();
        assert!(r.lesson("HEAD", &LessonOptions { scale: 0.0, ..Default::default() }).is_err());
        assert!(r.lesson("HEAD", &LessonOptions { frame: -1.0, ..Default::default() }).is_err());
        // a frame past the end pictures the last frame instead of failing
        assert!(r.lesson("HEAD", &LessonOptions { frame: 999.0, ..Default::default() }).unwrap().steps[0].png.is_some());
        let mut l = r.lesson("HEAD", &Default::default()).unwrap();
        l.embeds_projects = false;
        assert!(!lesson_html(&l).contains("download="));
    }
}
