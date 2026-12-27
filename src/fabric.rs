//! Optional fabric mockups are separate from projects, previews and exports.
//! Photos and mockups travel only through native pickers, never the catalogue.
use crate::document::{self, Document};
use base64::{Engine as _, engine::general_purpose::STANDARD as B64};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::path::Path;

/// A preview preference on this device. Restrict decoded values before passing
/// them to the editor. This is separate from the machine settings and photos.
#[derive(Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Surface {
    kind: Material,
    rgb: [u8; 3],
}

#[derive(Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
enum Material {
    Plain,
    Cotton,
    Linen,
    Denim,
    Knit,
    Towel,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "source", rename_all = "lowercase")]
pub enum Action {
    Enter,
    Leave,
    Photo,
    Camera,
    Save { png: String },
}

const EDGE: u32 = 1920;
const INVALID: &str = "Couldn’t read this mockup. Try choosing the photo again.";
const TOO_BIG: &str = "Try a smaller fabric photo. Mockups are limited to 1920 pixels per side.";

/// Read through the same bounded, orientation-aware image decoder as the editor.
/// Re-encoding the pixels keeps location metadata out of the webview and final PNG.
pub fn photo(path: &Path) -> Result<String, String> {
    if path
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("loom"))
    {
        return Err("Choose a photo of your garment or fabric.".into());
    }
    let original = Document::open(path)?.image;
    let scaled;
    let image = if original.width().max(original.height()) > EDGE {
        scaled = image::DynamicImage::ImageRgba8(original)
            .thumbnail(EDGE, EDGE)
            .into_rgba8();
        &scaled
    } else {
        &original
    };
    if image.width().min(image.height()) < 64 {
        return Err("Pick a larger fabric photo, at least 64 pixels on each side.".into());
    }
    let url = format!("data:image/png;base64,{}", document::png_string(image)?);
    Ok(json!({"type":"fabric","url":url}).to_string())
}

pub fn save(path: &Path, png: &str) -> Result<String, String> {
    if png.len() > 28 * 1024 * 1024 {
        return Err(TOO_BIG.into());
    }
    let data = B64.decode(png).map_err(|_| INVALID)?;
    if data.len() < 24 || !data.starts_with(b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR") {
        return Err(INVALID.into());
    }
    let dimension = |i| u32::from_be_bytes(data[i..i + 4].try_into().unwrap());
    if dimension(16).max(dimension(20)) > EDGE {
        return Err(TOO_BIG.into());
    }
    let pixels = document::decode(&data, "png").map_err(|_| INVALID)?;
    let mut out = std::io::Cursor::new(Vec::new());
    pixels
        .write_to(&mut out, image::ImageFormat::Png)
        .map_err(|_| INVALID)?;
    document::save(path, &out.into_inner())?;
    Ok(json!({"type":"fabric","message":"Mockup saved as a PNG."}).to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;
    use std::fs;

    #[test]
    fn photo_conversion_is_bounded_and_mockup_writes_only_pixels() {
        let folder = tempfile::tempdir().unwrap();
        let input = folder.path().join("shirt.png");
        let img = image::RgbaImage::from_pixel(2200, 640, image::Rgba([36, 66, 33, 255]));
        img.save(&input).unwrap();
        let reply: Value = serde_json::from_str(&photo(&input).unwrap()).unwrap();
        let url = reply["url"].as_str().unwrap();
        let raw = url.strip_prefix("data:image/png;base64,").unwrap();
        let bytes = B64.decode(raw).unwrap();
        let decoded = image::load_from_memory(&bytes).unwrap();
        assert_eq!(decoded.width(), EDGE);
        assert!(decoded.height() > 500);
        let mut annotated = bytes;
        annotated.extend_from_slice(b"private-metadata");
        let output = folder.path().join("mockup.png");
        save(&output, &B64.encode(annotated)).unwrap();
        let result = fs::read(output).unwrap();
        assert!(!result.windows(16).any(|w| w == b"private-metadata"));
        assert_eq!(
            decoded.to_rgba8(),
            image::load_from_memory(&result).unwrap().to_rgba8()
        );
        assert_eq!(image::open(input).unwrap().to_rgba8(), img);
    }
    #[test]
    fn invalid_mockups_do_not_replace_existing_files() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("result.png");
        fs::write(&path, b"existing").unwrap();
        for v in [
            String::new(),
            "@valid?".into(),
            B64.encode(b"<?xml"),
            B64.encode(b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR\xff\xff\xff\xff\xff\xff\xff\xff"),
        ] {
            assert!(save(&path, &v).is_err());
            assert_eq!(fs::read(&path).unwrap(), b"existing");
        }
        let tiny = folder.path().join("tiny.png");
        image::RgbaImage::new(8, 8).save(&tiny).unwrap();
        assert!(photo(&tiny).is_err());
        assert!(photo(&tiny.with_extension("loom")).is_err());
    }
}
