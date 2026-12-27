//! Automatic raster digitizing for the single-needle MC350E.
//!
//! The position and size controls apply to the entire source rectangle.
//! Geometry is produced in mm, then rounded once to JEF's 0.1 mm grid.
//! All jumps and tie stitches are in the plan so the preview can display them.
mod clip;
mod fill;
mod geometry;
mod quantize;
mod ripple;
pub use quantize::{recommend_background, suggested_colors};

use crate::model::*;
use geometry::{Raster, Region};
use image::RgbaImage;

const EMPTY: u8 = u8::MAX;
const MAX_COMMANDS: usize = 250_000;
const COMPLEX: &str = "This design is too complex to preview. Increase cleanup or row spacing, use fewer colors, or reduce its size.";

#[derive(Debug, Clone, Copy)]
struct Point(f64, f64);
impl Point {
    fn d2(self, b: Self) -> f64 {
        (self.0 - b.0).powi(2) + (self.1 - b.1).powi(2)
    }
    fn dist(self, b: Self) -> f64 {
        self.d2(b).sqrt()
    }
    fn lerp(self, b: Self, t: f64) -> Self {
        Self(self.0 + (b.0 - self.0) * t, self.1 + (b.1 - self.1) * t)
    }
    fn stitch(self, jump: bool) -> Stitch {
        Stitch {
            x: (self.0 * 10.).round() as i32,
            y: (self.1 * 10.).round() as i32,
            jump,
        }
    }
}

fn neighbors(i: usize, w: usize, h: usize) -> impl Iterator<Item = usize> {
    [
        (!i.is_multiple_of(w)).then(|| i - 1),
        (i % w + 1 < w).then_some(i + 1),
        (i >= w).then(|| i - w),
        (i + w < w * h).then_some(i + w),
    ]
    .into_iter()
    .flatten()
}

fn validate(img: &RgbaImage, s: &Settings) -> Result<(f64, f64), String> {
    if img.width() == 0 || img.height() == 0 {
        return Err("The image has no pixels.".into());
    }
    if !(1.0..=200.).contains(&s.width)
        || !matches!(s.rotation, 0 | 90 | 180 | 270)
        || !s.x.is_finite()
        || !s.y.is_finite()
    {
        return Err("Choose a valid design size, position and rotation.".into());
    }
    crate::studio::check_settings(s)?;
    let h = s.width * img.height() as f64 / img.width() as f64;
    let (w, h) = if s.rotation % 180 == 0 {
        (s.width, h)
    } else {
        (h, s.width)
    };
    let (hw, hh) = s.hoop.size();
    if w + 2. * s.x.abs() > hw + 1e-6 || h + 2. * s.y.abs() > hh + 1e-6 {
        return Err(format!(
            "The design extends outside the {hw} × {hh} mm hoop. Fit to hoop or adjust size and position."
        ));
    }
    Ok((w, h))
}

fn layers(s: &Settings, palette: &[u8]) -> Result<Vec<Layer>, String> {
    let mut seen = vec![false; palette.len()];
    let chart = crate::jef::chart();
    for l in &s.order {
        if l.source >= seen.len()
            || seen[l.source]
            || l.stops > 3
            || !chart.iter().any(|t| t.id == l.thread)
        {
            return Err(
                "Thread settings do not match this image. Reset the palette and try again.".into(),
            );
        }
        seen[l.source] = true;
    }
    let mut output = s.order.clone();
    for (source, &thread) in palette.iter().enumerate() {
        if !seen[source] {
            output.push(Layer {
                source,
                thread,
                enabled: true,
                pause: false,
                stops: 0,
            });
        }
    }
    Ok(output)
}

struct Writer {
    stitches: Vec<Stitch>,
    pos: Point,
    prev: Option<Point>,
    body_start: usize,
    bean: bool,
    max_len: f64,
    source: u8,
    travel: Option<clip::Mask>,
    cuts: Vec<f64>,
}

