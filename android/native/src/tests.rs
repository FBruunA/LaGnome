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
    assert_eq!(settings["zones"].as_array().unwrap().len(), 12);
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
    // Independent encodes can cross a second boundary in the JEF timestamp.
    let verified = fs::read(&jef).unwrap();
    assert_eq!(&verified[..8], &reference[..8]);
    assert!(verified[8..22].iter().all(u8::is_ascii_digit));
    assert_eq!(&verified[22..], &reference[22..]);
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
        12
    );

    settings["marks"] = json!([9_999_999]);
    let invalid = ask(
        &mut session,
        json!({"type":"export","settings":settings}),
        Some(&jef),
    );
    assert_eq!(invalid["type"], "error");
    assert_eq!(fs::read(&jef).unwrap(), verified);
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

fn catalogue_session() -> (tempfile::TempDir, Session, Value) {
    let dir = tempfile::tempdir().unwrap();
    let mut session = Session::default();
    let root = dir.path().join("Catalogue");
    assert_eq!(
        ask(&mut session, json!({"type":"ready"}), Some(&root))["type"],
        "init"
    );
    let image = dir.path().join("Patch.ppm");
    let mut bytes = b"P6\n16 16\n255\n".to_vec();
    for i in 0..256 {
        bytes.extend_from_slice(if i % 16 < 8 {
            &[255, 0, 0]
        } else {
            &[0, 0, 255]
        });
    }
    fs::write(&image, bytes).unwrap();
    let doc = ask(&mut session, json!({"type":"open"}), Some(&image));
    assert_eq!(doc["type"], "image");
    let mut settings = doc["settings"].clone();
    settings["width"] = json!(30.0);
    (dir, session, settings)
}

fn list(session: &mut Session) -> Vec<Value> {
    let reply = ask(session, json!({"type":"catalogue","action":"list"}), None);
    assert_eq!(reply["type"], "catalogue");
    reply["items"].as_array().unwrap().clone()
}

#[test]
fn catalogue_routes_keep_the_editor_unchanged_until_open() {
    let (_dir, mut session, settings) = catalogue_session();
    let current = session.current.as_ref().unwrap().settings.width;
    let add = json!({"type":"catalogue","action":"add","name":"Small patch","settings":settings});
    let result = ask(&mut session, add, None);
    assert_eq!(result["automatic"], true);
    let key = result["items"][0]["key"].as_str().unwrap();
    let thumbs = ask(
        &mut session,
        json!({"type":"catalogue","action":"thumbs","revision":19,"keys":[key]}),
        None,
    );
    assert_eq!(thumbs["type"], "catalogueThumbs");
    assert_eq!(thumbs["revision"], 19);
    assert!(
        thumbs["images"][key]
            .as_str()
            .unwrap()
            .starts_with("data:image/png;base64,")
    );
    let like = json!({"type":"catalogue","action":"favorite","key":key,"value":true});
    assert_eq!(ask(&mut session, like, None)["items"][0]["favorite"], true);
    let rename = json!({"type":"catalogue","action":"rename","key":key,"name":"Ny 🦋"});
    assert_eq!(ask(&mut session, rename, None)["items"][0]["name"], "Ny 🦋");
    let bad = json!({"type":"catalogue","action":"open","key":"../Patch.ppm"});
    assert_eq!(ask(&mut session, bad, None)["type"], "error");
    assert_eq!(session.current.as_ref().unwrap().settings.width, current);
    assert!(session.current.as_ref().unwrap().project.is_none());
    let opened = ask(
        &mut session,
        json!({"type":"catalogue","action":"open","key":key}),
        None,
    );
    assert_eq!(opened["project"], "Ny 🦋.loom");
    assert_eq!(opened["settings"], settings);
    let remove = json!({"type":"catalogue","action":"remove","key":key});
    assert_eq!(ask(&mut session, remove, None)["items"], json!([]));
    assert_eq!(
        session.current.as_ref().unwrap().display_name(),
        "Ny 🦋.loom"
    );
}

