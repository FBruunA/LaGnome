//! Work in physical coordinates. Trace oriented boundaries for each 4-connected
//! region, including its holes. The same geometry drives outlines and fill.
use super::quantize::Indexed;
use super::*;
mod smooth;

pub(super) struct Region {
    pub cells: Vec<usize>,
    pub center: Point,
    pub excluded: bool,
    pub outlined: bool,
    pub replace_border: bool,
    pub zone: Option<usize>,
    pub preview_index: Option<usize>,
    pub traced: Option<Vec<Vec<Point>>>,
}

pub(super) struct Raster {
    w: usize,
    h: usize,
    dx: f64,
    dy: f64,
    origin: Point,
    labels: Vec<u8>,
    edges: Vec<u8>,
    filter: Option<smooth::Filter>,
}

impl Raster {
    pub fn new(image: &Indexed, s: &Settings, width: f64, height: f64) -> Self {
        let w = (width / 0.18).ceil().max(1.) as usize;
        let h = (height / 0.18).ceil().max(1.) as usize;
        let pixel = w.max(h) as f64 / image.w.max(image.h) as f64;
        let mut labels = Vec::with_capacity(w * h);
        for y in 0..h {
            for x in 0..w {
                // Reflect integer mask indices, then sample cell centers.
                // This gives exact quarter turns even when the center falls
                // precisely between two source pixels.
                let (u, v, sw, sh) = match s.rotation {
                    90 => (y, w - 1 - x, h, w),
                    180 => (w - 1 - x, h - 1 - y, w, h),
                    270 => (h - 1 - y, x, h, w),
                    _ => (x, y, w, h),
                };
                let u = if s.mirror { sw - 1 - u } else { u };
                let ix = (2 * u + 1) * image.w / (2 * sw);
                let iy = (2 * v + 1) * image.h / (2 * sh);
                let i = iy * image.w + ix;
                labels.push(image.pixels[i]);
            }
        }
        Self {
            w,
            h,
            dx: width / w as f64,
            dy: height / h as f64,
            origin: Point(-width / 2., -height / 2.),
            labels,
            edges: vec![0; (w + 1) * (h + 1)],
            filter: (s.smoothing > 0).then(|| smooth::Filter::new(s.smoothing, pixel)),
        }
    }

    fn component(&self, seed: usize, visited: &mut [bool], cells: &mut Vec<usize>) {
        cells.clear();
        cells.push(seed);
        visited[seed] = true;
        let mut head = 0;
        while head < cells.len() {
            for j in neighbors(cells[head], self.w, self.h) {
                if !visited[j] && self.labels[j] == self.labels[seed] {
                    cells.push(j);
                    visited[j] = true;
                }
            }
            head += 1;
        }
    }

    /// Remove small islands, replacing them with their predominant neighbor.
    /// A small hole inside a filled region is therefore closed as well.
    pub fn clean(&mut self, cutoff: f64) {
        // 12 foreground colors and one independently recoverable edge background.
        const TRANSPARENT: usize = 13;
        let area = cutoff.powi(2) / (self.dx * self.dy);
        if area <= 1. {
            return;
        }
        if cutoff >= 0.45 && self.w >= 3 && self.h >= 3 {
            let before = self.labels.clone();
            for y in 1..self.h - 1 {
                for x in 1..self.w - 1 {
                    let i = y * self.w + x;
                    let mut votes = [0u8; TRANSPARENT + 1];
                    for j in [i - self.w, i, i + self.w] {
                        for &v in &before[j - 1..=j + 1] {
                            votes[v.min(TRANSPARENT as u8) as usize] += 1;
                        }
                    }
                    // Strong majority only, to preserve thin lines.
                    if let Some(v) = votes.iter().position(|&n| n >= 7) {
                        self.labels[i] = if v == TRANSPARENT { EMPTY } else { v as u8 };
                    }
                }
            }
        }
        // Find every sub-threshold region before relabeling any of them.
        // Otherwise one small island can influence the next, making cleanup
        // depend on the scan direction (and therefore the mirror setting).
        let mut visited = vec![false; self.labels.len()];
        let mut remove = vec![false; self.labels.len()];
        let mut cells = vec![];
        for i in 0..self.labels.len() {
            if visited[i] {
                continue;
            }
            self.component(i, &mut visited, &mut cells);
            if cells.len() as f64 >= area {
                continue;
            }
            if self.labels[i] == EMPTY
                && cells.iter().any(|&j| {
                    j < self.w
                        || j + self.w >= self.labels.len()
                        || j.is_multiple_of(self.w)
                        || j % self.w + 1 == self.w
                })
            {
                // Transparent margins touching an edge are not enclosed holes.
                continue;
            }
            for &j in &cells {
                remove[j] = true;
            }
        }
        // Only surviving areas can absorb speckles. A cluster with no
        // surviving neighbors is dropped instead of exchanging labels.
        visited.fill(false);
        for i in 0..self.labels.len() {
            if !remove[i] || visited[i] {
                continue;
            }
            self.component(i, &mut visited, &mut cells);
            let mut votes = [0usize; TRANSPARENT + 1];
            for &j in &cells {
                let mut n = 0;
                for k in neighbors(j, self.w, self.h) {
                    if !remove[k] {
                        votes[self.labels[k].min(TRANSPARENT as u8) as usize] += 1;
                    }
                    n += 1;
                }
                votes[TRANSPARENT] += 4 - n;
            }
            let winner = votes.iter().enumerate().max_by_key(|&(_, v)| v).unwrap().0;
            let replacement = if winner == TRANSPARENT {
                EMPTY
            } else {
                winner as u8
            };
            for &j in &cells {
                self.labels[j] = replacement;
            }
        }
    }