impl Writer {
    fn sew(&mut self, to: Point) {
        let start = self.pos;
        let n = ((start.dist(to) / self.max_len) - 1e-8).ceil().max(1.) as usize;
        for i in 1..=n {
            let p = start.lerp(to, i as f64 / n as f64);
            let stitch = p.stitch(false);
            if self
                .stitches
                .last()
                .is_some_and(|s| s.x == stitch.x && s.y == stitch.y)
            {
                continue;
            }
            self.stitches.push(stitch);
            self.prev = Some(self.pos);
            self.pos = p;
        }
    }

    /// Short backtracking ties lie on the planned segment. Do not pile up
    /// stitches on the shortest segments at tight turns.
    fn tie(&mut self, toward: Point) {
        let p = self.pos;
        let d = p.dist(toward);
        if d >= 0.46 {
            self.sew(p.lerp(toward, (0.75 / d).min(1.)));
            self.sew(p);
        }
    }

    fn finish(&mut self) {
        // A very short one-stitch island is already secured by the start
        // tie. A second tie would make five passes between the same points.
        if let Some(p) = self.prev.take()
            && !self.bean
            && (self.stitches.len() > self.body_start + 1 || p.dist(self.pos) > 1.5)
        {
            self.tie(p);
        }
        self.prev = None;
    }

    fn row(
        &mut self,
        line: &[Point],
        grid: &Raster,
        new_region: bool,
        same_ribbon: bool,
    ) -> Result<(), String> {
        let start = line[0];
        let d = self.pos.dist(start);
        let connect = if new_region || d > 5. {
            false
        } else if let Some(mask) = &mut self.travel {
            mask.allows_link(self.pos, start, &mut self.cuts)?
        } else {
            // Preserve the original travel and pause indices in saved jobs.
            d < 0.15 || (same_ribbon && d <= 0.82) || grid.inside(self.pos, start, self.source)
        };
        if connect {
            // A clipped decorative row can start barely one machine step
            // from the previous endpoint. Skip that extra penetration only
            // if the direct route to the first real bend is also safe.
            let skip = match &mut self.travel {
                Some(mask) if d < 0.21 && d > 0. => {
                    mask.allows_link(self.pos, line[1], &mut self.cuts)?
                }
                _ => false,
            };
            if !skip {
                self.sew(start);
            }
        } else {
            self.finish();
            self.stitches.push(start.stitch(true));
            self.pos = start;
            if !self.bean {
                self.tie(line[1]);
            }
            self.body_start = self.stitches.len();
        }
        for &p in &line[1..] {
            if self.bean {
                // Reinforce each individual stitch, including subdivisions of
                // a long edge, before advancing to the next needle position.
                let start = self.pos;
                let n = ((start.dist(p) / self.max_len) - 1e-8).ceil().max(1.) as usize;
                for i in 1..=n {
                    let end = start.lerp(p, i as f64 / n as f64);
                    let back = self.pos;
                    self.sew(end);
                    self.sew(back);
                    self.sew(end);
                }
            } else {
                self.sew(p);
            }
            if self.stitches.len() > MAX_COMMANDS {
                break;
            }
        }
        Ok(())
    }

    fn paths(
        &mut self,
        mut groups: Vec<Vec<Vec<Point>>>,
        grid: &Raster,
        new_region: &mut bool,
        separate: bool,
    ) -> Result<(), String> {
        while !groups.is_empty() {
            // Bounded lookahead keeps heavily fragmented photographs tractable.
            let mut best = (0, false, f64::INFINITY);
            for (i, g) in groups.iter().take(512).enumerate() {
                let a = g[0][0];
                let b = *g.last().unwrap().last().unwrap();
                for (p, reverse) in [(a, false), (b, true)] {
                    let dist = self.pos.d2(p);
                    if dist < best.2 {
                        best = (i, reverse, dist);
                    }
                }
            }
            let mut g = groups.swap_remove(best.0);
            if best.1 {
                g.reverse();
                for line in &mut g {
                    line.reverse();
                }
            }
            for (i, line) in g.into_iter().enumerate() {
                self.row(&line, grid, *new_region || (separate && i == 0), i > 0)?;
                *new_region = false;
                if self.stitches.len() > MAX_COMMANDS {
                    return Err(COMPLEX.into());
                }
            }
        }
        Ok(())
    }