#[test]
fn only_verified_copies_populate_the_catalogue_with_the_staged_recipe() {
    let (dir, mut session, mut settings) = catalogue_session();
    let stage = dir.path().join("out.loom");
    let jef = dir.path().join("PATCH.JEF");
    let save = json!({"type":"save","settings":settings});
    let confirm = json!({"type":"savedAs"});
    let name = Path::new("Custom.loom");
    ask(&mut session, save.clone(), Some(&stage));
    ask(&mut session, json!({"type":"cancel"}), None);
    assert_eq!(
        ask(&mut session, confirm.clone(), Some(name))["type"],
        "error"
    );
    ask(&mut session, save, Some(&stage));
    let snapshot = dir.path().join("Recovered.loom");
    ask(
        &mut session,
        json!({"type":"snapshot","settings":{"width":11.0}}),
        Some(&snapshot),
    );
    assert!(list(&mut session).is_empty());
    assert_eq!(ask(&mut session, confirm, Some(name))["saved"], true);
    let cards = list(&mut session);
    assert_eq!(cards.len(), 1);
    assert_eq!(cards[0]["name"], "Custom");
    assert_eq!(cards[0]["size"][0], 30.0);
    assert!(session.pending.is_none());
    settings["width"] = json!(24.);
    let export = json!({"type":"export","settings":settings});
    let verified = json!({"type":"exported"});
    assert_eq!(
        ask(&mut session, export.clone(), Some(&jef))["staged"],
        true
    );
    assert_eq!(list(&mut session).len(), 1);
    ask(&mut session, json!({"type":"cancel"}), None);
    assert_eq!(
        ask(&mut session, verified.clone(), Some(&jef))["type"],
        "error"
    );
    ask(&mut session, export, Some(&jef));
    let receipt = ask(&mut session, verified.clone(), Some(&jef));
    assert_eq!(receipt["saved"], false);
    assert!(receipt.get("catalogueWarning").is_none());
    assert!(session.pending.is_none());
    let cards = list(&mut session);
    assert_eq!(cards.len(), 2);
    assert!(cards.iter().all(|card| card["name"] == "Custom"));
    assert!(cards.iter().any(|card| card["size"][0] == 24.0));
    let off = json!({"type":"catalogue","action":"automatic","enabled":false});
    assert_eq!(ask(&mut session, off, None)["automatic"], false);
    settings["width"] = json!(27.);
    ask(
        &mut session,
        json!({"type":"export","settings":settings}),
        Some(&jef),
    );
    assert_eq!(ask(&mut session, verified, Some(&jef))["type"], "success");
    assert_eq!(list(&mut session).len(), 2);
}

#[test]
fn failed_secondary_copy_cannot_invalidate_the_verified_file() {
    let (dir, mut session, settings) = catalogue_session();
    fs::write(dir.path().join("Catalogue"), b"occupied").unwrap();
    let stage = dir.path().join("out.loom");
    ask(
        &mut session,
        json!({"type":"save","settings":settings}),
        Some(&stage),
    );
    let receipt = ask(
        &mut session,
        json!({"type":"savedAs"}),
        Some(Path::new("Saved.loom")),
    );
    assert_eq!(receipt["saved"], true);
    assert_eq!(receipt["project"], "Saved.loom");
    assert!(receipt["catalogueWarning"].is_string());
    assert!(session.pending.is_none());
    assert_eq!(Document::open(&stage).unwrap().settings.width, 30.);
}

#[test]
fn staged_batch_import_preserves_equal_filenames_and_rejects_untrusted_paths() {
    let (dir, mut session, mut settings) = catalogue_session();
    let stage = dir.path().join("catalogue-import-123");
    for i in 0..3 {
        let folder = stage.join(i.to_string());
        fs::create_dir_all(&folder).unwrap();
        let path = folder.join("Garden.loom");
        if i < 2 {
            settings["width"] = json!(23.0 + i as f64);
            ask(
                &mut session,
                json!({"type":"snapshot","settings":settings}),
                Some(&path),
            );
        } else {
            fs::write(&path, b"broken").unwrap();
        }
    }
    let import = json!({"type":"catalogue","action":"import","paths":[stage]});
    for path in [None, Some(dir.path())] {
        assert_eq!(ask(&mut session, import.clone(), path)["type"], "error");
    }
    assert!(list(&mut session).is_empty());
    let imported = ask(&mut session, import.clone(), Some(&stage));
    let cards = imported["items"].as_array().unwrap();
    assert_eq!(cards.len(), 2);
    assert!(cards.iter().all(|card| card["name"] == "Garden"));
    assert_eq!(
        session.current.as_ref().unwrap().display_name(),
        "Patch.ppm"
    );
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(dir.path(), stage.join("3")).unwrap();
        assert_eq!(ask(&mut session, import, Some(&stage))["type"], "error");
    }
}

