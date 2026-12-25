//! Image-space palette detection. The same artwork, color budget and background
//! choice always yield the same source indices, even after changing hoop or size.
use super::*;
use std::collections::VecDeque;

pub(super) struct Indexed {
    pub w: usize,
    pub h: usize,
    pub pixels: Vec<u8>,
    pub palette: Vec<u8>,
}

type Lab = [f64; 3];

/// OKLab on linearized sRGB. Distances are used for both clustering and thread
/// matches, so hue changes are treated consistently across the two steps.
fn lab([r, g, b]: [u8; 3]) -> Lab {
    fn linear(x: u8) -> f64 {
        let v = x as f64 / 255.;
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    }
    let (r, g, b) = (linear(r), linear(g), linear(b));
    let l = (0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b).cbrt();
    let m = (0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b).cbrt();
    let s = (0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b).cbrt();
    [
        0.2104542553 * l + 0.793617785 * m - 0.0040720468 * s,
        1.9779984951 * l - 2.428592205 * m + 0.4505937099 * s,
        0.0259040371 * l + 0.7827717662 * m - 0.808675766 * s,
    ]
}

fn distance(a: Lab, b: Lab) -> f64 {
    (a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)
}

fn nearest(p: Lab, centers: &[Lab]) -> (usize, f64) {
    let mut best = (0, f64::INFINITY);
    for (i, &v) in centers.iter().enumerate() {
        let d = distance(p, v);
        if d < best.1 {
            best = (i, d);
        }
    }
    best
}

// Bound the cost of processing very large photos. Average stratified samples
// in premultiplied form so hidden RGB of transparent pixels cannot stain edges.
fn sample(image: &RgbaImage) -> (usize, usize, Vec<Option<[u8; 3]>>) {
    let (iw, ih) = (image.width() as usize, image.height() as usize);
    let scale = (1280. / iw.max(ih) as f64).min(1.);
    let w = ((iw as f64 * scale).round() as usize).max(1);
    let h = ((ih as f64 * scale).round() as usize).max(1);
    let nx = iw.div_ceil(w).min(4);
    let ny = ih.div_ceil(h).min(4);
    let mut pixels = Vec::with_capacity(w * h);
    for y in 0..h {
        for x in 0..w {
            let mut rgb = [0u32; 3];
            let mut alpha = 0u32;
            for dy in 0..ny {
                let sy = ((2 * (y * ny + dy) + 1) * ih / (2 * h * ny)) as u32;
                for dx in 0..nx {
                    let sx = ((2 * (x * nx + dx) + 1) * iw / (2 * w * nx)) as u32;
                    let p = image.get_pixel(sx, sy).0;
                    let a = p[3] as u32;
                    for k in 0..3 {
                        rgb[k] += a * p[k] as u32;
                    }
                    alpha += a;
                }
            }
            pixels.push(
                (alpha >= 128 * (nx * ny) as u32)
                    .then(|| rgb.map(|c| ((c + alpha / 2) / alpha) as u8)),
            );
        }
    }
    (w, h, pixels)
}

fn key([r, g, b]: [u8; 3]) -> usize {
    ((r as usize >> 3) << 10) | ((g as usize >> 3) << 5) | (b as usize >> 3)
}

fn edge(pixels: &[Option<[u8; 3]>], w: usize, h: usize) -> Option<([u8; 3], Vec<usize>)> {
    let mut border = vec![];
    for x in 0..w {
        border.extend([x, (h - 1) * w + x]);
    }
    for y in 1..h.saturating_sub(1) {
        border.extend([y * w, (y + 1) * w - 1]);
    }
    // A flat JPEG background can straddle eight histogram buckets at
    // once. Use a robust per-channel median for near-uniform borders.
    let mut channels: [Vec<u8>; 3] = std::array::from_fn(|_| Vec::with_capacity(border.len()));
    for rgb in border.iter().filter_map(|&i| pixels[i]) {
        for (c, v) in channels.iter_mut().zip(rgb) {
            c.push(v);
        }
    }
    if channels[0].len() * 5 >= border.len() * 4 {
        let middle = channels[0].len() / 2;
        let median = channels.map(|mut c| *c.select_nth_unstable(middle).1);
        let matching = border
            .iter()
            .filter(|&&i| pixels[i].is_some_and(|p| is_background(p, median)))
            .count();
        if matching * 5 >= border.len() * 4 {
            return Some((median, border));
        }
    }
    // A manually requested removal can also target a dominant color on
    // partially covered borders, provided that color is unambiguous.
    let mut modes = vec![0usize; 32768];
    let mut winner = None;
    let mut count = 0;
    for &i in &border {
        if let Some(rgb) = pixels[i] {
            let k = key(rgb);
            modes[k] += 1;
            if modes[k] > count {
                count = modes[k];
                winner = Some(rgb);
            }
        }
    }
    if count * 5 < border.len() {
        return None;
    }
    Some((winner?, border))
}