    pub fn regions(&self, count: usize) -> Result<Vec<Vec<Region>>, String> {
        let mut by_color: Vec<Vec<Region>> = (0..count).map(|_| vec![]).collect();
        let mut visited = vec![false; self.labels.len()];
        let mut total = 0;
        for (i, &label) in self.labels.iter().enumerate() {
            if label == EMPTY || visited[i] {
                continue;
            }
            total += 1;
            if total > 24_000 {
                return Err(COMPLEX.into());
            }
            let mut cells = vec![];
            self.component(i, &mut visited, &mut cells);
            let mut center = Point(0., 0.);
            for &j in &cells {
                center.0 += (j % self.w) as f64 + 0.5;
                center.1 += (j / self.w) as f64 + 0.5;
            }
            center.0 = self.origin.0 + self.dx * center.0 / cells.len() as f64;
            center.1 = self.origin.1 + self.dy * center.1 / cells.len() as f64;
            by_color[label as usize].push(Region {
                cells,
                center,
                excluded: false,
                outlined: false,
                replace_border: false,
                zone: None,
                preview_index: None,
                traced: None,
            });
        }
        Ok(by_color)
    }

    /// Check short travel stitches against the original mask so a nearby
    /// disjoint island or hole doesn't acquire a visible connecting line.
    pub fn inside(&self, a: Point, b: Point, label: u8) -> bool {
        let n = (a.dist(b) / 0.12).ceil() as usize;
        for i in 1..n {
            let p = a.lerp(b, i as f64 / n as f64);
            let x = ((p.0 - self.origin.0) / self.dx).floor() as isize;
            let y = ((p.1 - self.origin.1) / self.dy).floor() as isize;
            // The fitted boundary can differ from its pixel mask by a fraction
            // of a cell. Permit a single-cell margin to avoid jump/tie cycles
            // around smooth, oblique contours.
            let x = x.clamp(0, self.w as isize - 1) as usize;
            let y = y.clamp(0, self.h as isize - 1) as usize;
            let j = y * self.w + x;
            if self.labels[j] != label
                && !neighbors(j, self.w, self.h).any(|k| self.labels[k] == label)
            {
                return false;
            }
        }
        true
    }

    /// Trace one joined silhouette after cleanup. Keep the original label grid
    /// unchanged for the fill and travel calculations on the source regions.
    pub fn outline_union(
        &mut self,
        regions: &mut [Vec<Region>],
    ) -> Result<Vec<Vec<Point>>, String> {
        let mut mask = vec![EMPTY; self.labels.len()];
        for region in regions.iter().flatten().filter(|r| r.outlined) {
            for &i in &region.cells {
                mask[i] = 0;
            }
        }
        // A whole island can hand its normal running border to the final pass.
        // Leave borders shared by neighboring colors intact to retain detail.
        for region in regions.iter_mut().flatten().filter(|r| r.outlined) {
            region.replace_border = !region.cells.iter().any(|&i| {
                neighbors(i, self.w, self.h)
                    .any(|j| mask[j] == 0 && self.labels[i] != self.labels[j])
            });
        }
        std::mem::swap(&mut self.labels, &mut mask);
        let cells = regions
            .iter()
            .flatten()
            .filter(|r| r.outlined)
            .flat_map(|r| &r.cells);
        let result = self.boundaries(cells);
        std::mem::swap(&mut self.labels, &mut mask);
        result
    }

    pub fn contours(&mut self, region: &Region) -> Result<Vec<Vec<Point>>, String> {
        self.boundaries(&region.cells)
    }

