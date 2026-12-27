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

#[test]
fn backup_transfers_copies_and_preserves_local_edits_when_restored_twice() {
    let tmp = tempfile::tempdir().unwrap();
    let a = Store::new(&tmp.path().join("phone"));
    let b = Store::new(&tmp.path().join("desktop"));
    let doc = fixture();
    a.capture(&doc, &doc.settings, "Bølger.loom").unwrap();
    let chosen = first(&a);
    a.run(
        Command::Favorite {
            key: chosen.clone(),
            value: true,
        },
        None,
    )
    .unwrap();
    let mut recipe = doc.settings.clone();
    recipe.black_outline = true;
    recipe.pattern = "grain".into();
    recipe.scale = 125;
    recipe.marks = vec![5];
    a.capture(&doc, &recipe, "Bølger.loom").unwrap();
    let keys = list(&a)["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| d["key"].as_str().unwrap().to_owned())
        .collect::<Vec<_>>();
    let book = tmp.path().join("Portable.LOOMBOOK");
    assert_eq!(a.backup(&book, &keys).unwrap(), 2);
    assert!(
        b.import(std::slice::from_ref(&book))
            .unwrap()
            .contains("2 added")
    );
    for key in &keys {
        assert_eq!(
            serde_json::to_value(a.card(key).unwrap()).unwrap(),
            serde_json::to_value(b.card(key).unwrap()).unwrap()
        );
        let project = b.open(key).unwrap();
        assert_eq!(project.image, doc.image);
        if key != &chosen {
            assert!(project.settings.black_outline);
            assert_eq!(project.settings.scale, 125);
            assert_eq!(project.settings.marks, vec![5]);
        }
    }
    b.run(
        Command::Rename {
            key: chosen.clone(),
            name: "My copy".into(),
        },
        None,
    )
    .unwrap();
    b.run(
        Command::Favorite {
            key: chosen.clone(),
            value: false,
        },
        None,
    )
    .unwrap();
    let before = list(&b);
    assert!(b.import(&[book]).unwrap().contains("2 already"));
    assert_eq!(before, list(&b));
    assert_ne!(list(&a)["items"], list(&b)["items"]);
}

#[test]
fn damaged_or_oversized_backup_never_leaves_a_partial_import() {
    let tmp = tempfile::tempdir().unwrap();
    let a = Store::new(&tmp.path().join("source"));
    let b = Store::new(&tmp.path().join("destination"));
    let mut doc = fixture();
    a.capture(&doc, &doc.settings, "First.loom").unwrap();
    let key = first(&a);
    doc.settings.width = 72.;
    a.capture(&doc, &doc.settings, "Second.loom").unwrap();
    let keys = list(&a)["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| d["key"].as_str().unwrap().to_owned())
        .collect::<Vec<_>>();
    let book = tmp.path().join("Archive.loombook");
    assert_eq!(a.backup(&book, &keys).unwrap(), 2);
    let valid = fs::read(&book).unwrap();
    for invalid in [
        vec![],
        vec![key.clone(), key.clone()],
        vec!["../".into()],
        vec![key; 5001],
    ] {
        assert!(a.backup(&book, &invalid).is_err());
        assert_eq!(fs::read(&book).unwrap(), valid);
    }
    for i in [0, 7, 9, 14, 19, 64, valid.len() - 6, valid.len() - 1] {
        let mut data = valid.clone();
        data[i] ^= 0xff;
        fs::write(&book, data).unwrap();
        assert!(b.import(std::slice::from_ref(&book)).is_err());
        assert_eq!(list(&b)["items"], json!([]));
        assert_eq!(fs::read_dir(&b.root).unwrap().count(), 0);
    }
    for data in [
        &valid[..valid.len() - 1],
        &[valid.as_slice(), b"+extra"].concat(),
    ] {
        fs::write(&book, data).unwrap();
        assert!(b.import(std::slice::from_ref(&book)).is_err());
        assert_eq!(list(&b)["items"], json!([]));
    }
    fs::File::create(&book)
        .unwrap()
        .set_len(512 * 1024 * 1024 + 1)
        .unwrap();
    assert!(b.import(&[book]).is_err());
}

#[test]
fn canvas_is_device_only_and_corrupt_preferences_are_ignored() {
    use crate::{bridge, fabric::Surface};
    let dir = tempfile::tempdir().unwrap();
    let store = Store::new(dir.path());
    assert!(store.canvas().is_none());
    for kind in ["plain", "cotton", "linen", "denim", "knit", "towel"] {
        let value = json!({"kind":kind,"rgb":[0,128,255]});
        let surface: Surface = serde_json::from_value(value.clone()).unwrap();
        store.save_canvas(&surface).unwrap();
        assert_eq!(store.canvas(), Some(surface));
        let init: serde_json::Value =
            serde_json::from_str(&bridge::init_with_canvas(Some(&store))).unwrap();
        assert_eq!(init["canvas"], value);
        assert_eq!(init["rememberCanvas"], true);
        let list: serde_json::Value = serde_json::from_str(&store.list("").unwrap()).unwrap();
        assert_eq!(list["items"], json!([]));
    }
    for invalid in [
        json!({"kind":"path","rgb":[0,0,0]}),
        json!({"kind":"denim","rgb":[0,128,256]}),
        json!({"kind":"plain","rgb":[]}),
        json!({"kind":"cotton","rgb":[0,1,2],"art":"secret"}),
    ] {
        fs::write(dir.path().join("canvas.json"), invalid.to_string()).unwrap();
        assert!(store.canvas().is_none());
    }
    fs::write(dir.path().join("canvas.json"), [42u8; 257]).unwrap();
    assert!(store.canvas().is_none());
}
