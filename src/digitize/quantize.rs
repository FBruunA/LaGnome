//! Image-space palette detection. The same artwork, color budget and background
//! choice always yield the same source indices, even after changing hoop or size.
use super::*;
use std::collections::{BTreeMap, VecDeque};

#[cfg(test)]
mod tests;

pub(super) struct Indexed {
    pub w: usize,
    pub h: usize,
    pub pixels: Vec<u8>,
    pub palette: Vec<u8>,
    pub colors_rgb: Vec<[u8; 3]>,
    pub background_source: Option<usize>,
}

type Lab = [f64; 3];
type Rgb = [u8; 3];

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
    let (w, h, mut pixels) = sample(image);
    let Some((bg, border)) = edge(&pixels, w, h) else {
        return false;
    };
    let tolerance = background_tolerance(&pixels, &border, w, h, bg);
    let matching = border
        .iter()
        .filter(|&&i| pixels[i].is_some_and(|p| deviation(p, bg) <= tolerance))
        .count();
    if matching * 100 < border.len() * 88 {
        return false;
    }
    flood(&mut pixels, w, h, border, |p| deviation(p, bg) <= tolerance);
    let mut bins = [0usize; 4096];
    let mut foreground = 0usize;
    for rgb in pixels.into_iter().flatten() {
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
    flood(pixels, w, h, border, |p| is_background(p, bg));
}

fn flood(
    pixels: &mut [Option<Rgb>],
    w: usize,
    h: usize,
    border: Vec<usize>,
    matches: impl Fn(Rgb) -> bool,
) {
    let mut queue = VecDeque::from(border);
    while let Some(i) = queue.pop_front() {
        let Some(p) = pixels[i] else {
            continue;
        };
        if !matches(p) {
            continue;
        }
        pixels[i] = None;
        queue.extend(neighbors(i, w, h));
    }
}

fn deviation(a: Rgb, b: Rgb) -> u8 {
    (0..3).map(|k| a[k].abs_diff(b[k])).max().unwrap()
}

/// Bound the flood against one fixed matte color, never against the previous
/// pixel. A coherent area of off-white is evidence of ink even on white paper.
/// A broad tolerance is useful for compression ringing only when no such ink
/// intervenes. Exact borders of graphics with very few colors need no tolerance.
fn background_tolerance(
    pixels: &[Option<Rgb>],
    border: &[usize],
    w: usize,
    h: usize,
    bg: Rgb,
) -> u8 {
    let mut noise: Vec<_> = border
        .iter()
        .filter_map(|&i| pixels[i].map(|p| deviation(p, bg)))
        .collect();
    let index = noise.len() * 4 / 5;
    let noise = *noise.select_nth_unstable(index).1;
    if noise == 0 && limited_palette(pixels).is_some() {
        return 0;
    }
    let mut tolerance = 20;
    if w >= 3 && h >= 3 {
        let mut support = [0usize; 21];
        for y in 1..h - 1 {
            for x in 1..w - 1 {
                let i = y * w + x;
                let Some(rgb) = pixels[i] else { continue };
                let d = deviation(rgb, bg);
                if d > noise.min(8)
                    && d <= tolerance
                    && [i - 1, i + 1, i - w, i + w]
                        .iter()
                        .all(|&j| pixels[j] == Some(rgb))
                {
                    support[d as usize] += 1;
                    if support[d as usize] >= (pixels.len() / 4000).max(3) {
                        tolerance = d - 1;
                    }
                }
            }
        }
    }
    tolerance
}

