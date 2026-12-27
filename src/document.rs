//! Image and project interchange. No path in an opened file is trusted as an input path.
use crate::model::Settings;
use base64::{Engine as _, engine::general_purpose::STANDARD as B64};
use image::{DynamicImage, ImageDecoder, ImageFormat, ImageReader, RgbaImage};
use resvg::{tiny_skia, usvg};
use serde::{Deserialize, Serialize};
use std::{
    fs::File,
    io::{Cursor, Read, Write},
    path::Path,
};

pub const FORMATS: &[&str] = &[
    "png", "jpg", "jpeg", "jpe", "jfif", "bmp", "gif", "tif", "tiff", "webp", "avif", "heic",
    "heif", "svg", "ico", "tga", "pbm", "pgm", "ppm", "pnm", "pam", "qoi", "dds", "hdr", "exr",
    "ff",
];
pub(crate) const MAX_FILE: u64 = 96 * 1024 * 1024;
const MAX_PIXELS: u64 = 60_000_000;
const WORKING_EDGE: u32 = 2400;
const DEMO: &[u8] = include_bytes!("../assets/Luna moth.svg");

#[derive(Serialize, Deserialize)]
struct Project {
    format: String,
    version: u16,
    name: String,
    settings: Settings,
    png: String,
}

#[derive(Clone)]
pub struct Document {
    /// Original artwork name, stored inside the project.
    pub name: String,
    /// Current filename from the native open or save path, never from project data.
    pub project: Option<String>,
    pub image: RgbaImage,
    pub settings: Settings,
    pub demo: bool,
}

impl Document {
    pub fn sampler() -> Result<Self, String> {
        let image = render_svg(include_bytes!("../assets/Pattern sampler.svg"), 1120)?;
        let zones = crate::model::FILL_PATTERNS
            .iter()
            .enumerate()
            .map(|(region, &pattern)| crate::model::Zone {
                source: 0,
                region,
                mode: "both".into(),
                pattern: pattern.into(),
                scale: 100,
                spacing: 0.72,
                length: 2.6,
                angle: if region == 2 { 45. } else { 0. },
                underlay: false,
                overrides: None,
            })
            .collect();
        Ok(Self {
            name: "Pattern sampler.svg".into(),
            project: None,
            image,
            settings: Settings {
                width: 112.,
                colors: 1,
                precise_trace: true,
                adaptive_trace: true,
                zones,
                ..Default::default()
            },
            demo: true,
        })
    }

    pub fn mascot() -> Result<Self, String> {
        let image = decode(include_bytes!("../assets/LaGnome.png"), "png")?;
        Ok(Self {
            name: "LaGnome.png".into(),
            project: None,
            image,
            settings: Settings {
                width: 98.,
                colors: 8,
                ..Default::default()
            },
            demo: true,
        })
    }

    pub fn sample() -> Result<Self, String> {
        Ok(Self {
            name: "Luna moth.svg".into(),
            project: None,
            image: render_svg(DEMO, 1620)?,
            settings: Settings::default(),
            demo: true,
        })
    }

    pub fn open(path: &Path) -> Result<Self, String> {
        // Opening a named pipe can block before we get a chance to check the file.
        if path.metadata().is_ok_and(|meta| !meta.is_file()) {
            return Err("Choose an image or project file.".into());
        }
        let file = File::open(path).map_err(|e| format!("Cannot open the selected file. {e}"))?;
        let meta = file.metadata().map_err(|e| e.to_string())?;
        if !meta.is_file() || meta.len() > MAX_FILE {
            return Err("Choose an image or project up to 96 MB.".into());
        }
        let mut bytes = Vec::new();
        file.take(MAX_FILE + 1)
            .read_to_end(&mut bytes)
            .map_err(|e| e.to_string())?;
        if bytes.len() as u64 > MAX_FILE {
            return Err("File too large. Maximum 96 MB.".into());
        }
        let ext = path
            .extension()
            .unwrap_or_default()
            .to_string_lossy()
            .to_lowercase();
        if ext == "loom" {
            return Self::from_project_bytes(&bytes, filename(path));
        }
        let image = decode(&bytes, &ext)?;
        let ratio = image.width() as f64 / image.height() as f64;
        let width = (106. * ratio).min(110.);
        let background = crate::digitize::recommend_background(&image);
        let colors = crate::digitize::suggested_colors(&image, background);
        Ok(Self {
            name: filename(path),
            project: None,
            image,
            settings: Settings {
                precise_trace: true,
                adaptive_trace: true,
                background,
                colors,
                width: (width * 10.).floor() / 10.,
                ..Default::default()
            },
            demo: false,
        })
    }