fn is_background(p: [u8; 3], bg: [u8; 3]) -> bool {
    (0..3)
        .map(|k| (p[k] as i32 - bg[k] as i32).pow(2))
        .sum::<i32>()
        <= 42 * 42
}

/// Suggest removal only on opaque flat-color artwork with a very consistent
/// perimeter and a distinct subject. Avoid photos even inside a white frame.
pub fn recommend_background(image: &RgbaImage) -> bool {
    if image.width() < 3 || image.height() < 3 || image.pixels().any(|p| p[3] < 255) {
        return false;
    }
    let (w, h, pixels) = sample(image);
    let Some((bg, border)) = edge(&pixels, w, h) else {
        return false;
    };
    let matching = border
        .iter()
        .filter(|&&i| pixels[i].is_some_and(|p| is_background(p, bg)))
        .count();
    if matching * 100 < border.len() * 94 {
        return false;
    }
    let mut bins = [0usize; 4096];
    let mut foreground = 0usize;
    for rgb in pixels
        .into_iter()
        .flatten()
        .filter(|&p| !is_background(p, bg))
    {
        let [r, g, b] = rgb.map(|c| c as usize >> 4);
        bins[(r << 8) | (g << 4) | b] += 1;
        foreground += 1;
    }
    if foreground == 0 || foreground * 500 < w * h || foreground * 100 > w * h * 95 {
        return false;
    }
    bins.select_nth_unstable_by(24, |a, b| b.cmp(a));
    bins[..24].iter().sum::<usize>() * 100 >= foreground * 80
}

// Flood only the border-connected background. Holes, eyes and enclosed white
// details remain intact. Transparent margins take precedence over edge color.
fn remove_background(pixels: &mut [Option<[u8; 3]>], w: usize, h: usize) {
    let Some((bg, border)) = edge(pixels, w, h) else {
        return;
    };
    let mut queue = VecDeque::from(border);
    while let Some(i) = queue.pop_front() {
        let Some(p) = pixels[i] else {
            continue;
        };
        if !is_background(p, bg) {
            continue;
        }
        pixels[i] = None;
        queue.extend(neighbors(i, w, h));
    }
}

struct Sample {
    key: usize,
    weight: f64,
    color: Lab,
    cluster: usize,
}

fn cluster(samples: &mut [Sample], n: usize) -> Vec<Lab> {
    let mut centers = vec![
        samples
            .iter()
            .max_by(|a, b| a.weight.total_cmp(&b.weight))
            .unwrap()
            .color,
    ];
    // Deterministic weighted farthest-first seeding. A new center must be
    // visually distinct, even if the user requests more colors than exist.
    let mut best = vec![f64::INFINITY; samples.len()];
    while centers.len() < n {
        let mut next = None;
        let mut score = 0.;
        let last = *centers.last().unwrap();
        for (s, d) in samples.iter().zip(&mut best) {
            *d = d.min(distance(s.color, last));
            let weighted = *d * s.weight.sqrt();
            if *d > 0.045f64.powi(2) && weighted > score {
                score = weighted;
                next = Some(s.color);
            }
        }
        if let Some(color) = next {
            centers.push(color);
        } else {
            break;
        }
    }
    for _ in 0..16 {
        let mut sums = vec![([0.; 3], 0.); centers.len()];
        let mut changed = false;
        for s in samples.iter_mut() {
            let i = nearest(s.color, &centers).0;
            changed |= s.cluster != i;
            s.cluster = i;
            let (rgb, weight) = &mut sums[i];
            for (v, c) in rgb.iter_mut().zip(s.color) {
                *v += c * s.weight;
            }
            *weight += s.weight;
        }
        for (center, (sum, weight)) in centers.iter_mut().zip(sums) {
            if weight > 0. {
                *center = sum.map(|v| v / weight);
            }
        }
        if !changed {
            break;
        }
    }
    centers
}

