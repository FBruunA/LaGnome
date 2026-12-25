//! Run the same import and slice operations as the desktop with JSON Lines.
//! Pass an image/project as argument 1 (or '-' for the demo), an optional
//! output folder as argument 2, and one bridge request per line on stdin.
use lagnome::{
    bridge::{self, Request},
    document::Document,
};
use std::{
    io::{self, BufRead},
    path::Path,
};
fn main() -> Result<(), String> {
    let args: Vec<_> = std::env::args().collect();
    let doc = match args.get(1).map(|s| s.as_str()) {
        None | Some("-") => Document::sample()?,
        Some("--sampler") => Document::sampler()?,
        Some("--mascot") => Document::mascot()?,
        Some(path) => Document::open(Path::new(path))?,
    };
    println!("{}", bridge::init());
    println!("{}", bridge::image(&doc)?);
    for line in io::stdin().lock().lines() {
        let req: Request =
            serde_json::from_str(&line.map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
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
            Request::Save { .. } => "loom",
            Request::Svg { .. } => "svg",
            _ => return Err("Expected slice, inspect, save, svg or export.".into()),
        };
        let dir = args.get(2).ok_or("Missing destination folder.")?;
        let path = Path::new(dir).join(format!("design.{ext}"));
        if path.exists() {
            return Err(format!("{} already exists.", path.display()));
        }
        println!("{}", bridge::write(&doc, &req, &path)?);
    }
    Ok(())
}