fn remove_precise(pixels: &mut [Option<Rgb>], w: usize, h: usize, adaptive: bool) {
    if let Some((bg, border)) = edge(pixels, w, h) {
        // A transparent canvas is already masked. Do not mistake a shape that
        // happens to touch one edge for a removable sheet of paper.
        if border.iter().filter(|&&i| pixels[i].is_some()).count() * 4 < border.len() * 3 {
            return;
        }
        let tolerance = background_tolerance(pixels, &border, w, h, bg);
        // An antialiased edge can otherwise turn into a long thin white zone
        // whenever an enclosed white detail shares the color of the paper.
        // Follow only the background side of a blend with a known solid ink.
        let inks = flat_inks(pixels, w, h, adaptive).unwrap_or_default();
        if adaptive
            && inks.len() >= 2
            && let Some(matte) = inks.iter().position(|&p| p == bg)
        {
            // Resolve BOTH sides of a blended border while the matte still
            // provides local evidence. Otherwise the darker half becomes an
            // apparent extra solid ink once its lighter neighbor disappears.
            // Defer writes so evidence is independent of scan direction.
            let mut replace = vec![EMPTY; pixels.len()];
            for (i, &pixel) in pixels.iter().enumerate() {
                let Some(rgb) = pixel else { continue };
                if inks.contains(&rgb) {
                    continue;
                }
                let nearby = nearby(pixels, w, h, i, &inks);
                if nearby & (1 << matte) != 0
                    && let Some(id) = mixed_ink(rgb, &inks, nearby, 3.)
                {
                    replace[i] = id as u8;
                }
            }
            for (pixel, id) in pixels.iter_mut().zip(replace) {
                if id != EMPTY {
                    *pixel = Some(inks[id as usize]);
                }
            }
        }
        flood(pixels, w, h, border, |p| {
            if deviation(p, bg) <= tolerance {
                return true;
            }
            if inks.contains(&p) {
                return false;
            }
            inks.iter().any(|&ink| {
                let Some(axis) = (0..3).max_by_key(|&k| ink[k].abs_diff(bg[k])) else {
                    return false;
                };
                let delta = i32::from(ink[axis]) - i32::from(bg[axis]);
                let part = i32::from(p[axis]) - i32::from(bg[axis]);
                delta.abs() > 40
                    && part * delta > 0
                    && 2 * part.abs() < delta.abs()
                    && (0..3).all(|k| {
                        let error = delta * (i32::from(p[k]) - i32::from(bg[k]))
                            - part * (i32::from(ink[k]) - i32::from(bg[k]));
                        error.abs() <= 2 * delta.abs()
                    })
            })
        });
    }
}

/// Keep full precision for flat graphics, even for shades in one 5-bit bin.
/// Stop counting as soon as the image needs a wider palette.
fn limited_palette(pixels: &[Option<Rgb>]) -> Option<BTreeMap<Rgb, usize>> {
    let mut exact = BTreeMap::new();
    for &p in pixels.iter().flatten() {
        *exact.entry(p).or_default() += 1;
        if exact.len() > 13 {
            return None;
        }
    }
    Some(exact)
}

// Collect the nearby solid inks without allocating a list per edge pixel.
// Only called with a limited palette (at most thirteen exact colors).
fn nearby(pixels: &[Option<Rgb>], w: usize, h: usize, i: usize, inks: &[Rgb]) -> u16 {
    let (x, y) = (i % w, i / w);
    let mut mask = 0;
    for row in y.saturating_sub(2)..=(y + 2).min(h - 1) {
        let start = row * w + x.saturating_sub(2);
        let end = row * w + (x + 2).min(w - 1);
        for rgb in pixels[start..=end].iter().flatten() {
            if let Some(id) = inks.iter().position(|p| p == rgb) {
                mask |= 1 << id;
            }
        }
    }
    mask
}

// If the pixel mixes two solid inks, return the stronger of the two.
// An unrelated spool with a color close to the blend is not evidence that
// the artist intended a third stripe along the edge.
fn mixed_ink(p: Rgb, inks: &[Rgb], candidates: u16, tolerance: f64) -> Option<usize> {
    if candidates.count_ones() < 2 {
        return None;
    }
    let p = p.map(f64::from);
    for (i, &left) in inks.iter().enumerate() {
        if candidates & (1 << i) == 0 {
            continue;
        }
        let left = left.map(f64::from);
        for (j, &right) in inks.iter().enumerate().skip(i + 1) {
            if candidates & (1 << j) == 0 {
                continue;
            }
            let right = right.map(f64::from);
            let dot: f64 = (0..3)
                .map(|k| (right[k] - left[k]) * (p[k] - left[k]))
                .sum();
            let t = dot / distance(left, right);
            if t > 0.
                && t < 1.
                && (0..3).all(|k| (left[k] + t * (right[k] - left[k]) - p[k]).abs() <= tolerance)
            {
                return Some(if t <= 0.5 { i } else { j });
            }
        }
    }
    None
}

