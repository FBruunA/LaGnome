//! LaGnome catalogue interchange. No archived file names are interpreted as paths.
//! The header contains a version and count. Each record is two little-endian u32
//! lengths, UTF-8 metadata, a complete .loom project and a CRC32 of both payloads.
use super::{Document, MISSING, STORAGE, Store, document, name, read_small};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashSet,
    fs::{self, File},
    io::{Read, Write},
    path::Path,
};

const MAGIC: &[u8; 8] = b"LGBOOK\0\x01";
const MAX_BYTES: u64 = 512 * 1024 * 1024;
const MAX_DESIGNS: usize = 5000;
const TOO_BIG: &str = "Back up 1–5,000 designs at a time, up to 512 MB. Filter the catalogue to select a smaller set.";
const DAMAGED: &str = "This backup is incomplete or damaged. No designs were imported from it.";
const CANNOT_WRITE: &str = "Couldn’t save the backup. Check free space and folder permissions.";

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Label {
    pub name: String,
    pub favorite: bool,
    pub modified: u64,
}

fn checksum(label: &[u8], data: &[u8]) -> [u8; 4] {
    let mut hasher = crc32fast::Hasher::new();
    hasher.update(label);
    hasher.update(data);
    hasher.finalize().to_le_bytes()
}

fn number(file: &mut File) -> Result<u32, String> {
    let mut bytes = [0; 4];
    file.read_exact(&mut bytes).map_err(|_| DAMAGED)?;
    Ok(u32::from_le_bytes(bytes))
}

impl Store {
    pub fn backup(&self, path: &Path, keys: &[String]) -> Result<usize, String> {
        self.prepare()?;
        if !(1..=MAX_DESIGNS).contains(&keys.len()) {
            return Err(TOO_BIG.into());
        }
        let dir = path
            .parent()
            .filter(|d| !d.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."));
        let mut out = tempfile::Builder::new()
            .prefix(".lagnome-")
            .tempfile_in(dir)
            .map_err(|_| CANNOT_WRITE)?;
        out.write_all(MAGIC)
            .and_then(|_| out.write_all(&(keys.len() as u32).to_le_bytes()))
            .map_err(|_| CANNOT_WRITE)?;
        let mut total = 12u64;
        let mut seen = HashSet::new();
        for key in keys {
            if !seen.insert(key) {
                return Err("Choose each design only once.".into());
            }
            let card = self.card(key)?;
            let label = serde_json::to_vec(&Label {
                name: card.name,
                favorite: card.favorite,
                modified: card.modified,
            })
            .map_err(|_| MISSING)?;
            if !(1..=document::MAX_FILE).contains(&card.bytes) {
                return Err(MISSING.into());
            }
            total += label.len() as u64 + card.bytes + 12;
            if total > MAX_BYTES {
                return Err(TOO_BIG.into());
            }
            let data = read_small(&self.dir(key)?.join("design.loom"), card.bytes)?;
            if data.len() as u64 != card.bytes {
                return Err(MISSING.into());
            }
            // A successful backup must contain projects that this app can actually reopen.
            Document::from_project_bytes(&data, String::new()).map_err(|_| MISSING)?;
            out.write_all(&(label.len() as u32).to_le_bytes())
                .and_then(|_| out.write_all(&(data.len() as u32).to_le_bytes()))
                .and_then(|_| out.write_all(&label))
                .and_then(|_| out.write_all(&data))
                .and_then(|_| out.write_all(&checksum(&label, &data)))
                .map_err(|_| CANNOT_WRITE)?;
        }
        out.as_file().sync_all().map_err(|_| CANNOT_WRITE)?;
        out.persist(path).map_err(|_| CANNOT_WRITE)?;
        Ok(keys.len())
    }

    /// Stage the entire book before making a single design visible.
    pub(super) fn restore(&self, path: &Path) -> Result<(usize, usize, usize), String> {
        let meta = path.metadata().map_err(|_| DAMAGED)?;
        if !meta.is_file() || meta.len() < 12 {
            return Err(DAMAGED.into());
        }
        if meta.len() > MAX_BYTES {
            return Err(TOO_BIG.into());
        }
        let mut file = File::open(path).map_err(|_| DAMAGED)?;
        let mut magic = [0; 8];
        file.read_exact(&mut magic).map_err(|_| DAMAGED)?;
        if &magic != MAGIC {
            return Err("Choose a LaGnome .loombook backup compatible with this version.".into());
        }
        let count = number(&mut file)? as usize;
        if !(1..=MAX_DESIGNS).contains(&count) {
            return Err(DAMAGED.into());
        }
        let mut remaining = meta.len() - 12;
        let mut staged = Vec::new();
        let mut reserved = HashSet::new();
        let mut duplicates = 0;
        for _ in 0..count {
            let n = number(&mut file)? as u64;
            let size = number(&mut file)? as u64;
            if !(1..=2048).contains(&n)
                || !(1..=document::MAX_FILE).contains(&size)
                || n + size + 12 > remaining
            {
                return Err(DAMAGED.into());
            }
            remaining -= n + size + 12;
            let mut raw = vec![0; n as usize];
            let mut data = vec![0; size as usize];
            let mut crc = [0; 4];
            file.read_exact(&mut raw)
                .and_then(|_| file.read_exact(&mut data))
                .and_then(|_| file.read_exact(&mut crc))
                .map_err(|_| DAMAGED)?;
            if crc != checksum(&raw, &data) {
                return Err(DAMAGED.into());
            }
            let label: Label = serde_json::from_slice(&raw).map_err(|_| DAMAGED)?;
            if name(&label.name).as_deref() != Ok(label.name.as_str())
                || label.modified > 8_640_000_000_000_000
            {
                return Err(DAMAGED.into());
            }
            let doc = Document::from_project_bytes(&data, String::new())?;
            if let Some((stage, dir)) = self.stage_copy(&doc, &doc.settings, data, &label, false)? {
                if !reserved.insert(dir.clone()) {
                    return Err(DAMAGED.into());
                }
                staged.push((stage, dir));
            } else {
                duplicates += 1;
            }
        }
        if remaining != 0 || file.read(&mut [0]).map_err(|_| DAMAGED)? != 0 {
            return Err(DAMAGED.into());
        }
        let mut added = 0;
        for (stage, dir) in staged {
            if dir.try_exists().is_ok_and(|exists| !exists) && fs::rename(stage.path(), dir).is_ok()
            {
                added += 1;
            }
        }
        let skipped = count - added - duplicates;
        if skipped == count {
            return Err(STORAGE.into());
        }
        Ok((added, duplicates, skipped))
    }
}
