//! Single-document Android adapter. Java owns system pickers, content URIs
//! and file verification. Only the worker provides private staging paths.
use jni::{
    JNIEnv,
    objects::{JClass, JString},
    sys::jstring,
};
use lagnome::{
    bridge::{self, Request},
    catalogue::{Command, Store},
    document::Document,
    model::Settings,
};
use serde::Deserialize;
use serde_json::json;
use std::{
    borrow::Cow,
    panic::{AssertUnwindSafe, catch_unwind},
    path::{Component, Path, PathBuf},
    ptr,
    sync::Mutex,
};

#[derive(Default)]
struct Session {
    current: Option<Document>,
    catalogue: Option<PathBuf>,
    pending: Option<PendingCopy>,
}

static SESSION: Mutex<Session> = Mutex::new(Session {
    current: None,
    catalogue: None,
    pending: None,
});

// Keep only the exact recipe of the file awaiting Android's read-back check.
// A lifecycle snapshot or another preview may use different settings.
enum PendingCopy {
    Project(Settings),
    Jef(Settings),
    Backup(usize),
}

// Parse the envelope separately so even failed slice requests can stop the
// progress indicator for the correct preview revision.
#[derive(Deserialize)]
struct Header<'a> {
    #[serde(rename = "type")]
    kind: &'a str,
    id: Option<u64>,
}

#[derive(Deserialize)]
struct Snapshot {
    settings: Settings,
}

fn error(message: &str, id: Option<u64>) -> String {
    let mut reply = json!({"type":"error","message":message});
    if let Some(id) = id {
        reply["id"] = id.into();
    }
    reply.to_string()
}

fn staged(suggested: String) -> String {
    json!({"type":"success","staged":true,"saved":false,"suggested":suggested}).to_string()
}

// Only walk a private, freshly created sibling of Catalogue. No path, filename
// or list of files supplied inside a WebView request is ever consulted.
fn staged_imports(root: &Path, dir: &Path) -> Result<Vec<PathBuf>, String> {
    let invalid = "Choose the projects again in Android Files.";
    if dir.parent() != root.parent()
        || !dir
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| name.starts_with("catalogue-import-"))
        || !dir.symlink_metadata().is_ok_and(|m| m.is_dir())
    {
        return Err(invalid.into());
    }
    let mut files = vec![];
    for sub in dir.read_dir().map_err(|_| invalid)? {
        let sub = sub.map_err(|_| invalid)?;
        if !sub.file_type().is_ok_and(|kind| kind.is_dir())
            || !sub
                .file_name()
                .to_string_lossy()
                .bytes()
                .all(|c| c.is_ascii_digit())
        {
            return Err(invalid.into());
        }
        for file in sub.path().read_dir().map_err(|_| invalid)? {
            let file = file.map_err(|_| invalid)?;
            if !file.file_type().is_ok_and(|kind| kind.is_file()) {
                return Err(invalid.into());
            }
            files.push(file.path());
        }
    }
    if files.is_empty() {
        return Err("Choose one or more .loom projects.".into());
    }
    files.sort_unstable();
    Ok(files)
}

impl Session {
    fn open(&mut self, next: Document) -> Result<String, String> {
        // Keep the previous artwork on a failed decode or preview encode.
        let reply = bridge::image(&next)?;
        self.current = Some(next);
        self.pending = None;
        Ok(reply)
    }