    fn region(
        &mut self,
        grid: &mut Raster,
        mut region: Region,
        s: &Settings,
    ) -> Result<(), String> {
        // Resolve only explicit overrides. Never clone the project or
        // rescan all zones per region, even on a highly fragmented image.
        let local;
        let s = if let Some(index) = region.zone {
            let z = &s.zones[index];
            let fixed = |field| {
                z.overrides
                    .as_ref()
                    .is_none_or(|keys| keys.contains(&field))
            };
            local = Settings {
                mode: if fixed(StyleField::Mode) {
                    &z.mode
                } else {
                    &s.mode
                }
                .clone(),
                pattern: if fixed(StyleField::Pattern) {
                    &z.pattern
                } else {
                    &s.pattern
                }
                .clone(),
                angle: if fixed(StyleField::Angle) {
                    z.angle
                } else {
                    s.angle
                },
                smoothing: s.smoothing,
                adaptive_trace: s.adaptive_trace,
                precise_trace: s.precise_trace,
                scale: if fixed(StyleField::Scale) {
                    z.scale
                } else {
                    s.scale
                },
                length: if fixed(StyleField::Length) {
                    z.length
                } else {
                    s.length
                },
                spacing: if fixed(StyleField::Spacing) {
                    z.spacing
                } else {
                    s.spacing
                },
                underlay: if fixed(StyleField::Underlay) {
                    z.underlay
                } else {
                    s.underlay
                },
                ..Settings::default()
            };
            &local
        } else {
            s
        };
        self.finish();
        self.max_len = s.length;
        self.bean = s.mode == "bean";
        let loops = match region.traced.take() {
            Some(paths) => paths,
            None => grid.contours(&region)?,
        };
        let mut new_region = true;
        self.travel = None;
        if !matches!(s.mode.as_str(), "outline" | "bean") {
            let scaled_motif = s.scale != 100
                && matches!(
                    s.pattern.as_str(),
                    "wave" | "zigzag" | "scallop" | "honeycomb"
                );
            if s.adaptive_trace || new_fill(&s.pattern) || scaled_motif {
                self.travel = clip::Mask::new(&loops)?;
            }
            let top = fill::fill(&loops, s, false)?;
            if s.underlay && !top.is_empty() {
                self.paths(fill::fill(&loops, s, true)?, grid, &mut new_region, false)?;
            }
            self.paths(top, grid, &mut new_region, false)?;
            if matches!(s.pattern.as_str(), "crosshatch" | "diamond" | "lattice") {
                self.paths(fill::hatch(&loops, s)?, grid, &mut new_region, false)?;
            }
            if s.pattern == "lattice" {
                self.paths(fill::lattice(&loops, s)?, grid, &mut new_region, false)?;
            }
        }
        if s.mode != "fill" && !(s.mode == "both" && region.replace_border && !new_region) {
            self.outlines(grid, &loops, s.smoothing, &mut new_region, s.mode != "both")?;
        }
        Ok(())
    }

    fn outlines(
        &mut self,
        grid: &Raster,
        loops: &[Vec<Point>],
        smoothing: u8,
        new_region: &mut bool,
        separate: bool,
    ) -> Result<(), String> {
        let outlines = loops
            .iter()
            .map(|line| geometry::outline(line, smoothing))
            .filter(|line| line.len() >= 4)
            .map(|mut line| {
                line.pop();
                let k = line
                    .iter()
                    .enumerate()
                    .min_by(|(_, a), (_, b)| self.pos.d2(**a).total_cmp(&self.pos.d2(**b)))
                    .unwrap()
                    .0;
                line.rotate_left(k);
                line.push(line[0]);
                vec![line]
            })
            .collect();
        self.paths(outlines, grid, new_region, separate)
    }
}

