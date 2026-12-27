#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]
//! Native shell. The embedded webview has no network or disk privileges through
//! the IPC bridge. File paths only come from native pickers, the OS or argv.
mod recovery;
use lagnome::embedded_html;
use lagnome::{
    bridge::{self, Request},
    catalogue::{Command, Store},
    document::{Document, FORMATS},
    fabric::{self, Action as FabricAction},
};
use rfd::{FileDialog, MessageButtons, MessageDialog, MessageDialogResult, MessageLevel};
use serde_json::json;
use std::{
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
        mpsc,
    },
    thread,
};
use tao::{
    dpi::LogicalSize,
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder},
    window::{Window, WindowBuilder},
};
use wry::{WebView, WebViewBuilder};

enum Action {
    Request(Box<Request>),
    Drop(PathBuf),
    Opened(Arc<Document>, String),
    Resumed(Arc<Document>, String),
    RecoveryFailed(PathBuf),
    Reply(String),
    Stored(Option<PathBuf>, String),
    Catalogue(String),
    Fabric(String),
    StartupFailed(PathBuf, String),
    Failed(String),
}
enum Job {
    Startup(PathBuf),
    Recover(PathBuf),
    Read(PathBuf),
    Demo,
    Mascot,
    Sampler,
    Preview(Arc<Document>, Arc<AtomicU64>, u64, Request),
    Write(Arc<Document>, PathBuf, Request),
    Catalogue(Option<Arc<Document>>, Command, Vec<PathBuf>),
    Fabric(FabricAction, PathBuf),
    Canvas(fabric::Surface),
}

fn local_root() -> Result<PathBuf, String> {
    #[cfg(target_os = "macos")]
    let base = std::env::var_os("HOME")
        .map(|home| PathBuf::from(home).join("Library/Application Support"));
    #[cfg(windows)]
    let base = std::env::var_os("LOCALAPPDATA").map(PathBuf::from);
    #[cfg(not(any(windows, target_os = "macos")))]
    let base = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|p| PathBuf::from(p).join(".local/share")));
    let dir = base
        .filter(|p| p.is_absolute())
        .ok_or("Your local application folder is unavailable.")?;
    Ok(dir.join("LaGnome"))
}

fn catalogue() -> Result<Store, String> {
    Ok(Store::new(&local_root()?.join("Catalogue")))
}

fn open_reference(index: usize) {
    // All destinations are baked into the guide. Never launch an IPC-supplied URL.
    let Some(url) = include_str!("../ui/guide.html")
        .split("<a href=\"")
        .skip(1)
        .nth(index)
        .and_then(|part| part.split('"').next())
    else {
        return;
    };
    if !url.starts_with("https://www.janome.com/") {
        return;
    }
    #[cfg(target_os = "macos")]
    let _ = std::process::Command::new("/usr/bin/open").arg(url).spawn();
    #[cfg(windows)]
    if let Some(dir) = std::env::var_os("SystemRoot") {
        let _ = std::process::Command::new(PathBuf::from(dir).join("System32/rundll32.exe"))
            .arg("url.dll,FileProtocolHandler")
            .arg(url)
            .spawn();
    }
}

fn send(web: &WebView, msg: &str) {
    if let Err(e) = web.evaluate_script(&format!("window.receive({msg});")) {
        eprintln!("Webview: {e}");
    }
}
fn status(web: &WebView, kind: &str, message: &str) {
    send(web, &json!({"type":kind,"message":message}).to_string());
}
fn title(window: &Window, doc: &Document, dirty: bool) {
    let mark = if dirty { " *" } else { "" };
    window.set_title(&format!(
        "{}{mark}  ·  LaGnome {}",
        doc.display_name(),
        env!("CARGO_PKG_VERSION")
    ));
}
fn confirm(window: &Window, dirty: bool) -> bool {
    !dirty
        || MessageDialog::new()
            .set_title("Unsaved project")
            .set_parent(window)
            .set_description(
                "Discard your changes? Choose No to return and save a .loom project first.",
            )
            .set_level(MessageLevel::Warning)
            .set_buttons(MessageButtons::YesNo)
            .show()
            == MessageDialogResult::Yes
}