#[test]
fn catalogue_backup_is_verified_before_acknowledgement_and_restores_without_replacing_artwork() {
    let (dir, mut session, settings) = catalogue_session();
    let cache = dir.path().join("cache");
    fs::create_dir(&cache).unwrap();
    let output = cache.join("outgoing.loombook");
    let destination = Path::new("My flowers.loombook");
    let add = json!({"type":"catalogue","action":"add","name":"Small rose","settings":settings});
    let card = ask(&mut session, add, None)["items"][0].clone();
    let backup = json!({"type":"catalogue","action":"backup","keys":[card["key"]],"path":output});
    let done = json!({"type":"backedUp"});
    for path in [None, Some(destination), Some(dir.path())] {
        assert_eq!(ask(&mut session, backup.clone(), path)["type"], "error");
    }
    assert!(!output.exists());
    assert_eq!(
        ask(&mut session, backup.clone(), Some(&output))["staged"],
        true
    );
    ask(&mut session, json!({"type":"cancel"}), None);
    assert_eq!(
        ask(&mut session, done.clone(), Some(destination))["type"],
        "error"
    );
    assert_eq!(ask(&mut session, backup, Some(&output))["staged"], true);
    let recovery = dir.path().join("Recovered.loom");
    let edit = json!({"type":"dirty","value":true,"document":1,"settings":{"width":40.0}});
    assert_eq!(ask(&mut session, edit, Some(&recovery))["staged"], true);
    assert_eq!(Document::open(&recovery).unwrap().settings.width, 40.);
    let verified = ask(&mut session, done.clone(), Some(destination));
    assert_eq!(verified["type"], "catalogue");
    assert!(
        verified["message"]
            .as_str()
            .unwrap()
            .contains("Backed up 1 design")
    );
    assert_eq!(ask(&mut session, done, Some(destination))["type"], "error");
    let stage = dir.path().join("catalogue-import-456");
    fs::create_dir_all(stage.join("0")).unwrap();
    fs::rename(&output, stage.join("0").join(destination)).unwrap();
    let remove = json!({"type":"catalogue","action":"remove","key":card["key"]});
    assert_eq!(ask(&mut session, remove, None)["items"], json!([]));
    let import = json!({"type":"catalogue","action":"import"});
    let restored = ask(&mut session, import, Some(&stage));
    assert_eq!(restored["items"][0]["name"], "Small rose");
    assert_eq!(
        session.current.as_ref().unwrap().display_name(),
        "Patch.ppm"
    );
}

#[test]
fn canvas_is_remembered_between_sessions_without_touching_pending_file() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("Catalogue");
    let ready = json!({"type":"ready"});
    let mut session = Session::default();
    let init = ask(&mut session, ready.clone(), Some(&root));
    assert_eq!(init["rememberCanvas"], true);
    assert!(init["canvas"].is_null());
    let doc = ask(&mut session, json!({"type":"demo"}), None);
    let save = json!({"type":"save","settings":doc["settings"]});
    let staged_file = dir.path().join("copy.tmp");
    assert_eq!(ask(&mut session, save, Some(&staged_file))["staged"], true);
    let surface = json!({"kind":"denim","rgb":[21,34,58]});
    let reply = ask(
        &mut session,
        json!({"type":"surface","surface":surface}),
        None,
    );
    assert_eq!(reply["type"], "canvasSaved");
    let confirmed = ask(
        &mut session,
        json!({"type":"savedAs"}),
        Some(Path::new("copy.loom")),
    );
    assert_eq!(confirmed["saved"], true);
    let init = ask(&mut Session::default(), ready, Some(&root));
    assert_eq!(init["canvas"], surface);
}