fn add_layer(plan: &mut Plan, layer: &Layer, stitches: Vec<Stitch>) -> Result<(), String> {
    if stitches.is_empty() {
        plan.warnings.push(format!(
            "Color {} had no sewable areas at this size and cleanup setting.",
            layer.source + 1
        ));
        return Ok(());
    }
    let sewn = stitches.iter().filter(|s| !s.jump).count();
    let parts = layer.stops + 1;
    if sewn < parts {
        return Err(format!(
            "Color {} is too small for that many stops.",
            layer.source + 1
        ));
    }
    // Count needle penetrations, not jump commands, when dividing a color.
    // The restart point preserves the segment across a mid-row pause.
    let mut it = stitches.into_iter().peekable();
    let mut done = 0usize;
    for part in 0..parts {
        let mut segment = vec![];
        if part > 0 && it.peek().is_some_and(|s| !s.jump) {
            let last = *plan.blocks.last().unwrap().stitches.last().unwrap();
            segment.push(Stitch { jump: true, ..last });
        }
        let target = sewn * (part + 1) / parts;
        while done < target {
            let point = it.next().unwrap();
            done += usize::from(!point.jump);
            segment.push(point);
        }
        if part == 0
            && !layer.pause
            && let Some(block) = plan.blocks.last_mut().filter(|b| b.thread == layer.thread)
        {
            block.stitches.extend(segment);
            continue;
        }
        plan.blocks.push(Block {
            thread: layer.thread,
            stitches: segment,
        });
    }
    Ok(())
}

struct Prepared {
    grid: Raster,
    regions: Vec<Vec<Region>>,
    order: Vec<Layer>,
    /// Sewing layer index for each original [source][region].
    targets: Vec<Vec<usize>>,
    palette: Vec<u8>,
    colors_rgb: Vec<[u8; 3]>,
    background_source: Option<usize>,
}

/// Keep trace IDs tied to their raster components. Reassigning a thread
/// changes only the destination used to sequence those components.
fn target_layers(
    settings: &Settings,
    regions: &[Vec<Region>],
    order: &mut Vec<Layer>,
) -> Result<Vec<Vec<usize>>, String> {
    let mut targets = vec![vec![]; regions.len()];
    let mut first = [None; 79];
    for (index, layer) in order.iter().enumerate() {
        targets[layer.source] = vec![index; regions[layer.source].len()];
        if layer.enabled {
            first[layer.thread as usize].get_or_insert(index);
        }
    }
    for a in &settings.area_threads {
        let target = targets
            .get_mut(a.source)
            .and_then(|list| list.get_mut(a.region))
            .ok_or("An area color no longer matches the artwork. Reset area colors.")?;
        let home = &order[*target];
        if settings.multicolor.is_some() || !home.enabled || home.thread == a.thread {
            continue;
        }
        // Unmatched spools follow the last source layer, in first-assigned
        // order. Extra pauses stay with the original layer that owns them.
        *target = *first[a.thread as usize].get_or_insert_with(|| {
            order.push(Layer {
                source: a.source,
                thread: a.thread,
                enabled: true,
                pause: false,
                stops: 0,
            });
            order.len() - 1
        });
    }
    Ok(targets)
}