fn choose_output(
    window: &Window,
    name: String,
    title: &str,
    ext: &str,
) -> Result<Option<PathBuf>, String> {
    let Some(mut p) = FileDialog::new()
        .set_parent(window)
        .set_file_name(name)
        .set_title(title)
        .add_filter(title, &[ext])
        .save_file()
    else {
        return Ok(None);
    };
    if p.extension().is_none() {
        p.set_extension(ext);
        if p.try_exists().unwrap_or(true) {
            return Err(
                "A file with that name already exists. Include the extension to replace it.".into(),
            );
        }
    }
    if !p.extension().unwrap_or_default().eq_ignore_ascii_case(ext) {
        return Err(format!("Please use the .{ext} extension."));
    }
    Ok(Some(p))
}

fn opened(doc: Document) -> Result<Action, String> {
    let msg = bridge::image(&doc)?;
    Ok(Action::Opened(Arc::new(doc), msg))
}

fn perform(job: Job) -> Result<Option<Action>, String> {
    let result = match job {
        Job::Canvas(surface) => {
            if catalogue()
                .and_then(|store| store.save_canvas(&surface))
                .is_err()
            {
                return Ok(Some(Action::Reply(
                    json!({"type":"canvasWarning"}).to_string(),
                )));
            }
            return Ok(None);
        }
        Job::Sampler => opened(Document::sampler()?)?,
        Job::Mascot => opened(Document::mascot()?)?,
        Job::Demo => opened(Document::sample()?)?,
        Job::Startup(path) | Job::Read(path) => opened(Document::open(&path)?)?,
        Job::Recover(path) => {
            let mut doc = Document::open(&path)?;
            doc.project = None;
            doc.project = Some(format!("Recovered {}.loom", doc.stem()));
            let msg = bridge::image_with_status(&doc, true)?;
            Action::Resumed(Arc::new(doc), msg)
        }
        Job::Preview(doc, latest, generation, request) => {
            // A slider can queue many transient previews. Skip superseded ones.
            if latest.load(Ordering::Acquire) != generation {
                return Ok(None);
            }
            let reply = match request {
                Request::Slice { id, settings } => bridge::preview(&doc, id, &settings),
                Request::Inspect { id, settings } => bridge::inspect(&doc, id, &settings),
                _ => return Err("Invalid preview request.".into()),
            };
            if latest.load(Ordering::Acquire) != generation {
                return Ok(None);
            }
            Action::Reply(reply)
        }
        Job::Catalogue(doc, command, paths) => match command {
            Command::Open { key } => opened(catalogue()?.open(&key)?)?,
            Command::Import => Action::Catalogue(catalogue()?.import(&paths)?),
            Command::Backup { keys } => {
                let store = catalogue()?;
                let count = store.backup(paths.first().ok_or("Choose a backup file.")?, &keys)?;
                let unit = if count == 1 { "design" } else { "designs" };
                Action::Catalogue(store.list(&format!(
                    "Backed up {count} {unit}. Choose Import to restore on this or another device."
                ))?)
            }
            Command::Thumbs { revision, .. } => Action::Reply(
                catalogue()
                    .and_then(|store| store.run(command, None))
                    .unwrap_or_else(|_| {
                        json!({"type":"catalogueThumbs","revision":revision,"images":{}})
                            .to_string()
                    }),
            ),
            _ => Action::Catalogue(catalogue()?.run(command, doc.as_deref())?),
        },
        Job::Fabric(action, path) => {
            let result = match action {
                FabricAction::Photo => fabric::photo(&path),
                FabricAction::Save { png } => fabric::save(&path, &png),
                _ => Err("Choose a fabric photo on this computer.".into()),
            };
            Action::Fabric(
                result.unwrap_or_else(|error| json!({"type":"fabric","error":error}).to_string()),
            )
        }
        Job::Write(doc, path, req) => {
            let mut msg = bridge::write(&doc, &req, &path)?;
            // A catalogue failure cannot turn a completed file write into a failed save.
            if let Request::Save { settings } | Request::Export { settings } = &req {
                let name = if matches!(req, Request::Save { .. }) {
                    path.file_name()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .into_owned()
                } else {
                    doc.save_name()
                };
                let captured = std::panic::catch_unwind(|| {
                    catalogue().and_then(|store| store.capture(&doc, settings, &name))
                });
                if !matches!(captured, Ok(Ok(())))
                    && let Ok(mut receipt) = serde_json::from_str::<serde_json::Value>(&msg)
                {
                    receipt["catalogueWarning"] = json!(
                        "The file was saved, but the catalogue copy could not be added. Check free space."
                    );
                    msg = receipt.to_string();
                }
            }
            Action::Stored(matches!(req, Request::Save { .. }).then_some(path), msg)
        }
    };
    Ok(Some(result))
}

