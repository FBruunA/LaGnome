use super::Card;
use crate::{document::Document, jef, model::Plan};
use resvg::tiny_skia::{Paint, PathBuilder, Pixmap, Stroke, Transform};

pub(super) fn artwork(doc: &Document) -> Vec<u8> {
    let edge = doc.image.width().max(doc.image.height()) as f32;
    let dim = |n: u32| ((n as f32 * (192. / edge).min(1.)).round() as u32).max(1);
    let image =
        image::imageops::thumbnail(&doc.image, dim(doc.image.width()), dim(doc.image.height()));
    let mut buffer = std::io::Cursor::new(Vec::new());
    let _ = image.write_to(&mut buffer, image::ImageFormat::Png);
    buffer.into_inner()
}

pub(super) fn stitches(plan: &Plan, card: &mut Card) -> Option<Vec<u8>> {
    let mut min = [i32::MAX; 2];
    let mut max = [i32::MIN; 2];
    for p in plan
        .blocks
        .iter()
        .flat_map(|b| &b.stitches)
        .filter(|p| !p.jump)
    {
        card.stitches += 1;
        min = [min[0].min(p.x), min[1].min(p.y)];
        max = [max[0].max(p.x), max[1].max(p.y)];
    }
    if card.stitches == 0 {
        return None;
    }
    let w = (max[0] - min[0]) as f32;
    let h = (max[1] - min[1]) as f32;
    card.size = [w as f64 / 10., h as f64 / 10.];
    let scale = (250. / w.max(1.)).min(176. / h.max(1.));
    let mut pix = Pixmap::new(268, 194)?;
    let chart = jef::chart();
    let stroke = Stroke {
        width: (scale * 3.4).clamp(1.05, 3.),
        ..Default::default()
    };
    for block in &plan.blocks {
        let [r, g, b] = chart.iter().find(|t| t.id == block.thread)?.rgb;
        if !card.threads.contains(&block.thread) {
            card.threads.push(block.thread);
        }
        let mut paint = Paint::default();
        paint.set_color_rgba8(r, g, b, 255);
        let mut path = PathBuilder::new();
        for (i, p) in block.stitches.iter().enumerate() {
            let x = 134. + ((p.x - min[0]) as f32 - w / 2.) * scale;
            let y = 97. + ((p.y - min[1]) as f32 - h / 2.) * scale;
            if p.jump || i == 0 {
                path.move_to(x, y);
            } else {
                path.line_to(x, y);
            }
        }
        if let Some(path) = path.finish() {
            pix.stroke_path(&path, &paint, &stroke, Transform::identity(), None);
        }
    }
    pix.encode_png().ok()
}
