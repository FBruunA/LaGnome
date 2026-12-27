use lagnome::{
    bridge,
    document::{Document, save},
    model::{Hoop, Settings},
    studio,
};
use std::fs;

#[test]
fn project_identity_follows_save_as_and_external_renames() {
    let dir = tempfile::tempdir().unwrap();
    let mut doc = Document::sampler().unwrap();
    let before: serde_json::Value = serde_json::from_str(&bridge::image(&doc).unwrap()).unwrap();
    assert!(before["project"].is_null());
    assert_eq!(doc.save_name(), "Pattern sampler.loom");

    let first = dir.path().join("Revision A.loom");
    let req = bridge::Request::Save {
        settings: doc.settings.clone(),
    };
    let reply: serde_json::Value =
        serde_json::from_str(&bridge::write(&doc, &req, &first).unwrap()).unwrap();
    assert_eq!(reply["saved"], true);
    assert_eq!(reply["project"], "Revision A.loom");
    doc.saved_as(&first);
    assert_eq!(doc.display_name(), "Revision A.loom");
    assert_eq!(doc.save_name(), "Revision A.loom");
    assert!(!doc.demo);

    let second = dir.path().join("My revision B.2 (møth).LOOM");
    fs::rename(&first, &second).unwrap();
    let reopened = Document::open(&second).unwrap();
    assert_eq!(reopened.name, "Pattern sampler.svg");
    assert_eq!(reopened.display_name(), "My revision B.2 (møth).LOOM");
    assert_eq!(reopened.save_name(), reopened.display_name());
    assert_eq!(reopened.stem(), "My revision B.2 (møth)");
    let image: serde_json::Value =
        serde_json::from_str(&bridge::image(&reopened).unwrap()).unwrap();
    assert_eq!(image["name"], "Pattern sampler.svg");
    assert_eq!(image["project"], reopened.display_name());

    let third = dir.path().join("Final.loom");
    bridge::write(&reopened, &req, &third).unwrap();
    assert_eq!(Document::open(&third).unwrap().name, "Pattern sampler.svg");
    assert!(bridge::write(&reopened, &req, dir.path()).is_err());
    assert_eq!(reopened.save_name(), "My revision B.2 (møth).LOOM");
}

#[test]
fn startup_error_identifies_the_file_and_exposes_a_path_free_retry() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("Lost project.loom");
    for malformed in [false, true] {
        if malformed {
            fs::write(&path, b"broken project").unwrap();
        }
        let Err(reason) = Document::open(&path) else {
            panic!("unexpectedly opened a missing or malformed file");
        };
        let message = bridge::startup_error(&path, &reason);
        let error: serde_json::Value = serde_json::from_str(&message).unwrap();
        assert_eq!(error["type"], "error");
        assert_eq!(error["fallback"], true);
        assert_eq!(error["filename"], "Lost project.loom");
        let text = error["message"].as_str().unwrap();
        assert!(!text.contains(dir.path().to_string_lossy().as_ref()));
        assert!(text.contains("Lost project.loom"));
        assert!(text.contains(&reason));
    }
    assert!(matches!(
        serde_json::from_str::<bridge::Request>(r#"{"type":"retry"}"#).unwrap(),
        bridge::Request::Retry
    ));
}

