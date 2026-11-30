// SPDX-License-Identifier: MPL-2.0
// Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio)
//! Every downloadable project in `docs/examples/*.json` must load, validate and render a frame
//! through the public facade, so an example cannot rot while the format moves on.
use osatura_core::prelude::{Animation, RenderSettings};
use std::path::Path;

#[test]
fn every_example_project_loads_and_renders() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../docs/examples");
    let mut seen = 0;
    for entry in std::fs::read_dir(&dir).expect("docs/examples exists") {
        let path = entry.unwrap().path();
        if path.extension().and_then(|e| e.to_str()) != Some("json") {
            continue;
        }
        let text = std::fs::read_to_string(&path).unwrap();
        Animation::validate_json(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        let a = Animation::from_json(&text).unwrap();
        let img = a.render_rgba(0.0, &RenderSettings::new(1.0)).unwrap();
        assert!(img.width > 0 && img.height > 0, "{}", path.display());
        seen += 1;
    }
    assert!(seen >= 1, "no example project found in docs/examples");
}