    fn boundaries<'a>(
        &mut self,
        cells: impl IntoIterator<Item = &'a usize>,
    ) -> Result<Vec<Vec<Point>>, String> {
        let stride = self.w + 1;
        let mut starts = Vec::new();
        // Direct each exposed edge clockwise around its cell. At a diagonal
        // contact, following a right turn separates the two touching loops.
        let mut add = |v: usize, d: u8| {
            self.edges[v] |= 1 << d;
            starts.push(v);
        };
        for &i in cells {
            let x = i % self.w;
            let y = i / self.w;
            let v = y * stride + x;
            let label = self.labels[i];
            if y == 0 || self.labels[i - self.w] != label {
                add(v, 0);
            }
            if x + 1 == self.w || self.labels[i + 1] != label {
                add(v + 1, 1);
            }
            if y + 1 == self.h || self.labels[i + self.w] != label {
                add(v + stride + 1, 2);
            }
            if x == 0 || self.labels[i - 1] != label {
                add(v + stride, 3);
            }
        }
        let mut paths = vec![];
        for start in starts {
            if self.edges[start] == 0 {
                continue;
            }
            let mut d = self.edges[start].trailing_zeros() as u8;
            let mut v = start;
            let mut vertices = vec![];
            loop {
                self.edges[v] &= !(1 << d);
                let next = match d {
                    0 => v + 1,
                    1 => v + stride,
                    2 => v - 1,
                    _ => v - stride,
                };
                // A smoothing kernel needs uniformly spaced points, even along
                // straight edges. Preserve the old corner order at zero.
                if self.filter.is_some() || self.edges[next] & (1 << d) == 0 || next == start {
                    vertices.push(next);
                }
                v = next;
                if v == start {
                    break;
                }
                d = [(d + 1) % 4, d, (d + 3) % 4]
                    .into_iter()
                    .find(|&k| self.edges[v] & (1 << k) != 0)
                    .ok_or("Could not trace a color boundary. Increase cleanup.")?;
            }
            if vertices.len() < 3 {
                continue;
            }
            let points = if let Some(filter) = &self.filter {
                filter.fit(self, &vertices)
            } else {
                let mut path: Vec<_> = vertices.into_iter().map(|v| self.point(v)).collect();
                path.push(path[0]);
                simplify(&path, 0.135)
            };
            if points.len() >= 4 {
                paths.push(points);
            }
            if paths.len() > 25_000 {
                return Err(COMPLEX.into());
            }
        }
        Ok(paths)
    }

    fn point(&self, v: usize) -> Point {
        Point(
            self.origin.0 + (v % (self.w + 1)) as f64 * self.dx,
            self.origin.1 + (v / (self.w + 1)) as f64 * self.dy,
        )
    }
}

/// Convert the finer SVG/fill geometry to a closed needle path. Preserve the
/// original tolerance and route at zero so existing stitch pins stay valid.
pub(super) fn outline(line: &[Point], smoothing: u8) -> Vec<Point> {
    if smoothing == 0 {
        return simplify(line, 0.22);
    }
    let mut path = simplify(line, 0.08);
    if path.len() <= 5 {
        return path;
    }
    // At a tight turn RDP can leave two penetrations a fraction of a
    // millimeter apart. Merge nearby points, provided the shortcut
    // stays within 0.16 mm. Preserve very small rings and the closing point.
    let last = path.len() - 1;
    let mut kept = 1;
    let mut skipped = false;
    for i in 1..last {
        let (a, b, c) = (path[kept - 1], path[i], path[i + 1]);
        if !skipped
            && kept + last - i > 4
            && (a.d2(b).min(b.d2(c)) < 0.32_f64.powi(2))
            && deviation_squared(a, b, c) < 0.16_f64.powi(2)
        {
            skipped = true;
            continue;
        }
        skipped = false;
        path[kept] = b;
        kept += 1;
    }
    path[kept] = path[0];
    path.truncate(kept + 1);
    path
}

pub(super) fn deviation_squared(a: Point, b: Point, c: Point) -> f64 {
    let t = ((b.0 - a.0) * (c.0 - a.0) + (b.1 - a.1) * (c.1 - a.1)) / a.d2(c).max(1.0e-12);
    b.d2(a.lerp(c, t.clamp(0., 1.)))
}

/// Iterative Ramer-Douglas-Peucker, with a work budget on pathological
/// sawtooth paths. In that case preserve the remaining vertices.
pub(super) fn simplify(line: &[Point], tolerance: f64) -> Vec<Point> {
    if line.len() <= 2 {
        return line.to_vec();
    }
    let mut keep = vec![false; line.len()];
    let last = line.len() - 1;
    keep[0] = true;
    keep[last] = true;
    let mut ranges = vec![(0, last)];
    let mut budget = 32 * line.len();
    while let Some((a, b)) = ranges.pop() {
        if budget < b - a {
            keep[a..=b].fill(true);
            continue;
        }
        budget -= b - a;
        let (p, q) = (line[a], line[b]);
        let mut limit = tolerance * tolerance;
        let mut split = None;
        for (i, &v) in line.iter().enumerate().take(b).skip(a + 1) {
            let d2 = deviation_squared(p, v, q);
            if d2 > limit {
                limit = d2;
                split = Some(i);
            }
        }
        if let Some(i) = split {
            keep[i] = true;
            ranges.extend([(a, i), (i, b)]);
        }
    }
    line.iter()
        .zip(keep)
        .filter_map(|(&p, k)| k.then_some(p))
        .collect()
}