    pub(crate) fn from_project_bytes(bytes: &[u8], project_name: String) -> Result<Self, String> {
        if bytes.len() as u64 > MAX_FILE {
            return Err("File too large. Maximum 96 MB.".into());
        }
        let mut p: Project =
            serde_json::from_slice(bytes).map_err(|_| "This is not a readable LaGnome project.")?;
        if p.format != "LaGnome"
            || !matches!(p.version, 1..=4)
            || (p.version < 4 && p.settings.needs_v4())
        {
            return Err(
                "Unsupported project version. Open it with the version that created it.".into(),
            );
        }
        // Version 1 placed pause pins on the unsmoothed needle path.
        if p.version == 1 {
            p.settings.smoothing = 0;
        }
        let raw = B64
            .decode(&p.png)
            .map_err(|_| "The embedded artwork is damaged.")?;
        if !raw.starts_with(b"\x89PNG\r\n\x1a\n") {
            return Err("Missing project artwork.".into());
        }
        let image = decode(&raw, "png")?;
        crate::studio::check_settings(&p.settings)?;
        let name = p
            .name
            .rsplit(['/', '\\'])
            .next()
            .unwrap_or("Design")
            .chars()
            .filter(|c| !c.is_control())
            .take(255)
            .collect();
        Ok(Self {
            name,
            project: Some(project_name),
            image,
            settings: p.settings,
            demo: false,
        })
    }

    pub fn preview_url(&self) -> Result<String, String> {
        let small;
        let image = if self.image.width().max(self.image.height()) > 1280 {
            small = image::imageops::thumbnail(
                &self.image,
                1280.min(
                    (self.image.width() as f64 * 1280. / self.image.height() as f64).round() as u32,
                )
                .max(1),
                1280.min(
                    (self.image.height() as f64 * 1280. / self.image.width() as f64).round() as u32,
                )
                .max(1),
            );
            &small
        } else {
            &self.image
        };
        Ok(format!("data:image/png;base64,{}", png_string(image)?))
    }

    pub fn save_project(&self, settings: &Settings, path: &Path) -> Result<(), String> {
        save(path, &self.project_bytes(settings)?)
    }

    pub(crate) fn project_bytes(&self, settings: &Settings) -> Result<Vec<u8>, String> {
        crate::studio::check_settings(settings)?;
        let p = Project {
            format: "LaGnome".into(),
            // Older clients must not silently sew a differently indexed image
            // or drop a local color decision. Untouched legacy jobs stay portable.
            version: if settings.needs_v4() {
                4
            } else if settings.precise_trace
                || !settings.area_threads.is_empty()
                || !settings.keep_background.is_empty()
                || settings.cleanup > 3.0
                || settings.black_outline
                || !settings.outline_areas.is_empty()
            {
                3
            } else {
                2
            },
            name: self.name.clone(),
            settings: settings.clone(),
            png: png_string(&self.image)?,
        };
        let bytes = serde_json::to_vec(&p).map_err(|e| e.to_string())?;
        if bytes.len() as u64 > MAX_FILE {
            return Err("The project exceeds the 96 MB reopen limit.".into());
        }
        Ok(bytes)
    }

    pub fn display_name(&self) -> &str {
        self.project.as_deref().unwrap_or(&self.name)
    }

    /// Adopt a new filename only once the write has completed successfully.
    pub fn saved_as(&mut self, path: &Path) {
        self.project = Some(filename(path));
        self.demo = false;
    }

    pub fn save_name(&self) -> String {
        self.project
            .clone()
            .unwrap_or_else(|| format!("{}.loom", self.stem()))
    }

    pub fn stem(&self) -> String {
        let stem = Path::new(self.display_name())
            .file_stem()
            .unwrap_or_default()
            .to_string_lossy();
        if self.project.is_some() {
            return stem.into_owned();
        }
        let stem = stem
            .chars()
            .filter(|c| c.is_alphanumeric() || matches!(c, '-' | '_' | ' '))
            .take(80)
            .collect::<String>();
        if stem.trim().is_empty() {
            "Design".into()
        } else {
            stem.trim().into()
        }
    }

    pub fn machine_name(&self) -> String {
        let stem = self
            .stem()
            .chars()
            .filter(char::is_ascii_alphanumeric)
            .take(8)
            .collect::<String>()
            .to_ascii_uppercase();
        if stem.is_empty()
            || ["CON", "PRN", "AUX", "NUL"].contains(&stem.as_str())
            || stem.starts_with("COM")
            || stem.starts_with("LPT")
        {
            "DESIGN.JEF".into()
        } else {
            format!("{stem}.JEF")
        }
    }
}