pub(super) fn analyze(image: &RgbaImage, settings: &Settings) -> Result<Indexed, String> {
    let (w, h, mut pixels) = sample(image);
    if settings.background {
        remove_background(&mut pixels, w, h);
    }
    let mut bins = vec![[0u32; 4]; 32768];
    for &rgb in pixels.iter().flatten() {
        let b = &mut bins[key(rgb)];
        for i in 0..3 {
            b[i] += rgb[i] as u32;
        }
        b[3] += 1;
    }
    let mut samples: Vec<_> = bins
        .into_iter()
        .enumerate()
        .filter(|(_, bin)| bin[3] > 0)
        .map(|(key, [r, g, b, count])| Sample {
            key,
            weight: count as f64,
            color: lab([r, g, b].map(|v| ((v + count / 2) / count) as u8)),
            cluster: usize::MAX,
        })
        .collect();
    if samples.is_empty() {
        return Err(
            "No visible artwork. Turn off background removal or use a less transparent image."
                .into(),
        );
    }
    let centers = cluster(&mut samples, settings.colors);
    let threads = crate::jef::chart();
    let chart: Vec<_> = threads.iter().map(|t| lab(t.rgb)).collect();
    let matched: Vec<_> = centers
        .iter()
        .map(|&p| threads[nearest(p, &chart).0].id)
        .collect();
    // Coalesce identical chart matches. Begin with the largest color fields.
    let mut weights = [0usize; 256];
    for s in &samples {
        weights[matched[s.cluster] as usize] += s.weight as usize;
    }
    let mut palette: Vec<_> = (1..=u8::MAX).filter(|&t| weights[t as usize] > 0).collect();
    palette.sort_by_key(|&t| std::cmp::Reverse(weights[t as usize]));
    let mut labels = vec![EMPTY; 32768];
    for s in samples {
        labels[s.key] = palette
            .iter()
            .position(|&id| id == matched[s.cluster])
            .unwrap() as u8;
    }
    let pixels = pixels
        .into_iter()
        .map(|p| p.map_or(EMPTY, |rgb| labels[key(rgb)]))
        .collect();
    Ok(Indexed {
        w,
        h,
        pixels,
        palette,
    })
}

/// Estimate how many flat ink colors the artwork has. Count stable patch
/// interiors, so JPEG ringing and antialiasing seldom require extra spools.
/// The full-resolution quantizer still uses every visible pixel.
pub fn suggested_colors(image: &RgbaImage, background: bool) -> usize {
    let (w, h, mut pixels) = sample(image);
    if background {
        remove_background(&mut pixels, w, h);
    }
    if w < 5 || h < 5 {
        return 5;
    }
    let mut hist = vec![[0u32; 4]; 32768];
    let mut flat = 0;
    let mut visible = 0;
    let step = (w.max(h) / 500).max(1);
    for y in (1..h - 1).step_by(step) {
        for x in (1..w - 1).step_by(step) {
            let i = y * w + x;
            let Some(rgb) = pixels[i] else { continue };
            visible += 1;
            if ![
                i - 1,
                i + 1,
                i - w,
                i + w,
                i - w - 1,
                i + w + 1,
                i - w + 1,
                i + w - 1,
            ]
            .iter()
            .all(|&j| pixels[j].is_some_and(|p| (0..3).all(|c| p[c].abs_diff(rgb[c]) <= 16)))
            {
                continue;
            }
            let bin = &mut hist[key(rgb)];
            for i in 0..3 {
                bin[i] += u32::from(rgb[i]);
            }
            bin[3] += 1;
            flat += 1;
        }
    }
    if flat < 8 || flat * 3 < visible {
        return 5;
    }
    let mut bins: Vec<_> = hist.into_iter().filter(|b| b[3] > 0).collect();
    bins.sort_unstable_by_key(|b| std::cmp::Reverse(b[3]));
    let mut centers = vec![];
    let mut represented = 0;
    for [r, g, b, n] in bins {
        let c = lab([r, g, b].map(|v| ((v + n / 2) / n) as u8));
        if nearest(c, &centers).1 > 0.08f64.powi(2) {
            if n * 500 < flat {
                continue;
            }
            centers.push(c);
            if centers.len() >= 8 {
                return 8;
            }
        }
        represented += n;
    }
    if represented * 10 < flat * 8 || centers.is_empty() {
        5
    } else {
        centers.len()
    }
}