fn prepare(image: &RgbaImage, settings: &Settings) -> Result<Prepared, String> {
    let (w, h) = validate(image, settings)?;
    let indexed = quantize::analyze(image, settings)?;
    let mut order = layers(settings, &indexed.palette)?;
    let mut grid = Raster::new(&indexed, settings, w, h);
    grid.clean(settings.cleanup);
    let mut regions = grid.regions(indexed.palette.len())?;
    if let Some(source) = indexed.background_source {
        for region in &mut regions[source] {
            region.excluded = true;
        }
        for &id in &settings.keep_background {
            let region = regions[source]
                .get_mut(id)
                .ok_or("A restored background area no longer matches this image.")?;
            region.excluded = false;
        }
    } else if !settings.keep_background.is_empty() {
        return Err("This image has no background areas to restore.".into());
    }
    for (index, z) in settings.zones.iter().enumerate() {
        let region = regions
            .get_mut(z.source)
            .and_then(|list| list.get_mut(z.region))
            .ok_or("A pattern zone no longer matches the artwork. Reset zones and try again.")?;
        if region.zone.replace(index).is_some() {
            return Err("Each area can have only one local stitch pattern.".into());
        }
    }
    for &[source, id] in &settings.exclude {
        let region = regions
            .get_mut(source)
            .and_then(|list| list.get_mut(id))
            .ok_or(
                "Excluded areas no longer match the image. Restore the regions before slicing.",
            )?;
        region.excluded = true;
    }
    let targets = target_layers(settings, &regions, &mut order)?;
    for &[source, id] in &settings.outline_areas {
        let region = regions
            .get_mut(source)
            .and_then(|list| list.get_mut(id))
            .ok_or("An outline area no longer matches the image. Reset the outline.")?;
        region.outlined = true;
    }
    if settings.black_outline || !settings.outline_areas.is_empty() {
        for (areas, layers) in regions.iter_mut().zip(&targets) {
            for (r, &target) in areas.iter_mut().zip(layers) {
                r.outlined =
                    (settings.black_outline || r.outlined) && !r.excluded && order[target].enabled;
            }
        }
    }
    Ok(Prepared {
        grid,
        targets,
        background_source: indexed.background_source,
        colors_rgb: indexed.colors_rgb,
        regions,
        order,
        palette: indexed.palette,
    })
}

/// Expose exactly the rings used for fill clipping, before stitch placement.
/// Region IDs are local to the source color and assigned by first visible cell
/// in row-major order. Hiding or reordering layers cannot renumber them.
pub fn trace(image: &RgbaImage, settings: &Settings) -> Result<Vec<Shape>, String> {
    Ok(trace_with_palette(image, settings)?.0)
}

pub(crate) fn trace_with_palette(
    image: &RgbaImage,
    settings: &Settings,
) -> Result<(Vec<Shape>, Vec<u8>), String> {
    let mut prepared = prepare(image, settings)?;
    let shapes = trace_prepared(&mut prepared, settings)?;
    Ok((shapes, prepared.palette))
}

impl Prepared {
    fn outline(&mut self) -> Result<Vec<Vec<Point>>, String> {
        if self.regions.iter().flatten().any(|r| r.outlined) {
            let paths = self.grid.outline_union(&mut self.regions)?;
            if paths.iter().map(Vec::len).sum::<usize>() > MAX_COMMANDS {
                return Err(COMPLEX.into());
            }
            Ok(paths)
        } else {
            Ok(vec![])
        }
    }
}

pub(crate) type Artwork = (Vec<Shape>, Vec<Vec<[f64; 2]>>);

pub(crate) fn trace_for_svg(image: &RgbaImage, settings: &Settings) -> Result<Artwork, String> {
    let mut prepared = prepare(image, settings)?;
    let shapes = trace_prepared(&mut prepared, settings)?;
    let outline = prepared
        .outline()?
        .into_iter()
        .map(|line| {
            line.into_iter()
                .map(|p| [p.0 + settings.x, p.1 + settings.y])
                .collect()
        })
        .collect();
    Ok((shapes, outline))
}

