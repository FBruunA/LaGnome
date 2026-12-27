//! Device-local, independent copies. Only native code supplies the root and import paths.
//! The webview gets opaque keys, small metadata and thumbnails for the visible page.
use crate::{
    document::{self, Document},
    model::{Hoop, Settings},
    studio,
};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::{
    fs,
    io::{ErrorKind, Read},
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

mod backup;
mod preview;
#[cfg(test)]
mod tests;

#[derive(Debug, Deserialize)]
#[serde(tag = "action", rename_all = "lowercase")]
pub enum Command {
    List,
    Thumbs {
        keys: Vec<String>,
        revision: u64,
    },
    Open {
        key: String,
    },
    Import,
    Backup {
        keys: Vec<String>,
    },
    Add {
        name: String,
        settings: Box<Settings>,
    },
    Favorite {
        key: String,
        value: bool,
    },
    Rename {
        key: String,
        name: String,
    },
    Remove {
        key: String,
    },
    Automatic {
        enabled: bool,
    },
}

#[derive(Serialize, Deserialize)]
struct Card {
    key: String,
    name: String,
    source: String,
    modified: u64,
    favorite: bool,
    hoop: Hoop,
    size: [f64; 2],
    stitches: usize,
    threads: Vec<u8>,
    bytes: u64,
}

pub struct Store {
    root: PathBuf,
}

const MISSING: &str =
    "This catalogue copy is missing or damaged. Import the original project again.";
const STORAGE: &str =
    "Couldn’t access the catalogue. Check the available space and folder permissions.";

fn name(label: &str) -> Result<String, String> {
    let label = label.trim();
    if label.is_empty()
        || label.chars().count() > 80
        || label.chars().any(|c| {
            c.is_control() || matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|')
        })
        || label.ends_with('.')
    {
        return Err("Use 1–80 characters without file separators or a trailing dot.".into());
    }
    Ok(label.to_owned())
}

fn file_label(filename: &str) -> String {
    let raw = Path::new(filename)
        .file_stem()
        .and_then(|v| v.to_str())
        .unwrap_or("Design");
    let clean: String = raw
        .chars()
        .filter(|c| !c.is_control())
        .map(|c| if "/\\:*?\"<>|".contains(c) { '_' } else { c })
        .take(80)
        .collect();
    name(clean.trim_end_matches('.')).unwrap_or_else(|_| "Design".into())
}

fn read_small(path: &Path, limit: u64) -> Result<Vec<u8>, String> {
    if !path
        .symlink_metadata()
        .is_ok_and(|m| m.is_file() && m.len() <= limit)
    {
        return Err(MISSING.into());
    }
    let mut bytes = Vec::new();
    fs::File::open(path)
        .and_then(|f| f.take(limit + 1).read_to_end(&mut bytes))
        .map_err(|_| MISSING)?;
    if bytes.len() as u64 > limit {
        return Err(MISSING.into());
    }
    Ok(bytes)
}

impl Store {
    pub fn new(root: &Path) -> Self {
        Self {
            root: root.to_owned(),
        }
    }

    fn prepare(&self) -> Result<(), String> {
        fs::create_dir_all(&self.root).map_err(|_| STORAGE)?;
        if !self.root.symlink_metadata().is_ok_and(|m| m.is_dir()) {
            return Err(STORAGE.into());
        }
        Ok(())
    }

    /// One tiny local preference, kept outside every project and backup.
    pub fn canvas(&self) -> Option<crate::fabric::Surface> {
        if !self.root.symlink_metadata().is_ok_and(|m| m.is_dir()) {
            return None;
        }
        let bytes = read_small(&self.root.join("canvas.json"), 256).ok()?;
        serde_json::from_slice(&bytes).ok()
    }

    pub fn save_canvas(&self, surface: &crate::fabric::Surface) -> Result<(), String> {
        self.prepare()?;
        let data = serde_json::to_vec(surface).map_err(|_| STORAGE)?;
        document::save(&self.root.join("canvas.json"), &data)
    }

    fn automatic(&self) -> Result<bool, String> {
        self.root
            .join("manual-only")
            .try_exists()
            .map(|exists| !exists)
            .map_err(|_| STORAGE.into())
    }

    fn dir(&self, key: &str) -> Result<PathBuf, String> {
        if key.len() != 16 || !key.bytes().all(|c| c.is_ascii_hexdigit()) {
            return Err(MISSING.into());
        }
        let dir = self.root.join(key);
        if !dir.symlink_metadata().is_ok_and(|m| m.is_dir()) {
            return Err(MISSING.into());
        }
        Ok(dir)
    }

    fn card(&self, key: &str) -> Result<Card, String> {
        let bytes = read_small(&self.dir(key)?.join("card.json"), 16384)?;
        let card: Card = serde_json::from_slice(&bytes).map_err(|_| MISSING)?;
        if card.key != key || name(&card.name).as_deref() != Ok(card.name.as_str()) {
            return Err(MISSING.into());
        }
        Ok(card)
    }

    fn write_card(dir: &Path, card: &Card) -> Result<(), String> {
        let data = serde_json::to_vec(card).map_err(|_| STORAGE)?;
        document::save(&dir.join("card.json"), &data).map_err(|_| STORAGE.into())
    }

    pub fn list(&self, message: &str) -> Result<String, String> {
        self.prepare()?;
        let mut items = Vec::new();
        let mut unavailable = 0;
        for entry in fs::read_dir(&self.root).map_err(|_| STORAGE)? {
            let Ok(entry) = entry else {
                unavailable += 1;
                continue;
            };
            let key = entry.file_name();
            let Some(key) = key.to_str() else { continue };
            if key.len() != 16 || !key.bytes().all(|c| c.is_ascii_hexdigit()) {
                continue;
            }
            match self.card(key) {
                Ok(card) => items.push(card),
                Err(_) => unavailable += 1,
            }
        }
        items.sort_by_key(|card| std::cmp::Reverse(card.modified));
        Ok(json!({"type":"catalogue","items":items,"automatic":self.automatic()?,"message":message,"unavailable":unavailable}).to_string())
    }

    pub fn open(&self, key: &str) -> Result<Document, String> {
        self.prepare()?;
        let card = self.card(key)?;
        let path = self.dir(key)?.join("design.loom");
        if !path.symlink_metadata().is_ok_and(|m| m.is_file()) {
            return Err(MISSING.into());
        }
        let mut doc = Document::open(&path)?;
        doc.project = Some(format!("{}.loom", card.name));
        Ok(doc)
    }

    // Only called after a successful external save or verified machine-file transfer.
    pub fn capture(
        &self,
        doc: &Document,
        settings: &Settings,
        filename: &str,
    ) -> Result<(), String> {
        self.prepare()?;
        if self.automatic()? {
            self.insert(doc, settings, file_label(filename))?;
        }
        Ok(())
    }

    fn insert(&self, doc: &Document, settings: &Settings, label: String) -> Result<bool, String> {
        let data = doc.project_bytes(settings)?;
        let modified = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as u64;
        let Some((stage, dir)) = self.stage_copy(
            doc,
            settings,
            data,
            &backup::Label {
                name: label,
                modified,
                favorite: false,
            },
            true,
        )?
        else {
            return Ok(false);
        };
        fs::rename(stage.path(), dir).map_err(|_| STORAGE)?;
        Ok(true)
    }

    fn stage_copy(
        &self,
        doc: &Document,
        settings: &Settings,
        data: Vec<u8>,
        label: &backup::Label,
        touch: bool,
    ) -> Result<Option<(tempfile::TempDir, PathBuf)>, String> {
        // A stable lookup hint only. Check the complete bytes before treating a save
        // as a duplicate. Different versions, even with identical titles, coexist.
        let mut hash = data.iter().fold(0xcbf29ce484222325u64, |h, &v| {
            (h ^ v as u64).wrapping_mul(0x100000001b3)
        });
        let (key, dir) = loop {
            let key = format!("{hash:016x}");
            let dir = self.root.join(&key);
            match dir.symlink_metadata() {
                Err(err) if err.kind() == ErrorKind::NotFound => break (key, dir),
                Err(_) => return Err(STORAGE.into()),
                Ok(_) => {}
            }
            if let Ok(mut card) = self.card(&key)
                && card.bytes == data.len() as u64
                && read_small(&dir.join("design.loom"), card.bytes).is_ok_and(|b| b == data)
            {
                if touch {
                    card.modified = label.modified;
                    Self::write_card(&dir, &card)?;
                }
                return Ok(None);
            }
            hash = hash.wrapping_add(1);
        };
        let stage = tempfile::Builder::new()
            .prefix(".adding-")
            .tempdir_in(&self.root)
            .map_err(|_| STORAGE)?;
        document::save(&stage.path().join("design.loom"), &data).map_err(|_| STORAGE)?;
        let bytes = data.len() as u64;
        drop(data);
        let mut size = [
            settings.width,
            settings.width * doc.image.height() as f64 / doc.image.width() as f64,
        ];
        if settings.rotation % 180 != 0 {
            size.swap(0, 1);
        }
        let mut card = Card {
            key,
            name: label.name.clone(),
            source: doc.name.clone(),
            modified: label.modified,
            favorite: label.favorite,
            hoop: settings.hoop,
            size,
            stitches: 0,
            threads: vec![],
            bytes,
        };
        let thumb = studio::slice(&doc.image, settings)
            .ok()
            .and_then(|(plan, _)| preview::stitches(&plan, &mut card))
            .unwrap_or_else(|| preview::artwork(doc));
        document::save(&stage.path().join("preview.png"), &thumb).map_err(|_| STORAGE)?;
        Self::write_card(stage.path(), &card)?;
        Ok(Some((stage, dir)))
    }

    pub fn import(&self, paths: &[PathBuf]) -> Result<String, String> {
        self.prepare()?;
        let (mut added, mut duplicates, mut skipped) = (0, 0, 0);
        for path in paths {
            if path
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("loombook"))
            {
                match self.restore(path) {
                    Ok((a, d, s)) => {
                        added += a;
                        duplicates += d;
                        skipped += s;
                    }
                    Err(e) if paths.len() == 1 => return Err(e),
                    Err(_) => skipped += 1,
                }
                continue;
            }
            if !path
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("loom"))
            {
                skipped += 1;
                continue;
            }
            let Ok(doc) = Document::open(path) else {
                skipped += 1;
                continue;
            };
            match self.insert(&doc, &doc.settings, file_label(doc.display_name())) {
                Ok(true) => added += 1,
                Ok(false) => duplicates += 1,
                Err(_) => skipped += 1,
            }
        }
        let mut message = format!("{added} added");
        if duplicates > 0 {
            message.push_str(&format!(" · {duplicates} already in catalogue"));
        }
        if skipped > 0 {
            message.push_str(&format!(
                " · {skipped} skipped. Check the projects, backups and free space."
            ));
        }
        self.list(&message)
    }

    pub fn run(&self, cmd: Command, current: Option<&Document>) -> Result<String, String> {
        self.prepare()?;
        let message = match cmd {
            Command::Open { .. } | Command::Import | Command::Backup { .. } => {
                return Err("Use the native project picker.".into());
            }
            Command::List => "",
            Command::Thumbs { keys, revision } => {
                let mut images = serde_json::Map::new();
                for key in keys.into_iter().take(12) {
                    if let Ok(dir) = self.dir(&key)
                        && let Ok(png) = read_small(&dir.join("preview.png"), 256 * 1024)
                        && png.starts_with(b"\x89PNG\r\n\x1a\n")
                    {
                        images.insert(
                            key,
                            json!(format!("data:image/png;base64,{}", STANDARD.encode(png))),
                        );
                    }
                }
                return Ok(
                    json!({"type":"catalogueThumbs","revision":revision,"images":images})
                        .to_string(),
                );
            }
            Command::Add {
                name: label,
                settings,
            } => {
                if self.insert(
                    current.ok_or("Open a design first.")?,
                    &settings,
                    name(&label)?,
                )? {
                    "Editable copy saved on this device."
                } else {
                    "This exact design is already here. Use Rename to change its name."
                }
            }
            Command::Rename { key, name: label } => {
                let mut card = self.card(&key)?;
                card.name = name(&label)?;
                Self::write_card(&self.dir(&key)?, &card)?;
                "Catalogue copy renamed."
            }
            Command::Favorite { key, value } => {
                let mut card = self.card(&key)?;
                card.favorite = value;
                Self::write_card(&self.dir(&key)?, &card)?;
                ""
            }
            Command::Remove { key } => {
                let dir = self.dir(&key)?;
                self.card(&key)?;
                // Never recurse into an unexpected folder, even if the contents were modified.
                for file in ["design.loom", "preview.png", "card.json"] {
                    if let Err(e) = fs::remove_file(dir.join(file))
                        && e.kind() != ErrorKind::NotFound
                    {
                        return Err(STORAGE.into());
                    }
                }
                let _ = fs::remove_dir(dir);
                "Catalogue copy removed. External files are unchanged."
            }
            Command::Automatic { enabled } => {
                let flag = self.root.join("manual-only");
                if enabled {
                    if let Err(e) = fs::remove_file(flag)
                        && e.kind() != ErrorKind::NotFound
                    {
                        return Err(STORAGE.into());
                    }
                    "New project saves and JEF exports will be added here."
                } else {
                    document::save(&flag, b"1").map_err(|_| STORAGE)?;
                    "Auto-add is off. Choose Save current to keep a copy."
                }
            }
        };
        self.list(message)
    }
}
