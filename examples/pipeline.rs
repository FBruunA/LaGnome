//! Run the same import and slice operations as the desktop with JSON Lines.
//! Pass an image/project as argument 1 (or '-' for the demo), an optional
//! output folder as argument 2, and one bridge request per line on stdin.
use lagnome::{
    bridge::{self, Request},
    catalogue::{Command, Store},
    document::Document,
};
use std::{
    io::{self, BufRead},
    path::Path,
};
fn main() -> Result<(), String> {
    let args: Vec<_> = std::env::args().collect();
    let mut doc = match args.get(1).map(|s| s.as_str()) {
        None | Some("-") => Document::sample()?,
        Some("--sampler") => Document::sampler()?,
        Some("--mascot") => Document::mascot()?,
        Some(path) => Document::open(Path::new(path))?,
    };
    let catalogue = args.get(3).map(|p| Store::new(Path::new(p)));
    println!("{}", bridge::init_with_canvas(catalogue.as_ref()));
    println!("{}", bridge::image(&doc)?);
    for line in io::stdin().lock().lines() {
        let req: Request =
            serde_json::from_str(&line.map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
        // An optional third argument keeps catalogue tests isolated from real user data.
        if let Request::Surface { surface } = req {
            let store = catalogue.as_ref().ok_or("Pass a catalogue directory.")?;
            store.save_canvas(&surface)?;
            println!("{}", serde_json::json!({"type":"canvasSaved"}));
            continue;
        }
        if let Request::Catalogue { command } = req {
            let store = catalogue.as_ref().ok_or("Pass a catalogue directory.")?;
            let reply = match command {
                Command::Open { key } => store.open(&key).and_then(|d| {
                    let reply = bridge::image(&d)?;
                    doc = d;
                    Ok(reply)
                }),
                Command::Backup { keys } => store
                    .backup(&Path::new(&args[2]).join("designs.loombook"), &keys)
                    .and_then(|n| store.list(&format!("Backed up {n}"))),
                Command::Import => {
                    let paths = std::fs::read_dir(Path::new(&args[2]).join("previous"))
                        .map_err(|e| e.to_string())?
                        .flatten()
                        .map(|f| f.path())
                        .collect::<Vec<_>>();
                    store.import(&paths)
                }
                _ => store.run(command, Some(&doc)),
            };
            println!(
                "{}",
                reply.unwrap_or_else(|message| {
                    serde_json::json!({"type":"error","message":message}).to_string()
                })
            );
            continue;
        }
        let ext = match &req {
            Request::Slice { id, settings } => {
                println!("{}", bridge::preview(&doc, *id, settings));
                continue;
            }
            Request::Inspect { id, settings } => {
                println!("{}", bridge::inspect(&doc, *id, settings));
                continue;
            }
            Request::Export { .. } => "JEF",
            Request::Sheet { .. } => "html",
            Request::Save { .. } => "loom",
            Request::Svg { .. } => "svg",
            _ => return Err("Expected slice, inspect, save, sheet, svg or export.".into()),
        };
        let dir = args.get(2).ok_or("Missing destination folder.")?;
        let path = Path::new(dir).join(format!("design.{ext}"));
        if path.exists() {
            return Err(format!("{} already exists.", path.display()));
        }
        let receipt = bridge::write(&doc, &req, &path)?;
        if let Some(store) = &catalogue
            && let Request::Save { settings } | Request::Export { settings } = &req
        {
            store.capture(&doc, settings, &doc.save_name())?;
        }
        println!("{receipt}");
    }
    Ok(())
}