fn trace_prepared(prepared: &mut Prepared, settings: &Settings) -> Result<Vec<Shape>, String> {
    let Prepared {
        grid,
        regions,
        order,
        ..
    } = prepared;
    let mut result = vec![];
    let mut count = 0usize;
    let originals = prepared.palette.len();
    for layer in order[..originals].iter().filter(|l| l.enabled) {
        for (region, r) in regions[layer.source].iter_mut().enumerate() {
            let contours = grid.contours(r)?;
            if contours.is_empty() {
                continue;
            }
            count += contours.iter().map(Vec::len).sum::<usize>();
            if count > MAX_COMMANDS {
                return Err(COMPLEX.into());
            }
            let paths = contours
                .iter()
                .map(|line| {
                    line.iter()
                        .map(|p| [p.0 + settings.x, p.1 + settings.y])
                        .collect()
                })
                .collect();
            r.traced = Some(contours);
            r.preview_index = Some(result.len());
            let target = prepared.targets[layer.source][region];
            result.push(Shape {
                bounds: None,
                sewn: 0,
                source: layer.source,
                layer: (target < originals).then_some(order[target].source),
                background: prepared.background_source == Some(layer.source),
                rgb: prepared.colors_rgb[layer.source],
                thread: order[target].thread,
                region,
                excluded: r.excluded,
                paths,
            });
        }
    }
    Ok(result)
}

pub fn digitize(image: &RgbaImage, settings: &Settings) -> Result<(Plan, Vec<u8>), String> {
    sew_prepared(prepare(image, settings)?, settings, &mut [])
}

pub type Digitized = (Plan, Vec<u8>, Vec<Shape>);

/// Generate the stitch and vector previews together. The mask, palette,
/// components and fitted rings are each computed only once.
pub fn digitize_with_trace(image: &RgbaImage, settings: &Settings) -> Result<Digitized, String> {
    let mut prepared = prepare(image, settings)?;
    let mut shapes = trace_prepared(&mut prepared, settings)?;
    let (plan, palette) = sew_prepared(prepared, settings, &mut shapes)?;
    Ok((plan, palette, shapes))
}