pub(crate) fn filename(path: &Path) -> String {
    path.file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}

/// A failed encode or partial write must not truncate an existing design.
pub fn save(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let dir = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let mut tmp = tempfile::Builder::new()
        .prefix(".lagnome-")
        .tempfile_in(dir)
        .map_err(|e| format!("Cannot write to that folder. {e}"))?;
    tmp.write_all(bytes)
        .and_then(|_| tmp.as_file().sync_all())
        .map_err(|e| format!("Could not finish writing. {e}"))?;
    tmp.persist(path)
        .map_err(|e| format!("Could not save this file. {e}"))?;
    Ok(())
}

pub fn png_string(image: &RgbaImage) -> Result<String, String> {
    let mut png = Cursor::new(Vec::new());
    image
        .write_to(&mut png, ImageFormat::Png)
        .map_err(|e| e.to_string())?;
    Ok(B64.encode(png.into_inner()))
}

pub fn render_svg(bytes: &[u8], edge: u32) -> Result<RgbaImage, String> {
    // Resolve only embedded assets. Avoid loading the system font database for path-only designs.
    let fonts;
    let mut resolvers = usvg::Resolvers::default();
    resolvers.image_href.resolve_string = Box::new(|_, _, _| None);
    if bytes.windows(5).any(|s| s == b"<text") {
        fonts = usvg::FontdbResolver::system();
        resolvers.font = &fonts;
    }
    let opts = usvg::Options {
        max_depth: 128,
        ..Default::default()
    };
    let tree = usvg::Tree::from_data(bytes, &opts, &resolvers)
        .map_err(|e| format!("Cannot read this SVG. {e}"))?;
    let size = tree.size();
    let scale = edge as f32 / size.width().max(size.height());
    let width = (size.width() * scale).round() as u32;
    let height = (size.height() * scale).round() as u32;
    let mut pix = tiny_skia::Pixmap::new(width, height).ok_or("Invalid SVG dimensions.")?;
    resvg::render(
        &tree,
        // Match both rounded edges so an opaque canvas has no translucent last row.
        tiny_skia::Transform::from_scale(
            width as f32 / size.width(),
            height as f32 / size.height(),
        ),
        &mut pix.as_mut(),
    );
    let mut rgba = pix.take();
    for p in rgba.as_chunks_mut::<4>().0 {
        let a = u32::from(p[3]);
        if a > 0 && a < 255 {
            for ch in &mut p[..3] {
                *ch = ((u32::from(*ch) * 255 + a / 2) / a).min(255) as u8;
            }
        }
    }
    RgbaImage::from_raw(width, height, rgba).ok_or("Invalid vector image.".into())
}

// Some ICO containers embed RGB PNGs that the general ICO reader only
// accepts in RGBA form. Prefer the largest self-contained PNG frame.
fn icon_frame(bytes: &[u8]) -> Option<&[u8]> {
    if !bytes.starts_with(&[0, 0, 1, 0]) {
        return None;
    }
    let n = u16::from_le_bytes(bytes.get(4..6)?.try_into().ok()?) as usize;
    bytes
        .get(6..6 + n * 16)?
        .as_chunks::<16>()
        .0
        .iter()
        .filter_map(|record| {
            let len = u32::from_le_bytes(record[8..12].try_into().ok()?) as usize;
            let off = u32::from_le_bytes(record[12..16].try_into().ok()?) as usize;
            let data = bytes.get(off..off.checked_add(len)?)?;
            if !data.starts_with(b"\x89PNG\r\n\x1a\n") {
                return None;
            }
            let size = |n: u8| if n == 0 { 256 } else { u32::from(n) };
            Some((size(record[0]) * size(record[1]), data))
        })
        .max_by_key(|x| x.0)
        .map(|x| x.1)
}

