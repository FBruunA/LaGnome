use super::*;
use lagnome::{model::Settings, studio};
use serde_json::Value;
use std::fs;

fn ask(session: &mut Session, input: Value, path: Option<&Path>) -> Value {
    let path = path.map_or("", |path| path.to_str().unwrap());
    serde_json::from_str(&session.run(&input.to_string(), path)).unwrap()
}

#[test]
fn failed_slices_keep_revision_and_other_errors_do_not_stop_pending_slices() {
    let mut session = Session::default();
    for settings in [json!({"colors":"not a number"}), json!({})] {
        let response = ask(
            &mut session,
            json!({"type":"slice","id":27,"settings":settings}),
            None,
        );
        assert_eq!(response["type"], "error");
        assert_eq!(response["id"], 27);
    }
    let unknown = ask(&mut session, json!({"type":"bad","id":42}), None);
    assert_eq!(unknown["type"], "error");
    assert!(unknown.get("id").is_none());
    assert!(session.run("broken", "").contains("error"));
}

#[test]
fn saves_are_confirmed_only_after_a_successful_copy() {
    let dir = tempfile::tempdir().unwrap();
    let mut session = Session::default();
    let sample = ask(&mut session, json!({"type":"demo"}), None);
    let save = json!({"type":"save","settings":sample["settings"]});
    let stage = dir.path().join("local.tmp");
    let confirm = json!({"type":"savedAs"});
    let actual = Path::new("Fjær 🦋 2026.loom");
    let result = ask(&mut session, save.clone(), Some(&stage));
    assert_eq!(result["suggested"], "Luna moth.loom");
    assert_eq!(result["saved"], false);
    assert_eq!(result["staged"], true);
    assert!(session.current.as_ref().unwrap().project.is_none());
    ask(&mut session, json!({"type":"cancel"}), None);
    assert_eq!(
        ask(&mut session, confirm.clone(), Some(actual))["type"],
        "error"
    );
    ask(&mut session, save.clone(), Some(&stage));
    let done = ask(&mut session, confirm.clone(), Some(actual));
    assert_eq!(done["saved"], true);
    assert_eq!(done["project"], actual.to_str().unwrap());
    assert_eq!(ask(&mut session, confirm, Some(actual))["type"], "error");
    assert_eq!(
        ask(&mut session, save, Some(&stage))["suggested"],
        actual.to_str().unwrap()
    );

    let project = dir.path().join(actual);
    fs::rename(&stage, &project).unwrap();
    let read = ask(&mut session, json!({"type":"open"}), Some(&project));
    assert_eq!(read["type"], "image");
    assert_eq!(read["project"], done["project"]);
    assert_eq!(read["settings"], sample["settings"]);
    assert_eq!(read["url"], sample["url"]);
    assert_eq!(read["demo"], false);
}

#[test]
fn shared_preview_export_svg_and_preservation_of_the_current_project() {
    let dir = tempfile::tempdir().unwrap();
    let mut session = Session::default();
    let init = ask(&mut session, json!({"type":"ready"}), None);
    assert_eq!(init["chart"].as_array().unwrap().len(), 78);
    let sample = ask(&mut session, json!({"type":"sampler"}), None);
    let mut settings = sample["settings"].clone();
    assert_eq!(settings["zones"].as_array().unwrap().len(), 8);
    settings["marks"] = json!([42]);

    let bogus = dir.path().join("bad.loom");
    fs::write(&bogus, b"broken").unwrap();
    assert_eq!(
        ask(&mut session, json!({"type":"open"}), Some(&bogus))["type"],
        "error"
    );
    assert_eq!(
        ask(&mut session, json!({"type":"open","path":bogus}), None)["type"],
        "cancel"
    );
    let preview = ask(
        &mut session,
        json!({"type":"slice","id":12,"settings":settings}),
        None,
    );
    assert_eq!(preview["id"], 12);
    assert_eq!(preview["plan"]["blocks"].as_array().unwrap().len(), 2);
    assert!(preview["invalid"].is_null());
    let desktop = Document::sampler().unwrap();
    let recipe: Settings = serde_json::from_value(settings.clone()).unwrap();
    let reference = studio::export(&desktop.image, &recipe).unwrap();
    let jef = dir.path().join("staging.bin");
    let wrote = ask(
        &mut session,
        json!({"type":"export","settings":settings,"path":bogus}),
        Some(&jef),
    );
    assert_eq!(wrote["suggested"], "PATTERNS.JEF");
    assert_eq!(fs::read(&jef).unwrap(), reference);
    assert_eq!(fs::read(&bogus).unwrap(), b"broken");

    let svg = dir.path().join("staging.svg");
    let traced = ask(
        &mut session,
        json!({"type":"svg","settings":settings}),
        Some(&svg),
    );
    assert_eq!(traced["suggested"], "Pattern sampler - trace.svg");
    assert_eq!(
        fs::read_to_string(svg).unwrap().matches("<path ").count(),
        8
    );

    settings["marks"] = json!([9_999_999]);
    let invalid = ask(
        &mut session,
        json!({"type":"export","settings":settings}),
        Some(&jef),
    );
    assert_eq!(invalid["type"], "error");
    assert_eq!(fs::read(&jef).unwrap(), reference);
    ask(&mut session, json!({"type":"close"}), None);
    assert!(session.current.is_none());
}

