//! Automatic raster digitizing for the single-needle MC350E.
//!
//! The position and size controls apply to the entire source rectangle.
//! Geometry is produced in mm, then rounded once to JEF's 0.1 mm grid.
//! All jumps and tie stitches are in the plan so the preview can display them.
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

    fn row(&mut self, line: &[Point], grid: &Raster, new_region: bool, same_ribbon: bool) {
        let start = line[0];
        let d = self.pos.dist(start);
        let connect = !new_region
            && (d < 0.15
                || (same_ribbon && d <= 0.82)
                || (d <= 5.0 && grid.inside(self.pos, start, self.source)));
        if connect {
            self.sew(start);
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
                self.row(&line, grid, *new_region || (separate && i == 0), i > 0);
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
        if !matches!(s.mode.as_str(), "outline" | "bean") {
            let top = fill::fill(&loops, s, false)?;
            if s.underlay && !top.is_empty() {
                self.paths(fill::fill(&loops, s, true)?, grid, &mut new_region, false)?;
            }
            self.paths(top, grid, &mut new_region, false)?;
            if matches!(s.pattern.as_str(), "crosshatch" | "diamond") {
                self.paths(fill::hatch(&loops, s)?, grid, &mut new_region, false)?;
            }
        }
        if s.mode != "fill" {
            let outlines = loops
                .iter()
                .map(|line| geometry::outline(line, s.smoothing))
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
            self.paths(outlines, grid, &mut new_region, s.mode != "both")?;
        }
        Ok(())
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
    palette: Vec<u8>,
}

fn prepare(image: &RgbaImage, settings: &Settings) -> Result<Prepared, String> {
    let (w, h) = validate(image, settings)?;
    let indexed = quantize::analyze(image, settings)?;
    let order = layers(settings, &indexed.palette)?;
    let mut grid = Raster::new(&indexed, settings, w, h);
    grid.clean(settings.cleanup);
    let mut regions = grid.regions(indexed.palette.len())?;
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
    Ok(Prepared {
        grid,
        regions,
        order,
        palette: indexed.palette,
    })
}

/// Expose exactly the rings used for fill clipping, before stitch placement.
/// Region IDs are local to the source color and assigned by first visible cell
/// in row-major order. Hiding or reordering layers cannot renumber them.
pub fn trace(image: &RgbaImage, settings: &Settings) -> Result<Vec<Shape>, String> {
    let mut prepared = prepare(image, settings)?;
    trace_prepared(&mut prepared, settings)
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
    for layer in order.iter().filter(|l| l.enabled) {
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
            result.push(Shape {
                bounds: None,
                sewn: 0,
                source: layer.source,
                thread: layer.thread,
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
    prepared: Prepared,
    settings: &Settings,
    shapes: &mut [Shape],
) -> Result<(Plan, Vec<u8>), String> {
    let Prepared {
        mut grid,
        mut regions,
        order,
        palette,
    } = prepared;
    let mut plan = Plan {
        blocks: vec![],
        warnings: vec![],
    };
    let mut position = Point(0., 0.);
    let mut count = 0usize;
    for layer in order.iter().filter(|l| l.enabled) {
        let mut writer = Writer {
            stitches: vec![],
            pos: position,
            prev: None,
            body_start: 0,
            bean: false,
            max_len: settings.length,
            source: layer.source as u8,
        };
        let pending = &mut regions[layer.source];
        pending.retain(|r| !r.excluded);
        while !pending.is_empty() {
            let nearest = pending
                .iter()
                .take(512)
                .enumerate()
                .min_by(|(_, a), (_, b)| {
                    writer.pos.d2(a.center).total_cmp(&writer.pos.d2(b.center))
                })
                .unwrap()
                .0;
            let region = pending.swap_remove(nearest);
            let index = region.preview_index;
            let start = writer.stitches.len();
            writer.region(&mut grid, region, settings)?;
            writer.finish();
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
        add_layer(&mut plan, layer, writer.stitches)?;
    }
    if plan.blocks.is_empty() {
        return Err(
            "No stitches remain. Enable a color, reduce cleanup, or increase the design size."
                .into(),
        );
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
mod tests;
