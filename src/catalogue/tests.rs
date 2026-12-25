use super::*;
use image::{Rgba, RgbaImage};

fn fixture() -> Document {
    Document {
        name: "Daisy.png".into(),
        project: None,
        demo: false,
        image: RgbaImage::from_fn(160, 120, |x, y| {
            if x < 5 || y < 5 || x > 155 || y > 115 {
                Rgba([0; 4])
            } else if x < 80 {
                Rgba([5, 40, 120, 255])
            } else {
                Rgba([255, 60, 10, 255])
            }
        }),
        settings: Settings {
            width: 64.,
            precise_trace: true,
            colors: 2,
            ..Default::default()
        },
    }
}
fn list(store: &Store) -> serde_json::Value {
    serde_json::from_str(&store.run(Command::List, None).unwrap()).unwrap()
}
fn first(store: &Store) -> String {
    list(store)["items"][0]["key"].as_str().unwrap().into()
}

#[test]
fn saves_are_independent_versions_and_thumbnails_follow_the_plan() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("Catalogue");
    let store = Store::new(&dir);
    let doc = fixture();
    let mut recipe = doc.settings.clone();
    store.capture(&doc, &recipe, "Flower.loom").unwrap();
    let key = first(&store);
    let first_card = store.card(&key).unwrap();
    let preview = fs::read(store.dir(&key).unwrap().join("preview.png")).unwrap();
    assert!(image::load_from_memory(&preview).is_ok());
    assert_eq!(first_card.threads.len(), 2);
    store
        .run(
            Command::Rename {
                key: key.clone(),
                name: "Rød & blå".into(),
            },
            None,
        )
        .unwrap();
    store
        .run(
            Command::Favorite {
                key: key.clone(),
                value: true,
            },
            None,
        )
        .unwrap();
    store
        .capture(&doc, &recipe, "Different filename.loom")
        .unwrap();
    assert_eq!(list(&store)["items"].as_array().unwrap().len(), 1);
    recipe.black_outline = true;
    store.capture(&doc, &recipe, "Flower.loom").unwrap();
    let store = Store::new(&dir);
    let items = list(&store);
    assert_eq!(items["items"].as_array().unwrap().len(), 2);
    let next = items["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["key"] != key)
        .unwrap();
    assert_eq!(next["threads"][2], 1);
    let dir = store.dir(next["key"].as_str().unwrap()).unwrap();
    assert_ne!(preview, fs::read(dir.join("preview.png")).unwrap());
    assert!(store.card(&key).unwrap().favorite);
    let original = store.open(&key).unwrap();
    assert!(!original.settings.black_outline);
    assert_eq!(original.display_name(), "Rød & blå.loom");
    assert_eq!(original.image, doc.image);
}

#[test]
fn opt_out_persists_but_manual_add_works_including_unsewable_edits() {
    let tmp = tempfile::tempdir().unwrap();
    let store = Store::new(tmp.path());
    store
        .run(Command::Automatic { enabled: false }, None)
        .unwrap();
    let doc = fixture();
    let store = Store::new(tmp.path());
    store
        .capture(&doc, &doc.settings, "Automatic.loom")
        .unwrap();
    assert_eq!(list(&store)["items"], json!([]));
    let mut edit = doc.settings.clone();
    edit.exclude = vec![[0, 0], [1, 0]];
    store
        .run(
            Command::Add {
                name: "Draft".into(),
                settings: Box::new(edit.clone()),
            },
            Some(&doc),
        )
        .unwrap();
    let key = first(&store);
    assert_eq!(store.open(&key).unwrap().settings.exclude, edit.exclude);
    assert_eq!(store.card(&key).unwrap().stitches, 0);
    store
        .run(Command::Automatic { enabled: true }, None)
        .unwrap();
    store
        .capture(&doc, &doc.settings, "Automatic.loom")
        .unwrap();
    assert_eq!(list(&store)["items"].as_array().unwrap().len(), 2);
}

#[test]
fn import_skips_broken_files_and_remove_only_affects_private_copy() {
    let tmp = tempfile::tempdir().unwrap();
    let store = Store::new(&tmp.path().join("Catalogue"));
    let doc = fixture();
    let path = tmp.path().join("flower.LOOM");
    doc.save_project(&doc.settings, &path).unwrap();
    let bad = tmp.path().join("broken.loom");
    fs::write(&bad, b"bad").unwrap();
    let reply = store
        .import(&[
            bad,
            path.clone(),
            tmp.path().join("flower.JEF"),
            path.clone(),
        ])
        .unwrap();
    assert!(
        reply.contains("1 added") && reply.contains("2 skipped") && reply.contains("1 already")
    );
    let key = first(&store);
    for invalid in [
        "",
        "  ",
        "../Other",
        "C:\\",
        "test.",
        "<b>",
        &"X".repeat(81),
    ] {
        assert!(
            store
                .run(
                    Command::Rename {
                        key: key.clone(),
                        name: invalid.into()
                    },
                    None
                )
                .is_err()
        );
    }
    assert!(
        store
            .run(Command::Remove { key: "../".into() }, None)
            .is_err()
    );
    assert!(store.open("../../../outside").is_err());
    store
        .run(Command::Remove { key: key.clone() }, None)
        .unwrap();
    assert!(store.open(&key).is_err());
    assert_eq!(Document::open(&path).unwrap().image, doc.image);
    assert_eq!(list(&store)["items"], json!([]));
}

#[test]
fn broken_card_or_project_cannot_hide_or_replace_other_designs() {
    let tmp = tempfile::tempdir().unwrap();
    let store = Store::new(tmp.path());
    let doc = fixture();
    store.capture(&doc, &doc.settings, "Original.loom").unwrap();
    let key = first(&store);
    let dir = store.dir(&key).unwrap();
    fs::write(dir.join("design.loom"), b"broken").unwrap();
    assert!(store.open(&key).is_err());
    store.capture(&doc, &doc.settings, "Restored.loom").unwrap();
    fs::write(dir.join("card.json"), b"{").unwrap();
    let data = list(&store);
    assert_eq!(data["unavailable"], 1);
    assert_eq!(data["items"][0]["name"], "Restored");
    let restored = first(&store);
    assert_eq!(doc.image, store.open(&restored).unwrap().image);
    let reply = store
        .run(
            Command::Thumbs {
                keys: vec!["../bad".into(), restored.clone()],
                revision: 8,
            },
            None,
        )
        .unwrap();
    let thumbs: serde_json::Value = serde_json::from_str(&reply).unwrap();
    assert_eq!(thumbs["revision"], 8);
    assert_eq!(thumbs["images"].as_object().unwrap().len(), 1);
    assert!(
        thumbs["images"][&restored]
            .as_str()
            .unwrap()
            .starts_with("data:image/png;base64,")
    );
}

#[cfg(unix)]
#[test]
fn external_symlinks_are_not_catalogue_entries() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("Catalogue");
    let store = Store::new(&root);
    let doc = fixture();
    store.capture(&doc, &doc.settings, "Flower.loom").unwrap();
    let key = first(&store);
    let external = tmp.path().join("elsewhere");
    fs::rename(store.dir(&key).unwrap(), &external).unwrap();
    std::os::unix::fs::symlink(&external, root.join(&key)).unwrap();
    assert!(store.open(&key).is_err());
    assert!(store.run(Command::Remove { key }, None).is_err());
    assert!(external.join("design.loom").is_file());
}