fn sew_prepared(
    mut prepared: Prepared,
    settings: &Settings,
    shapes: &mut [Shape],
) -> Result<(Plan, Vec<u8>), String> {
    let outline = prepared.outline()?;
    let Prepared {
        mut grid,
        regions,
        order,
        palette,
        targets,
        ..
    } = prepared;
    // The clipping mask still belongs to each area's original source,
    // even when a spool collects regions from several different layers.
    let mut batches: Vec<Vec<(u8, Region)>> = (0..order.len()).map(|_| vec![]).collect();
    for (source, areas) in regions.into_iter().enumerate() {
        for (r, target) in areas.into_iter().zip(&targets[source]) {
            if !r.excluded && order[*target].enabled {
                batches[*target].push((source as u8, r));
            }
        }
    }
    let mut plan = Plan {
        blocks: vec![],
        warnings: vec![],
    };
    let mut position = Point(0., 0.);
    let mut count = 0usize;
    let mut unsewn = 0usize;
    for (layer, mut pending) in order.iter().zip(batches) {
        if pending.is_empty() {
            continue;
        }
        let mut writer = Writer {
            stitches: vec![],
            pos: position,
            prev: None,
            body_start: 0,
            bean: false,
            max_len: settings.length,
            source: layer.source as u8,
            travel: None,
            cuts: vec![],
        };
        let mut missed = 0;
        while !pending.is_empty() {
            let nearest = pending
                .iter()
                .take(512)
                .enumerate()
                .min_by(|(_, (_, a)), (_, (_, b))| {
                    writer.pos.d2(a.center).total_cmp(&writer.pos.d2(b.center))
                })
                .unwrap()
                .0;
            let (source, region) = pending.swap_remove(nearest);
            writer.source = source;
            let index = region.preview_index;
            let start = writer.stitches.len();
            writer.region(&mut grid, region, settings)?;
            writer.finish();
            if writer.stitches.len() == start {
                missed += 1;
            }
            // Count the ties with their own region, before splitting stops.
            if let Some(shape) = index.and_then(|i| shapes.get_mut(i)) {
                for p in writer.stitches[start..].iter().filter(|p| !p.jump) {
                    shape.sewn += 1;
                    let b = shape.bounds.get_or_insert([p.x, p.y, p.x, p.y]);
                    b[0] = b[0].min(p.x);
                    b[1] = b[1].min(p.y);
                    b[2] = b[2].max(p.x);
                    b[3] = b[3].max(p.y);
                }
            }
        }
        position = writer.pos;
        count += writer.stitches.len() + layer.stops;
        if count > MAX_COMMANDS {
            return Err(COMPLEX.into());
        }
        // add_layer already warns when an entire color is empty. A tiny
        // unfilled area can otherwise disappear silently beside a larger
        // area on the same spool.
        if !writer.stitches.is_empty() {
            unsewn += missed;
        }
        add_layer(&mut plan, layer, writer.stitches)?;
    }
    if !outline.is_empty() {
        let mut writer = Writer {
            stitches: vec![],
            pos: position,
            prev: None,
            body_start: 0,
            bean: false,
            max_len: settings.length.min(2.5),
            source: 0,
            travel: None,
            cuts: vec![],
        };
        // Always jump to a new ring, including a hole in the same island.
        writer.outlines(&grid, &outline, settings.smoothing, &mut true, true)?;
        writer.finish();
        if count + writer.stitches.len() > MAX_COMMANDS {
            return Err(COMPLEX.into());
        }
        if !writer.stitches.is_empty() {
            let black = Layer {
                source: palette.len(),
                thread: 1,
                enabled: true,
                pause: false,
                stops: 0,
            };
            add_layer(&mut plan, &black, writer.stitches)?;
        }
    }
    if plan.blocks.is_empty() {
        return Err(
            "No stitches remain. Enable a color, reduce cleanup, or increase the design size."
                .into(),
        );
    }
    if unsewn > 0 && settings.needs_v4() {
        let subject = if unsewn == 1 {
            "1 kept area is".into()
        } else {
            format!("{unsewn} kept areas are")
        };
        plan.warnings.push(format!(
            "{subject} too small for the selected stitches. Enlarge the design or review small areas in Trace."
        ));
    }
    let (dx, dy) = apply_placement(&mut plan, settings);
    for [x0, y0, x1, y1] in shapes.iter_mut().filter_map(|s| s.bounds.as_mut()) {
        *x0 += dx;
        *x1 += dx;
        *y0 += dy;
        *y1 += dy;
    }
    Ok((plan, palette))
}

/// Route in design coordinates, then translate as a unit on the machine
/// grid. Moving artwork cannot change its order, stitch count or stagger.
/// For a fractional offset exactly at an edge, use the closest offset that
/// also fits after rounding. No individual stitch is clipped.
fn apply_placement(plan: &mut Plan, s: &Settings) -> (i32, i32) {
    if s.x == 0. && s.y == 0. {
        return (0, 0);
    }
    let (hw, hh) = s.hoop.size();
    let (hx, hy) = ((hw * 5.) as i32, (hh * 5.) as i32);
    let (mut lo_x, mut hi_x, mut lo_y, mut hi_y) = (-hx, hx, -hy, hy);
    for p in plan.blocks.iter().flat_map(|b| &b.stitches) {
        lo_x = lo_x.max(-hx - p.x);
        hi_x = hi_x.min(hx - p.x);
        lo_y = lo_y.max(-hy - p.y);
        hi_y = hi_y.min(hy - p.y);
    }
    let dx = ((s.x * 10.).round() as i32).clamp(lo_x, hi_x);
    let dy = ((s.y * 10.).round() as i32).clamp(lo_y, hi_y);
    for p in plan.blocks.iter_mut().flat_map(|b| &mut b.stitches) {
        p.x += dx;
        p.y += dy;
    }
    (dx, dy)
}

#[cfg(test)]
mod area_threads;
#[cfg(test)]
mod tests;