fn main() {
    if let Err(e) = run() {
        MessageDialog::new()
            .set_title("LaGnome could not start")
            .set_level(MessageLevel::Error)
            .set_description(format!(
                "{e}{}",
                if cfg!(windows) {
                    "\nCheck that Microsoft Edge WebView2 Runtime is installed."
                } else {
                    ""
                }
            ))
            .show();
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let event_loop = EventLoopBuilder::<Action>::with_user_event().build();
    let mut size = LogicalSize::new(1360., 860.);
    if let Some(mon) = event_loop.primary_monitor() {
        let screen = mon.size().to_logical::<f64>(mon.scale_factor());
        size.width = (screen.width - 36.).clamp(980., 1360.);
        size.height = (screen.height - 110.).clamp(680., 860.);
    }
    let builder = WindowBuilder::new()
        .with_title(concat!(
            "LaGnome ",
            env!("CARGO_PKG_VERSION"),
            " · Janome 350E"
        ))
        .with_inner_size(size)
        .with_min_inner_size(LogicalSize::new(980., 680.));
    #[cfg(windows)]
    let builder = {
        let icon = image::load_from_memory(include_bytes!("../assets/icon.ico"))?.into_rgba8();
        let (w, h) = icon.dimensions();
        builder.with_window_icon(Some(tao::window::Icon::from_rgba(icon.into_raw(), w, h)?))
    };
    let window = builder.build(&event_loop)?;
    let incoming = event_loop.create_proxy();
    let drop_proxy = event_loop.create_proxy();
    let data_dir = if cfg!(windows) {
        std::env::var_os("LOCALAPPDATA").map(|d| PathBuf::from(d).join("LaGnome").join("WebView"))
    } else {
        None
    };
    let mut context = wry::WebContext::new(data_dir);
    let builder = WebViewBuilder::new_with_web_context(&mut context)
        .with_html(embedded_html())
        .with_accept_first_mouse(true)
        .with_back_forward_navigation_gestures(false)
        .with_navigation_handler(|url| url == "about:blank" || url.starts_with("data:text/html"))
        .with_new_window_req_handler(|_, _| wry::NewWindowResponse::Deny)
        .with_ipc_handler(move |req| {
            let event = match serde_json::from_str::<Request>(req.body()) {
                Ok(r) => Action::Request(Box::new(r)),
                Err(e) => Action::Failed(format!("Could not read the request. {e}")),
            };
            let _ = incoming.send_event(event);
        })
        .with_drag_drop_handler(move |ev| {
            if let wry::DragDropEvent::Drop { paths, .. } = ev
                && let Some(p) = paths.first()
            {
                let _ = drop_proxy.send_event(Action::Drop(p.clone()));
            }
            true
        });
    #[cfg(windows)]
    let builder = {
        use wry::WebViewBuilderExtWindows;
        builder
            .with_browser_accelerator_keys(false)
            .with_default_context_menus(false)
    };
    let web = builder.build(&window)?;
    let output = event_loop.create_proxy();
    let (queue, rx) = mpsc::channel::<Job>();
    // A speculative cleanup cannot cancel the actual editor preview.
    let slice_generation = Arc::new(AtomicU64::new(0));
    let inspect_generation = Arc::new(AtomicU64::new(0));
    thread::Builder::new().name("digitizer".into()).stack_size(12*1024*1024).spawn(move||{
        for job in rx {
            let id = match &job {
                Job::Preview(_, _, _, Request::Slice { id, .. } | Request::Inspect { id, .. }) => Some(*id),
                _ => None,
            };
            let startup=match &job {Job::Startup(path)=>Some(path.clone()),_=>None};
            let recovery=match &job {Job::Recover(p)=>Some(p.clone()),_=>None};
            let is_fabric=matches!(job, Job::Fabric(..));
            let failed=|msg| match startup {
                _ if recovery.is_some()=>Action::RecoveryFailed(recovery.unwrap()),
                _ if is_fabric=>Action::Fabric(json!({"type":"fabric","error":msg}).to_string()),
                Some(path)=>Action::StartupFailed(path,msg),
                None=>Action::Failed(msg),
            };
            let event=match std::panic::catch_unwind(||perform(job)){
                Ok(Ok(Some(event)))=>event,
                Ok(Ok(None))=>continue,
                Ok(Err(msg))=>failed(msg),
                Err(_)=> {
                    let msg="Could not process this design. Try a simpler image or larger cleanup setting.";
                    if let Some(id)=id {Action::Reply(json!({"type":"error","id":id,"message":msg}).to_string())}
                    else {failed(msg.into())}
                }
            };
            if output.send_event(event).is_err(){break;}
        }
    })?;
    // Missing and unreadable files need the same recovery UI as malformed ones.
    let mut initial = std::env::args_os().nth(1).map(PathBuf::from);
    let warnings = event_loop.create_proxy();
    let start_journal = move |resume: bool| {
        let proxy = warnings.clone();
        let root = local_root().ok()?.join("Recovery");
        recovery::Journal::start(&root,resume,move||{
            let _=proxy.send_event(Action::Reply(json!({"type":"recoveryWarning","message":"Couldn’t update recovery. Save a .loom project to keep your work."}).to_string()));
        }).ok()
    };
    let mut journal = start_journal(initial.is_none());
    let mut resume = journal.as_mut().and_then(|j| j.restore.take());
    let mut recovery_warning_sent = false;
    let mut retry: Option<PathBuf> = None;
    let mut current: Option<Arc<Document>> = None;
    let mut fabric_mode = false;
    let mut dirty = false;
    let mut busy = false;
    event_loop.run(move |event, _, flow| {
        *flow = ControlFlow::Wait;
        // The window, web context and webview must outlive the event loop.
        let _keep = &context;
        match event {
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                if !busy && confirm(&window, dirty) {
                    if let Some(j)=&mut journal{j.finish();}
                    *flow = ControlFlow::Exit;
                }
            }
            Event::UserEvent(Action::RecoveryFailed(path))=>{
                if let Some(j)=&mut journal{j.detach();}
                journal=start_journal(false);
                MessageDialog::new().set_title("Couldn’t reopen the recovery file")
                    .set_parent(&window).set_level(MessageLevel::Warning)
                    .set_description(format!("Your last draft has been kept for manual recovery at\n{}\n\nYou can still open a saved project.",path.display())).show();
                let _=queue.send(Job::Demo);
            }
            Event::UserEvent(Action::Resumed(doc,msg))=>{
                title(&window,&doc,true);
                current=Some(doc);
                dirty=true;
                busy=false;
                send(&web,&msg);
            }
            Event::UserEvent(Action::Opened(doc, msg)) => {
                if dirty && let Some(j)=&journal{j.clear();}
                // Examples leave the startup notice in place until a real file opens.
                if !doc.demo {
                    retry = None;
                }
                title(&window, &doc, false);
                current = Some(doc);
                dirty = false;
                busy = false;
                send(&web, &msg);
            }
            Event::UserEvent(Action::Catalogue(msg) | Action::Fabric(msg)) => {
                busy = false;
                send(&web, &msg);
            }
            Event::UserEvent(Action::Stored(project, msg)) => {
                if let (Some(path), Some(doc)) = (project, &mut current) {
                    let doc = Arc::make_mut(doc);
                    doc.saved_as(&path);
                    if let Some(j)=&journal{j.clear();}
                    dirty = false;
                    title(&window, doc, dirty);
                }
                busy = false;
                send(&web, &msg);
            }
            Event::UserEvent(Action::Reply(msg)) => send(&web, &msg),
            Event::UserEvent(Action::StartupFailed(path, msg)) => {
                send(&web, &bridge::startup_error(&path, &msg));
                retry = Some(path);
                // A failed retry keeps the user's current work intact.
                busy = current.is_none();
                if busy {
                    let _ = queue.send(Job::Demo);
                }
            }
            Event::UserEvent(Action::Failed(msg)) => {
                busy = false;
                status(&web, "error", &msg);
            }
            Event::UserEvent(Action::Drop(p)) if !busy && fabric_mode => {
                busy = true;
                send(&web, r#"{"type":"fabric","loading":true}"#);
                let _ = queue.send(Job::Fabric(FabricAction::Photo, p));
            }
            Event::UserEvent(Action::Drop(p)) if !busy => {
                if !confirm(&window, dirty) {
                    return;
                }
                busy = true;
                status(&web, "busy", "Opening artwork…");
                let _ = queue.send(Job::Read(p));
            }
            Event::UserEvent(Action::Request(req)) => {
                let job = match *req {
                    Request::Close => {
                        if !busy && confirm(&window, dirty) {
                            if let Some(j)=&mut journal{j.finish();}
                    *flow = ControlFlow::Exit;
                        }
                        return;
                    }
                    Request::Reference { index } => return open_reference(index),
                    Request::Fabric {
                        action: FabricAction::Leave,
                    } => {
                        fabric_mode = false;
                        return;
                    }
                    Request::Fabric {
                        action: FabricAction::Enter,
                    } => {
                        fabric_mode = true;
                        return;
                    }
                    Request::Surface{surface}=>{
                        let _ = queue.send(Job::Canvas(surface));
                        return;
                    }
                    Request::Draft{settings}=>{
                        if dirty&&let Some(doc)=&current{
                            if let Some(j)=&journal{j.record(doc.clone(),settings);}
                            else if !recovery_warning_sent{
                                recovery_warning_sent=true;
                                status(&web,"recoveryWarning","Recovery unavailable. Save a .loom project to keep your work.");
                            }
                        }
                        return;
                    }
                    Request::Dirty { value } => {
                        if !value && dirty && let Some(j)=&journal{j.clear();}
                        if value != dirty
                            && let Some(doc) = &current
                        {
                            title(&window, doc, value);
                        }
                        dirty = value;
                        return;
                    }
                    req @ (Request::Slice { .. } | Request::Inspect { .. }) => {
                        if let Some(doc) = &current {
                            let latest = if matches!(req, Request::Inspect { .. }) {
                                &inspect_generation
                            } else {
                                &slice_generation
                            };
                            let generation = latest.fetch_add(1, Ordering::AcqRel) + 1;
                            let _ = queue.send(Job::Preview(
                                doc.clone(),
                                latest.clone(),
                                generation,
                                req,
                            ));
                        }
                        return;
                    }
                    _ if busy => return,
                    Request::Fabric { action } => {
                        let Some(doc) = &current else {
                            return;
                        };
                        let choice = match &action {
                            FabricAction::Save { .. } => choose_output(
                                &window,
                                format!("{} - mockup.png", doc.stem()),
                                "Save fabric mockup",
                                "png",
                            ),
                            _ => Ok(FileDialog::new()
                                .set_parent(&window)
                                .set_title("Choose a photo of your garment or fabric")
                                .add_filter("Photos", FORMATS)
                                .pick_file()),
                        };
                        match choice {
                            Ok(Some(path)) => {
                                busy = true;
                                let _ = queue.send(Job::Fabric(action, path));
                            }
                            Ok(None) => send(&web, r#"{"type":"fabric"}"#),
                            Err(error) => {
                                send(&web, &json!({"type":"fabric","error":error}).to_string())
                            }
                        }
                        return;
                    }
                    Request::Ready => {
                        send(&web, &bridge::init_with_canvas(catalogue().ok().as_ref()));
                        if let Some(path)=resume.take(){Job::Recover(path)}else{initial.take().map_or(Job::Demo, Job::Startup)}
                    }
                    Request::Retry => {
                        let Some(path) = retry.clone() else {
                            status(&web, "cancel", "");
                            return;
                        };
                        if !confirm(&window, dirty) {
                            status(&web, "cancel", "");
                            return;
                        }
                        Job::Startup(path)
                    }
                    Request::Catalogue { command } => {
                        if matches!(command, Command::Thumbs { .. }) {
                            let _ = queue.send(Job::Catalogue(None, command, vec![]));
                            return;
                        }
                        if matches!(command, Command::Open { .. }) && !confirm(&window, dirty) {
                            status(&web, "cancel", "");
                            return;
                        }
                        let paths = if matches!(command, Command::Import) {
                            let Some(paths) = FileDialog::new()
                                .set_parent(&window)
                                .set_title("Import projects or restore a catalogue backup")
                                .add_filter("Projects and backups", &["loom", "loombook"])
                                .pick_files()
                            else {
                                status(&web, "cancel", "");
                                return;
                            };
                            paths
                        } else if matches!(command, Command::Backup { .. }) {
                            match choose_output(
                                &window,
                                "LaGnome Designs.loombook".into(),
                                "Back up catalogue",
                                "loombook",
                            ) {
                                Ok(Some(path)) => vec![path],
                                Ok(None) => {
                                    status(&web, "cancel", "");
                                    return;
                                }
                                Err(msg) => {
                                    status(&web, "error", &msg);
                                    return;
                                }
                            }
                        } else {
                            vec![]
                        };
                        Job::Catalogue(current.clone(), command, paths)
                    }
                    Request::Open => {
                        let Some(p) = FileDialog::new()
                            .set_parent(&window)
                            .set_title("Open artwork or LaGnome project")
                            .add_filter("Images & projects", &[FORMATS, &["loom"]].concat())
                            .add_filter("LaGnome project", &["loom"])
                            .add_filter("Artwork", FORMATS)
                            .pick_file()
                        else {
                            status(&web, "cancel", "");
                            return;
                        };
                        if !confirm(&window, dirty) {
                            return;
                        }
                        Job::Read(p)
                    }
                    Request::Sampler => {
                        if !confirm(&window, dirty) {
                            return;
                        }
                        Job::Sampler
                    }
                    Request::Mascot => {
                        if !confirm(&window, dirty) {
                            return;
                        }
                        Job::Mascot
                    }
                    Request::Demo => {
                        if !confirm(&window, dirty) {
                            return;
                        }
                        Job::Demo
                    }
                    req => {
                        let Some(doc) = &current else {
                            return;
                        };
                        let (name, title, ext) = match &req {
                            Request::Save { .. } => {
                                (doc.save_name(), "Save LaGnome project", "loom")
                            }
                            Request::Export { .. } => {
                                (doc.machine_name(), "Export Janome embroidery", "JEF")
                            }
                            Request::Sheet { .. } => (
                                format!("{} - run sheet.html", doc.stem()),
                                "Save printable run sheet",
                                "html",
                            ),
                            Request::Svg { .. } => (
                                format!("{} - trace.svg", doc.stem()),
                                "Save traced vector",
                                "svg",
                            ),
                            _ => return,
                        };
                        let p = match choose_output(&window, name, title, ext) {
                            Ok(Some(path)) => path,
                            Ok(None) => {
                                status(&web, "cancel", "");
                                return;
                            }
                            Err(msg) => {
                                status(&web, "error", &msg);
                                return;
                            }
                        };
                        Job::Write(doc.clone(), p, req)
                    }
                };
                busy = true;
                let label = match &job {
                    Job::Catalogue(..) => "Updating catalogue…",
                    Job::Startup(_) | Job::Recover(_) | Job::Read(_) | Job::Demo | Job::Mascot | Job::Sampler => {
                        "Opening artwork…"
                    }
                    Job::Write(_, _, Request::Export { .. }) => "Checking and writing stitches…",
                    Job::Write(_, _, Request::Sheet { .. }) => "Preparing run sheet…",
                    _ => "Saving…",
                };
                status(&web, "busy", label);
                let _ = queue.send(job);
            }
            _ => {}
        }
    })
}
