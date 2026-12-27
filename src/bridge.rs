//! Typed request boundary shared by the desktop and integration tests.
//! No path supplied by web content is used for reading or writing files.
use crate::{
    digitize,
    document::{self, Document},
    jef,
    model::{Settings, Shape},
    studio,
};
use serde::Deserialize;
use serde_json::json;
use std::{fmt::Write, path::Path};

#[derive(Deserialize, Debug)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum Request {
    Ready,
    Surface {
        surface: crate::fabric::Surface,
    },
    Catalogue {
        #[serde(flatten)]
        command: crate::catalogue::Command,
    },
    Fabric {
        #[serde(flatten)]
        action: crate::fabric::Action,
    },
    Open,
    Retry,
    Demo,
    Mascot,
    Sampler,
    Slice {
        id: u64,
        settings: Settings,
    },
    Inspect {
        id: u64,
        settings: Settings,
    },
    Dirty {
        value: bool,
    },
    Draft {
        settings: Box<Settings>,
    },
    Save {
        settings: Settings,
    },
    Export {
        settings: Settings,
    },
    Sheet {
        settings: Settings,
    },
    Svg {
        settings: Settings,
    },
    Close,
    Reference {
        index: usize,
    },
}
pub fn init() -> String {
    init_with_canvas(None)
}

pub fn init_with_canvas(store: Option<&crate::catalogue::Store>) -> String {
    json!({"type":"init","chart":jef::chart(),"defaults":Settings::default(),
           "rememberCanvas":store.is_some(), "canvas":store.and_then(|s|s.canvas())})
    .to_string()
}

pub fn image(doc: &Document) -> Result<String, String> {
    image_with_status(doc, false)
}
pub fn image_with_status(doc: &Document, recovered: bool) -> Result<String, String> {
    Ok(json!({
        "recovered":recovered,
        "type": "image",
        "name": doc.name,
        "project": doc.project,
        "width": doc.image.width(),
        "height": doc.image.height(),
        "url": doc.preview_url()?,
        "settings": doc.settings,
        "demo": doc.demo
    })
    .to_string())
}

pub fn startup_error(path: &Path, reason: &str) -> String {
    let filename = document::filename(path);
    json!({
        "type": "error",
        "filename": filename,
        "message": format!("Could not open “{filename}”. {reason}"),
        "fallback": true
    })
    .to_string()
}

/// Preview a cleanup candidate without making stitches or changing the
/// current design. Even a candidate without any sewing areas can be reviewed.
pub fn inspect(doc: &Document, id: u64, s: &Settings) -> String {
    match digitize::trace_with_palette(&doc.image, s) {
        Ok((shapes, palette)) => {
            json!({"type":"inspection","id":id,"shapes":shapes,"palette":palette}).to_string()
        }
        Err(message) => json!({"type":"error","id":id,"message":message}).to_string(),
    }
}

pub fn preview(doc: &Document, id: u64, s: &Settings) -> String {
    match studio::preview(&doc.image, s) {
        Ok((plan, palette, shapes)) => {
            let invalid = jef::validate(&plan, s.hoop).err();
            json!({"type":"plan","id":id,"plan":plan,"palette":palette,"invalid":invalid,"shapes":shapes}).to_string()
        }
        Err(message) => {
            // A fully skipped design still needs its palette and traced
            // shapes on first open, so the user can restore any region.
            let (shapes, palette) = if !s.exclude.is_empty()
                || !s.order.is_empty()
                || (s.precise_trace && s.background)
            {
                digitize::trace_with_palette(&doc.image, s).ok().unzip()
            } else {
                (None, None)
            };
            json!({"type":"error","id":id,"message":message,"shapes":shapes,"palette":palette})
                .to_string()
        }
    }
}

pub fn write(doc: &Document, req: &Request, path: &Path) -> Result<String, String> {
    let name = document::filename(path);
    let (message, saved) = match req {
        Request::Save { settings } => {
            doc.save_project(settings, path)?;
            (format!("Project saved · {name}"), true)
        }
        Request::Export { settings } => {
            let data = studio::export(&doc.image, settings)?;
            document::save(path, &data)?;
            (
                format!("Exported {name} · Copy to Embf5/MyDesign on your USB stick."),
                false,
            )
        }
        Request::Svg { settings } => {
            studio::check_settings(settings)?;
            let (shapes, outline) = digitize::trace_for_svg(&doc.image, settings)?;
            document::save(path, svg_artwork(&shapes, &outline)?.as_bytes())?;
            (format!("Saved vector artwork · {name}"), false)
        }
        Request::Sheet { settings } => {
            let html = crate::sheet::render(doc, settings)?;
            document::save(path, html.as_bytes())?;
            (
                "Saved run sheet · Open the HTML file in a browser to print".into(),
                false,
            )
        }
        _ => return Err("Unknown export type.".into()),
    };
    Ok(json!({
        "type": "success",
        "message": message,
        "saved": saved,
        "project": saved.then_some(name)
    })
    .to_string())
}

/// Millimeter geometry with separate islands, including interior rings. Reusable in
/// vector editors. The cropped viewBox has no travel lines or stitches.
pub fn svg(shapes: &[Shape]) -> Result<String, String> {
    svg_artwork(shapes, &[])
}

pub(crate) fn svg_artwork(shapes: &[Shape], outline: &[Vec<[f64; 2]>]) -> Result<String, String> {
    let mut min = [f64::INFINITY; 2];
    let mut max = [f64::NEG_INFINITY; 2];
    let chart = jef::chart();
    let mut body = String::new();
    for shape in shapes.iter().filter(|s| !s.excluded) {
        let [r, g, b] = chart
            .iter()
            .find(|t| t.id == shape.thread)
            .ok_or("Unknown thread color.")?
            .rgb;
        write!(
            &mut body,
            "  <path id=\"color-{}-region-{}\" fill=\"#{r:02x}{g:02x}{b:02x}\" d=\"",
            shape.source + 1,
            shape.region + 1
        )
        .unwrap();
        for path in &shape.paths {
            for (i, p) in path.iter().enumerate() {
                for j in 0..2 {
                    min[j] = min[j].min(p[j]);
                    max[j] = max[j].max(p[j]);
                }
                write!(
                    &mut body,
                    "{}{:.3} {:.3}",
                    if i == 0 { 'M' } else { 'L' },
                    p[0],
                    p[1]
                )
                .unwrap();
            }
            body.push('Z');
        }
        body.push_str("\"/>\n");
    }
    if !outline.is_empty() {
        body.push_str(r##"  <path id="black-outline" fill="none" stroke="#000000" stroke-width="0.3" stroke-linejoin="round" d=""##);
        for ring in outline {
            for (i, &[x, y]) in ring.iter().enumerate() {
                min[0] = min[0].min(x - 0.15);
                min[1] = min[1].min(y - 0.15);
                max[0] = max[0].max(x + 0.15);
                max[1] = max[1].max(y + 0.15);
                write!(&mut body, "{}{x:.3} {y:.3}", if i == 0 { 'M' } else { 'L' }).unwrap();
            }
            body.push('Z');
        }
        body.push_str("\"/>\n");
    }
    let (w, h) = (max[0] - min[0], max[1] - min[1]);
    if w <= 0. || h <= 0. {
        return Err("No visible areas. Restore at least one traced region.".into());
    }
    Ok(format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w:.3}mm\" height=\"{h:.3}mm\" viewBox=\"{:.3} {:.3} {w:.3} {h:.3}\" fill-rule=\"evenodd\">\n{body}</svg>\n",
        min[0], min[1]
    ))
}