/// Estimate inks from the insides of patches. A blended edge alone must not
/// win its own thread over a smaller solid detail. If the evidence for flat
/// art is weak, defer to the general weighted photo quantizer.
fn flat_inks(pixels: &[Option<Rgb>], w: usize, h: usize, adaptive: bool) -> Option<Vec<Rgb>> {
    let exact = limited_palette(pixels);
    if let Some(colors) = &exact
        && (colors.len() <= 2 || w < 3 || h < 3)
    {
        return (!colors.is_empty()).then(|| colors.keys().copied().collect());
    }
    let mut core = BTreeMap::<Rgb, usize>::new();
    let mut visible = 0;
    let step = (w.max(h) / 600).max(1);
    for y in (1..h - 1).step_by(step) {
        for x in (1..w - 1).step_by(step) {
            let i = y * w + x;
            let Some(p) = pixels[i] else { continue };
            visible += 1;
            if [i - 1, i + 1, i - w, i + w]
                .iter()
                .all(|&j| pixels[j] == Some(p))
            {
                *core.entry(p).or_default() += 1;
                if core.len() > 256 {
                    return None;
                }
            }
        }
    }
    if let Some(colors) = exact {
        // A one-pixel stroke may have no interior. Keep such exact colors
        // when they have repeated support, including on tiny images.
        let min = visible / 1000;
        let fields: Vec<_> = core.keys().copied().collect();
        let separate_stroke = |p, n: usize| {
            // A gray stroke on white remains a deliberate ink even if there
            // is also black artwork elsewhere. Require repeated evidence
            // outside the actual blend to avoid promoting one noisy corner.
            let needed = n.div_ceil(4).max(2);
            pixels
                .iter()
                .enumerate()
                .filter(|&(i, rgb)| {
                    *rgb == Some(p)
                        && mixed_ink(p, &fields, nearby(pixels, w, h, i, &fields), 1.).is_none()
                })
                .take(needed)
                .count()
                == needed
        };
        let inks: Vec<_> = colors
            .into_iter()
            .filter_map(|(p, n)| {
                (core.contains_key(&p)
                    || (n >= min.max(2)
                        && (mixed_ink(p, &fields, u16::MAX, 1.).is_none()
                            || adaptive && separate_stroke(p, n))))
                .then_some(p)
            })
            .collect();
        return (!inks.is_empty()).then_some(inks);
    }
    let mut fields: Vec<_> = core.into_iter().collect();
    fields.sort_by_key(|&(_, count)| std::cmp::Reverse(count));
    let mut inks = vec![];
    let mut represented = 0;
    for (p, count) in fields {
        if count < (visible / 1000).max(3) {
            break;
        }
        if inks.iter().all(|&c| deviation(p, c) > 8) {
            inks.push(p);
            if inks.len() > 12 {
                return None;
            }
        }
        represented += count;
    }
    (!inks.is_empty() && represented * 3 >= visible * 2).then_some(inks)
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

fn histogram(pixels: &[Option<Rgb>]) -> Result<Vec<Sample>, String> {
    let mut bins = vec![[0u32; 4]; 32768];
    for &rgb in pixels.iter().flatten() {
        let b = &mut bins[key(rgb)];
        for i in 0..3 {
            b[i] += rgb[i] as u32;
        }
        b[3] += 1;
    }
    let samples: Vec<_> = bins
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
    Ok(samples)
}

fn precise(
    w: usize,
    h: usize,
    mut pixels: Vec<Option<Rgb>>,
    s: &Settings,
) -> Result<Indexed, String> {
    let original = s.background.then(|| pixels.clone());
    if s.background {
        remove_precise(&mut pixels, w, h, s.adaptive_trace);
    }
    // The sample grid is bounded to 1280². RGB channel sums fit in u32.
    let mut sums = [[0u32; 4]; 13];
    let mut labels = vec![EMPTY; w * h];
    let mut record = |i: usize, source: usize, rgb: Rgb| {
        for k in 0..3 {
            sums[source][k] += rgb[k] as u32;
        }
        sums[source][3] += 1;
        labels[i] = source as u8;
    };
    if pixels.iter().all(Option::is_none) {
        // A completely removed opaque field can still be restored. An image
        // with no opaque pixels to begin with cannot be stitched.
        if !original
            .as_ref()
            .is_some_and(|p| p.iter().any(Option::is_some))
        {
            return Err("No visible artwork. Choose a less transparent image.".into());
        }
    } else if let Some(inks) =
        flat_inks(&pixels, w, h, s.adaptive_trace).filter(|inks| inks.len() <= s.colors)
    {
        // Antialiased RGB samples are mixtures of adjacent inks. Assign each
        // to the nearest solid field before looking up physical thread codes.
        for (i, &pixel) in pixels.iter().enumerate() {
            if let Some(rgb) = pixel {
                let id = inks.iter().position(|&p| p == rgb).unwrap_or_else(|| {
                    if s.adaptive_trace
                        && inks.len() >= 3
                        && let Some(local) =
                            mixed_ink(rgb, &inks, nearby(&pixels, w, h, i, &inks), 3.)
                    {
                        return local;
                    }
                    inks.iter()
                        .enumerate()
                        .min_by_key(|&(_, p)| {
                            (0..3)
                                .map(|k| i32::from(p[k].abs_diff(rgb[k])).pow(2))
                                .sum::<i32>()
                        })
                        .unwrap()
                        .0
                });
                // Keep the solid ink value independent of the amount of edge
                // antialiasing. A thin field should not shift its thread ID.
                record(i, id, if s.adaptive_trace { inks[id] } else { rgb });
            }
        }
    } else {
        let mut samples = histogram(&pixels)?;
        cluster(&mut samples, s.colors);
        let mut lookup = vec![0; 32768];
        for entry in samples {
            lookup[entry.key] = entry.cluster;
        }
        for (i, &pixel) in pixels.iter().enumerate() {
            if let Some(rgb) = pixel {
                record(i, lookup[key(rgb)], rgb);
            }
        }
    }
    // Reserved slot 12 represents removed, originally opaque pixels only.
    // Transparent pixels stay EMPTY, including when a user restores the matte.
    if let Some(original) = original {
        for (i, rgb) in original.into_iter().enumerate() {
            if let Some(rgb) = rgb
                && pixels[i].is_none()
            {
                record(i, 12, rgb);
            }
        }
    }
    let threads = crate::jef::chart();
    let chart: Vec<_> = threads.iter().map(|t| lab(t.rgb)).collect();
    let mut sources = Vec::new();
    let mut weights = [0u32; 256];
    for (source, [r, g, b, count]) in sums.into_iter().enumerate() {
        if count == 0 {
            continue;
        }
        let rgb = [r, g, b].map(|v| ((v + count / 2) / count) as u8);
        let thread = threads[nearest(lab(rgb), &chart).0].id;
        if source != 12 {
            weights[thread as usize] += count;
        }
        sources.push((source == 12, thread, std::cmp::Reverse(count), rgb, source));
    }
    // The physical chart is deliberately many-to-one. Keep separate source
    // indices and let stitch planning combine consecutive matching spools.
    sources.sort_unstable_by_key(|&(bg, thread, count, rgb, source)| {
        (
            bg,
            std::cmp::Reverse(weights[thread as usize]),
            thread,
            count,
            rgb,
            source,
        )
    });
    let mut remap = [EMPTY; 256];
    let mut palette = vec![];
    let mut colors_rgb = vec![];
    let mut background_source = None;
    for (bg, thread, _, rgb, source) in sources {
        if bg {
            background_source = Some(palette.len());
        }
        remap[source] = palette.len() as u8;
        palette.push(thread);
        colors_rgb.push(rgb);
    }
    for label in &mut labels {
        *label = remap[*label as usize];
    }
    Ok(Indexed {
        w,
        h,
        pixels: labels,
        colors_rgb,
        background_source,
        palette,
    })
}

pub(super) fn analyze(image: &RgbaImage, settings: &Settings) -> Result<Indexed, String> {
    let (w, h, mut pixels) = sample(image);
    if settings.precise_trace {
        return precise(w, h, pixels, settings);
    }
    if settings.background {
        remove_background(&mut pixels, w, h);
    }
    let mut samples = histogram(&pixels)?;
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
        colors_rgb: palette
            .iter()
            .map(|&id| threads[(id - 1) as usize].rgb)
            .collect(),
        background_source: None,
        palette,
    })
}

/// Estimate how many flat ink colors the artwork has. Count stable patch
/// interiors, so JPEG ringing and antialiasing seldom require extra spools.
/// The full-resolution quantizer still uses every visible pixel.
pub fn suggested_colors(image: &RgbaImage, background: bool) -> usize {
    if image.width() == 0 || image.height() == 0 {
        return 5;
    }
    let (w, h, mut pixels) = sample(image);
    if background {
        remove_precise(&mut pixels, w, h, true);
    }
    if let Some(inks) = flat_inks(&pixels, w, h, true) {
        return inks.len().min(12);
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