#[test]
fn patterns_persist_without_extra_stops() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("Zones.loom");
    let sampler = Document::sampler().unwrap();
    let (a, ids, shapes) = studio::preview(&sampler.image, &sampler.settings).unwrap();
    assert_eq!(a.blocks.len(), 1);
    assert_eq!(ids.len(), 1);
    assert_eq!(shapes.len(), 12);
    assert_eq!(sampler.settings.zones.len(), shapes.len());
    let mut settings = sampler.settings.clone();
    settings.marks = vec![200];
    settings.exclude = vec![[0, 2]];
    sampler.save_project(&settings, &path).unwrap();
    let stored = Document::open(&path).unwrap();
    assert_eq!(stored.settings.zones, sampler.settings.zones);
    let (b, _, regions) = studio::preview(&stored.image, &stored.settings).unwrap();
    assert_eq!(b.blocks.len(), 2);
    assert_eq!(regions.iter().filter(|s| s.excluded).count(), 1);
    let svg = bridge::svg(&regions).unwrap();
    assert_eq!(svg.matches("<path ").count(), 11);
    assert!(!svg.contains("region-3\""));
    let (independent, _) = studio::slice(&stored.image, &stored.settings).unwrap();
    assert_eq!(
        serde_json::to_value(&b).unwrap(),
        serde_json::to_value(independent).unwrap()
    );
    assert!(
        studio::export(&stored.image, &stored.settings)
            .unwrap()
            .len()
            > 256
    );
}
#[test]
fn previous_projects_and_validations() {
    let doc = Document::sampler().unwrap();
    let s: Settings = serde_json::from_str(r#"{"width": 35, "hoop":"C"}"#).unwrap();
    assert_eq!(s.pattern, "tatami");
    assert_eq!(s.hoop, Hoop::C);
    assert!(s.zones.is_empty());
    assert!(studio::export(&doc.image, &s).is_ok());
    let mut s = doc.settings;
    s.zones[1].spacing = 0.0;
    assert!(studio::check_settings(&s).is_err());
    s.zones[1].spacing = 0.4;
    s.zones[0].pattern = "unknown".into();
    assert!(studio::check_settings(&s).is_err());
    s.zones.clear();
    s.pattern = "unknown".into();
    assert!(studio::check_settings(&s).is_err());
}
#[test]
fn file_guards_preserve_existing_files() {
    let temp = tempfile::tempdir().unwrap();
    let p = temp.path().join("name.jef");
    save(&p, b"previous").unwrap();
    let mut doc = Document::sample().unwrap();
    doc.settings.width = 200.;
    let req = bridge::Request::Export {
        settings: doc.settings.clone(),
    };
    assert!(bridge::write(&doc, &req, &p).is_err());
    assert_eq!(fs::read(&p).unwrap(), b"previous");
    assert!(save(temp.path(), b"data").is_err());
    let bad = temp.path().join("invalid.loom");
    for data in [
        r#"{"format":"LaGnome","version":3,"settings":{},"name":"x","png":"eA=="}"#,
        r#"{"format":"LaGnome","version":1,"settings":{},"name":"x","png":"!!!"}"#,
    ] {
        fs::write(&bad, data).unwrap();
        assert!(Document::open(&bad).is_err());
    }
    doc.name = "CON.svg".into();
    assert_eq!(doc.machine_name(), "DESIGN.JEF");
}
#[test]
fn legacy_projects_keep_their_original_stitch_indices() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("legacy.loom");
    let doc = Document::sample().unwrap();
    let mut s = doc.settings.clone();
    s.marks = vec![212];
    s.smoothing = 0;
    let before = studio::slice(&doc.image, &s).unwrap();
    doc.save_project(&s, &path).unwrap();
    let mut legacy: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    assert_eq!(legacy["version"], 2);
    legacy["version"] = 1.into();
    legacy["settings"]
        .as_object_mut()
        .unwrap()
        .remove("smoothing");
    fs::write(&path, serde_json::to_vec(&legacy).unwrap()).unwrap();
    let old = Document::open(&path).unwrap();
    assert_eq!(old.settings.smoothing, 0);
    let after = studio::slice(&old.image, &old.settings).unwrap();
    assert_eq!(
        serde_json::to_value(before).unwrap(),
        serde_json::to_value(after).unwrap()
    );
    s.smoothing = 84;
    doc.save_project(&s, &path).unwrap();
    assert_eq!(Document::open(&path).unwrap().settings.smoothing, 84);
}
#[test]
fn mascot_is_exportable_and_guide_is_inlined() {
    let doc = Document::mascot().unwrap();
    assert!(studio::export(&doc.image, &doc.settings).unwrap().len() > 1000);
    let html = lagnome::embedded_html();
    assert!(html.contains("window.showMachineGuide"));
    assert!(html.contains("Content-Security-Policy"));
    assert!(!html.contains("src=\"gnome.png\""));
    assert!(!html.contains("src=\"app.js\""));
    assert!(html.len() < 1_000_000);
}