#[test]
fn open_non_ascii_artwork_and_cancel_an_export_without_a_path() {
    let mut session = Session::default();
    let dir = tempfile::tempdir().unwrap();
    let svg = dir.path().join("花🪡.svg");
    fs::write(&svg, include_bytes!("../../../assets/Pattern sampler.svg")).unwrap();
    let image = ask(&mut session, json!({"type":"open"}), Some(&svg));
    assert_eq!(image["name"], "花🪡.svg");
    assert!(
        image["url"]
            .as_str()
            .unwrap()
            .starts_with("data:image/png;base64,")
    );
    assert_eq!(
        session.current.as_ref().unwrap().machine_name(),
        "DESIGN.JEF"
    );
    assert_eq!(
        ask(
            &mut session,
            json!({"type":"export","settings":Settings::default()}),
            None
        )["type"],
        "cancel"
    );
}

#[test]
fn private_recovery_snapshot_is_independent_of_public_save_state() {
    let dir = tempfile::tempdir().unwrap();
    let mut session = Session::default();
    let sample = ask(&mut session, json!({"type":"demo"}), None);
    let public = dir.path().join("public.loom");
    let recovery = dir.path().join("recovery.loom");
    let confirm = json!({"type":"savedAs"});
    let save = json!({"type":"save","settings":sample["settings"]});
    let mut snapshot = json!({"type":"snapshot","settings":sample["settings"]});
    snapshot["settings"]["width"] = json!(65.0);
    let staged = ask(&mut session, snapshot.clone(), Some(&recovery));
    assert_eq!(staged["saved"], false);
    assert_eq!(staged["suggested"], "Luna moth.loom");
    assert_eq!(
        ask(&mut session, confirm.clone(), Some(&public))["type"],
        "error"
    );
    assert!(session.current.as_ref().unwrap().project.is_none());
    assert_eq!(ask(&mut session, save, Some(&public))["type"], "success");
    snapshot["settings"]["width"] = json!(80.0);
    assert_eq!(
        ask(&mut session, snapshot.clone(), Some(&recovery))["type"],
        "success"
    );
    snapshot["settings"]["width"] = json!(-1.0);
    assert_eq!(
        ask(&mut session, snapshot, Some(&recovery))["type"],
        "error"
    );
    assert_eq!(Document::open(&recovery).unwrap().settings.width, 80.0);
    assert_eq!(Document::open(&public).unwrap().settings.width, 90.0);
    assert_eq!(
        ask(&mut session, confirm, Some(&public))["project"],
        "public.loom"
    );
}

#[test]
fn inspecting_cleanup_never_changes_pending_saves_or_active_settings() {
    let mut session = Session::default();
    let tmp = tempfile::tempdir().unwrap();
    let sample = ask(&mut session, json!({"type":"sampler"}), None);
    let public = tmp.path().join("public.loom");
    let save = json!({"type":"save","settings":sample["settings"]});
    assert_eq!(ask(&mut session, save, Some(&public))["staged"], true);
    let request = json!({"type":"inspect","id":43,"settings":{"cleanup":6,"width":46,"colors":1}});
    let inspected = ask(&mut session, request, None);
    assert_eq!(inspected["type"], "inspection");
    assert_eq!(inspected["id"], 43);
    assert!(inspected.get("plan").is_none());
    for bad in [json!({"cleanup":7}), json!({"cleanup":"invalid"})] {
        let response = ask(
            &mut session,
            json!({"type":"inspect","id":44,"settings":bad}),
            None,
        );
        assert_eq!(response["type"], "error");
        assert_eq!(response["id"], 44);
    }
    assert_eq!(
        serde_json::to_value(&session.current.as_ref().unwrap().settings).unwrap(),
        sample["settings"]
    );
    let done = ask(&mut session, json!({"type":"savedAs"}), Some(&public));
    assert_eq!(done["project"], "public.loom");
}