    fn verified(&mut self, kind: &str, path: &Path) -> Result<String, String> {
        let invalid = "No matching copy is waiting for verification.";
        let pending = self.pending.take().ok_or(invalid)?;
        let ext = path
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or_default();
        let (saved, settings) = match (kind, pending) {
            ("savedAs", PendingCopy::Project(s)) if ext.eq_ignore_ascii_case("loom") => (true, s),
            ("exported", PendingCopy::Jef(s)) if ext.eq_ignore_ascii_case("jef") => (false, s),
            ("backedUp", PendingCopy::Backup(count))
                if ext.eq_ignore_ascii_case("loombook")
                    && path.components().count() == 1
                    && !path.to_string_lossy().contains('\\') =>
            {
                let root = self.catalogue.as_deref().ok_or(invalid)?;
                let noun = if count == 1 { "design" } else { "designs" };
                return Store::new(root).list(&format!(
                    "Backed up {count} {noun} · {} verified",
                    path.display()
                ));
            }
            _ => return Err(invalid.into()),
        };
        let name = path.file_name().and_then(|s| s.to_str()).ok_or(invalid)?;
        if name.contains('\\') || path.components().any(|c| c == Component::ParentDir) {
            return Err(invalid.into());
        }
        let doc = self.current.as_mut().ok_or("Open a design first.")?;
        let mut reply = if saved {
            doc.saved_as(Path::new(name));
            json!({"type":"success","saved":true,"project":doc.display_name(),
                "message":format!("Project saved · {}",doc.display_name())})
        } else {
            json!({"type":"success","saved":false,"message":format!("Saved and verified · {name}")})
        };
        if let Some(root) = &self.catalogue {
            let captured = catch_unwind(AssertUnwindSafe(|| {
                Store::new(root).capture(doc, &settings, &doc.save_name())
            }))
            .unwrap_or_else(|_| Err("The catalogue copy could not be saved.".into()));
            if let Err(message) = captured {
                reply["catalogueWarning"] = message.into();
            }
        }
        Ok(reply.to_string())
    }

    fn execute(&mut self, kind: &str, raw: &str, path: &Path) -> Result<String, String> {
        match kind {
            "cancel" => {
                self.pending = None;
                return Ok(json!({"type":"cancel"}).to_string());
            }
            "savedAs" | "exported" | "backedUp" => return self.verified(kind, path),
            // Replay a committed dirty event on the worker without reserializing
            // its complete settings on Android's UI thread.
            "snapshot" | "dirty" => {
                if path.as_os_str().is_empty() {
                    return Ok(json!({"type":"cancel"}).to_string());
                }
                // Lifecycle saves may overlap an outstanding Android picker.
                // Keep both the public project name and its pending save intact.
                let Snapshot { settings } = serde_json::from_str(raw)
                    .map_err(|_| "Could not read the recovery settings.")?;
                let doc = self.current.as_ref().ok_or("Open a design first.")?;
                doc.save_project(&settings, path)?;
                return Ok(staged(doc.save_name()));
            }
            _ => {}
        }
        let req: Request =
            serde_json::from_str(raw).map_err(|_| "Could not read the design settings.")?;
        if matches!(
            req,
            Request::Open | Request::Save { .. } | Request::Export { .. } | Request::Svg { .. }
        ) && path.as_os_str().is_empty()
        {
            self.pending = None;
            return Ok(json!({"type":"cancel"}).to_string());
        }
        match req {
            Request::Ready => {
                if !path.as_os_str().is_empty() {
                    if !path.is_absolute()
                        || path.file_name() != Some("Catalogue".as_ref())
                        || path.components().any(|c| c == Component::ParentDir)
                        || path.is_symlink()
                    {
                        return Err("Invalid private catalogue location.".into());
                    }
                    self.catalogue = Some(path.to_path_buf());
                }
                let store = self.catalogue.as_deref().map(Store::new);
                Ok(bridge::init_with_canvas(store.as_ref()))
            }
            Request::Surface { surface } => {
                let root = self
                    .catalogue
                    .as_deref()
                    .ok_or("Canvas preferences are unavailable.")?;
                Store::new(root).save_canvas(&surface)?;
                Ok(json!({"type":"canvasSaved"}).to_string())
            }
            Request::Catalogue { command } => {
                let root = self
                    .catalogue
                    .as_deref()
                    .ok_or("The catalogue is unavailable. Reopen LaGnome.")?;
                let store = Store::new(root);
                match command {
                    Command::Open { key } => self.open(store.open(&key)?),
                    Command::Import => store.import(&staged_imports(root, path)?),
                    Command::Backup { keys } => {
                        self.pending = None;
                        // Only the Android worker supplies a private staging path.
                        // WebView requests cannot set the destination or report success.
                        if !path.is_absolute()
                            || path.file_name() != Some("outgoing.loombook".as_ref())
                            || path.parent().and_then(Path::file_name) != Some("cache".as_ref())
                            || path.components().any(|c| c == Component::ParentDir)
                            || path.is_symlink()
                        {
                            return Err("Choose a destination for the catalogue backup.".into());
                        }
                        let count = store.backup(path, &keys)?;
                        self.pending = Some(PendingCopy::Backup(count));
                        Ok(staged("LaGnome designs.loombook".into()))
                    }
                    _ => store.run(command, self.current.as_ref()),
                }
            }
            Request::Demo => self.open(Document::sample()?),
            Request::Sampler => self.open(Document::sampler()?),
            Request::Mascot => self.open(Document::mascot()?),
            Request::Open => self.open(Document::open(path)?),
            Request::Inspect { id, settings } => {
                let doc = self.current.as_ref().ok_or("Open a design first.")?;
                Ok(bridge::inspect(doc, id, &settings))
            }
            Request::Slice { id, settings } => {
                let doc = self.current.as_ref().ok_or("Open a design first.")?;
                Ok(bridge::preview(doc, id, &settings))
            }
            Request::Save { .. } | Request::Export { .. } | Request::Svg { .. } => {
                self.pending = None;
                let doc = self.current.as_ref().ok_or("Open a design first.")?;
                let suggested = match req {
                    Request::Save { .. } => doc.save_name(),
                    Request::Export { .. } => doc.machine_name(),
                    _ => format!("{} - trace.svg", doc.stem()),
                };
                bridge::write(doc, &req, path)?;
                self.pending = match req {
                    Request::Save { settings } => Some(PendingCopy::Project(settings)),
                    Request::Export { settings } => Some(PendingCopy::Jef(settings)),
                    _ => None,
                };
                // A staged file does not clear the project's dirty state.
                Ok(staged(suggested))
            }
            Request::Close => {
                *self = Self::default();
                Ok(json!({"type":"cancel"}).to_string())
            }
            _ => Err("Unsupported command for the embroidery engine.".into()),
        }
    }