// Some graphics programs produce uncompressed RGB DDS surfaces. image-rs
// handles compressed DXT. Read only the first base-level surface here.
fn dds_rgb(bytes: &[u8]) -> Result<RgbaImage, String> {
    let dword = |i: usize| u32::from_le_bytes(bytes[i..i + 4].try_into().unwrap());
    let (w, h) = (dword(16), dword(12));
    let bits = dword(88);
    if dword(4) != 124
        || !matches!(bits, 24 | 32)
        || w == 0
        || h == 0
        || w > 30000
        || h > 30000
        || w as u64 * h as u64 > MAX_PIXELS
    {
        return Err("Unsupported DDS surface or dimensions.".into());
    }
    let bpp = (bits / 8) as usize;
    let stride = if dword(8) & 8 != 0 {
        dword(20) as usize
    } else {
        w as usize * bpp
    };
    if stride < w as usize * bpp || bytes.len() < 128 + stride * h as usize {
        return Err("Incomplete DDS image.".into());
    }
    let mut masks = [dword(92), dword(96), dword(100), dword(104)];
    if dword(80) & 1 == 0 {
        masks[3] = 0;
    }
    if masks[..3].contains(&0)
        || masks.iter().any(|m| {
            *m != 0
                && (m.trailing_zeros() % 8 != 0
                    || *m >> m.trailing_zeros() != 255
                    || m.trailing_zeros() >= bits)
        })
    {
        return Err("Unsupported DDS channel masks.".into());
    }
    Ok(RgbaImage::from_fn(w, h, |x, y| {
        let i = 128 + stride * y as usize + x as usize * bpp;
        image::Rgba(masks.map(|m| {
            if m == 0 {
                255
            } else {
                bytes[i + m.trailing_zeros() as usize / 8]
            }
        }))
    }))
}

pub fn decode(bytes: &[u8], extension: &str) -> Result<RgbaImage, String> {
    let bytes = icon_frame(bytes).unwrap_or(bytes);
    let pixels = match extension {
        "dds" if bytes.len() >= 128 && bytes.starts_with(b"DDS ") && bytes[80] & 0x40 != 0 => {
            dds_rgb(bytes)?
        }
        "svg" => render_svg(bytes, WORKING_EDGE)?,
        "heic" | "heif" | "avif" => {
            let opts = heifer::Options::default()
                .with_max_pixels(MAX_PIXELS)
                .with_max_threads(4)
                .with_max_memory_bytes(768 * 1024 * 1024);
            let img = heifer::decode_srgb_rgba8(bytes, &opts)
                .map_err(|e| format!("Unable to decode the HEIF/AVIF photo. {e}"))?;
            RgbaImage::from_raw(img.width, img.height, img.data)
                .ok_or("Invalid HEIF dimensions.")?
        }
        _ => {
            let mut reader = ImageReader::new(Cursor::new(bytes))
                .with_guessed_format()
                .map_err(|e| e.to_string())?;
            if reader.format().is_none() {
                reader.set_format(
                    ImageFormat::from_extension(extension)
                        .ok_or("Unsupported image. Try PNG, JPEG, SVG or a .loom project.")?,
                );
            }
            let mut limits = image::Limits::default();
            limits.max_image_width = Some(30000);
            limits.max_image_height = Some(30000);
            limits.max_alloc = Some(512 * 1024 * 1024);
            reader.limits(limits);
            let mut decoder = reader
                .into_decoder()
                .map_err(|e| format!("Cannot read this image. {e}"))?;
            let (w, h) = decoder.dimensions();
            if u64::from(w) * u64::from(h) > MAX_PIXELS {
                return Err("Please downsize the image to 60 megapixels or less.".into());
            }
            let orientation = decoder.orientation().ok();
            let mut img = DynamicImage::from_decoder(decoder)
                .map_err(|e| format!("Cannot decode this image. {e}"))?;
            if let Some(o) = orientation {
                img.apply_orientation(o);
            }
            img.into_rgba8()
        }
    };
    let (w, h) = pixels.dimensions();
    if w == 0 || h == 0 || w.max(h) > w.min(h) * 100 {
        return Err("Empty image or extreme aspect ratio. Crop the artwork and try again.".into());
    }
    Ok(if w.max(h) > WORKING_EDGE {
        DynamicImage::ImageRgba8(pixels)
            .thumbnail(WORKING_EDGE, WORKING_EDGE)
            .into_rgba8()
    } else {
        pixels
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sample_project_roundtrip() {
        let doc = Document::sample().unwrap();
        assert_eq!(doc.machine_name(), "LUNAMOTH.JEF");
        assert_eq!(doc.image.dimensions(), (1620, 1200));
        assert_eq!(doc.image[(0, 0)][3], 0);
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("møth.loom");
        let mut s = doc.settings.clone();
        s.mirror = true;
        s.marks = vec![100, 240];
        doc.save_project(&s, &path).unwrap();
        let read = Document::open(&path).unwrap();
        assert_eq!(read.image, doc.image);
        assert!(read.settings.mirror);
        assert_eq!(read.settings.marks, s.marks);
        assert_eq!(read.name, doc.name);
    }
    #[test]
    fn corrupt_images_are_rejected() {
        for fmt in ["png", "svg", "heic", "avif", "webp", "jpg", "bogus"] {
            assert!(decode(b"oops", fmt).is_err());
        }
    }
}
