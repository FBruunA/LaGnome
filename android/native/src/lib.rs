//! Single-document Android adapter. Java owns system pickers, content URIs
//! and file verification. Only the worker provides private staging paths.
use jni::{
    JNIEnv,
    objects::{JClass, JString},
    sys::jstring,
};
use lagnome::{
    bridge::{self, Request},
    document::Document,
    model::Settings,
};
use serde::Deserialize;
use serde_json::json;
use std::{
    borrow::Cow,
    panic::{AssertUnwindSafe, catch_unwind},
    path::Path,
    ptr,
    sync::Mutex,
};

#[derive(Default)]
struct Session {
    current: Option<Document>,
    awaiting_project_copy: bool,
}

static SESSION: Mutex<Session> = Mutex::new(Session {
    current: None,
    awaiting_project_copy: false,
});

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

impl Session {
    fn open(&mut self, next: Document) -> Result<String, String> {
        // Keep the previous artwork on a failed decode or preview encode.
        let reply = bridge::image(&next)?;
        self.current = Some(next);
        self.awaiting_project_copy = false;
        Ok(reply)
    }

    fn saved_as(&mut self, path: &Path) -> Result<String, String> {
        if !self.awaiting_project_copy || path.file_name().is_none() {
            return Err("No project copy is waiting for confirmation.".into());
        }
        let doc = self.current.as_mut().ok_or("Open a design first.")?;
        doc.saved_as(path);
        self.awaiting_project_copy = false;
        Ok(json!({
            "type":"success", "saved":true, "project":doc.display_name(),
            "message":format!("Project saved · {}",doc.display_name())
        })
        .to_string())
    }

    fn execute(&mut self, kind: &str, raw: &str, path: &Path) -> Result<String, String> {
        match kind {
            "cancel" => {
                self.awaiting_project_copy = false;
                return Ok(json!({"type":"cancel"}).to_string());
            }
            "savedAs" => return self.saved_as(path),
            "snapshot" => {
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
            self.awaiting_project_copy = false;
            return Ok(json!({"type":"cancel"}).to_string());
        }
        match req {
            Request::Ready => Ok(bridge::init()),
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
                self.awaiting_project_copy = false;
                let doc = self.current.as_ref().ok_or("Open a design first.")?;
                let suggested = match req {
                    Request::Save { .. } => doc.save_name(),
                    Request::Export { .. } => doc.machine_name(),
                    _ => format!("{} - trace.svg", doc.stem()),
                };
                bridge::write(doc, &req, path)?;
                self.awaiting_project_copy = matches!(req, Request::Save { .. });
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