    fn run(&mut self, raw: &str, path: &str) -> String {
        let Ok(header) = serde_json::from_str::<Header<'_>>(raw) else {
            return error("Could not read the design request.", None);
        };
        let id = matches!(header.kind, "slice" | "inspect")
            .then_some(header.id)
            .flatten();
        match catch_unwind(AssertUnwindSafe(|| {
            self.execute(header.kind, raw, Path::new(path))
        })) {
            Ok(Ok(reply)) => reply,
            Ok(Err(message)) => error(&message, id),
            Err(_) => error("Try a simpler image or increase detail cleanup.", id),
        }
    }
}

fn dispatch(env: &mut JNIEnv, request: &JString, path: &JString) -> String {
    if request.is_null() {
        return error("Missing design request.", None);
    }
    let Ok(input) = env.get_string(request) else {
        return error("Unable to read the design request.", None);
    };
    let raw: Cow<'_, str> = (&input).into();
    let path: String = if path.is_null() {
        String::new()
    } else {
        match env.get_string(path) {
            Ok(value) => value.into(),
            Err(_) => return error("Unable to read the file name.", None),
        }
    };
    let mut session = SESSION.lock().unwrap_or_else(|e| e.into_inner());
    session.run(&raw, &path)
}

/// Bound by studio.lagnome.app.Engine.run(String requestJson, String path).
/// The worker handles Android exceptions and never passes a WebView path.
#[unsafe(no_mangle)]
pub extern "system" fn Java_studio_lagnome_app_Engine_run(
    mut env: JNIEnv,
    _class: JClass,
    request: JString,
    path: JString,
) -> jstring {
    catch_unwind(AssertUnwindSafe(|| {
        let reply = dispatch(&mut env, &request, &path);
        // Keep any pending Java exception (e.g. low memory) intact.
        if env.exception_check().unwrap_or(true) {
            return ptr::null_mut();
        }
        env.new_string(reply)
            .map(JString::into_raw)
            .unwrap_or(ptr::null_mut())
    }))
    .unwrap_or(ptr::null_mut())
}

#[cfg(test)]
mod tests;
