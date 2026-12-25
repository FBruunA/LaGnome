//! Fit the visible boundary, leaving component labels and zone IDs intact.
//! At a junction each pair of colors shares a chain. Filter and simplify it
//! in a consistent direction so its two outlines coincide, even at holes.
use super::{EMPTY, Point, Raster, simplify};

pub(super) struct Filter {
    weights: Vec<f64>,
    sigma: f64,
    arm: usize,
}

impl Filter {
    pub(super) fn new(strength: u8, pixel: f64) -> Self {
        // One sample per raster edge (~0.18 mm). Low resolution imports can
        // have several edges per source pixel. Allow extra reach for those.
        let gain = f64::from(strength) / 100.;
        let sigma = (0.8 + 5.8 * gain.powf(1.35)) * (pixel * 0.35).clamp(1., 2.5);
        Self {
            weights: Self::kernel(sigma),
            sigma,
            arm: (pixel * 1.25).ceil().clamp(4., 24.) as usize,
        }
    }

    fn kernel(sigma: f64) -> Vec<f64> {
        // A wider, weaker subtractive Gaussian compensates for inward
        // motion of curved boundaries. Keep a little rounding at tight bends.
        let radius = (4.8 * sigma).ceil() as usize;
        let gaussian = |width: f64| {
            let mut kernel: Vec<_> = (1..=radius)
                .map(|k| (-0.5 * (k as f64 / width).powi(2)).exp())
                .collect();
            let sum = 1. + 2. * kernel.iter().sum::<f64>();
            for w in &mut kernel {
                *w /= sum;
            }
            kernel
        };
        let mut weights = gaussian(0.9 * sigma);
        for (w, broad) in weights.iter_mut().zip(gaussian(1.65 * sigma)) {
            *w += 0.35 * (*w - broad);
        }
        weights
    }

    pub(super) fn fit(&self, grid: &Raster, vertices: &[usize]) -> Vec<Point> {
        let n = vertices.len();
        let junctions: Vec<bool> = vertices.iter().map(|&v| grid.junction(v)).collect();
        let mut fixed = junctions.clone();
        let mut pins = Vec::new();
        // Keep intentional right angles. A single step across one source
        // pixel isn't evidence of a corner. Never look past a color junction.
        for (i, pin) in fixed.iter_mut().enumerate() {
            let at = |k| vertices[k % n];
            if !*pin
                && n >= 2 * self.arm
                && at(i + n - 1).abs_diff(at(i)) != at(i + 1).abs_diff(at(i))
            {
                let left = at(i + n - 1).abs_diff(at(i));
                let right = at(i + 1).abs_diff(at(i));
                *pin = (1..self.arm).all(|k| {
                    let a = (i + n - k) % n;
                    let b = (i + k) % n;
                    !junctions[a]
                        && !junctions[b]
                        && at(a + n - 1).abs_diff(at(a)) == left
                        && at(b + 1).abs_diff(at(b)) == right
                });
            }
            if *pin {
                pins.push(i);
            }
        }
        // With no landmarks only the simplifier needs a canonical seam. The
        // convolution itself wraps on both sides, including across this seam.
        if pins.is_empty() {
            pins.push((0..n).min_by_key(|&i| vertices[i]).unwrap());
        }
        pins.push(pins[0] + n);
        let mut result = Vec::new();
        let mut section = Vec::new();
        for pair in pins.windows(2) {
            let (start, end) = (pair[0], pair[1]);
            // Adjacent junctions are frequent in detailed multicolor art.
            if end == start + 1 {
                if result.is_empty() {
                    result.push(grid.point(vertices[start]));
                }
                result.push(grid.point(vertices[end % n]));
                continue;
            }
            let reversed = (vertices[start], vertices[(start + 1) % n])
                > (vertices[end % n], vertices[(end - 1) % n]);
            section.clear();
            // Limit reach on short chains and tiny islands. Use the same
            // budget for both sides of a shared color boundary.
            let small;
            let span = end - start;
            let closed = vertices[start] == vertices[end % n];
            let max_sigma = (span as f64 / if closed { 23. } else { 10. }).max(0.85);
            let weights = if max_sigma < self.sigma {
                small = Self::kernel(max_sigma);
                &small
            } else {
                &self.weights
            };
            for index in start..=end {
                let i = if reversed { start + end - index } else { index } % n;
                let here = vertices[i];
                let p = grid.point(here);
                if fixed[i] || (closed && span <= 16) {
                    section.push(p);
                    continue;
                }
                let (mut a, mut b) = (i, i);
                let mut offset = Point(0., 0.);
                let (mut lo, mut hi) = (p, p);
                for &weight in weights {
                    if !fixed[a] {
                        a = (a + n - 1) % n;
                    }
                    if !fixed[b] {
                        b = (b + 1) % n;
                    }
                    let (l, r) = (grid.point(vertices[a]), grid.point(vertices[b]));
                    lo = Point(lo.0.min(l.0).min(r.0), lo.1.min(l.1).min(r.1));
                    hi = Point(hi.0.max(l.0).max(r.0), hi.1.max(l.1).max(r.1));
                    offset.0 += ((l.0 - p.0) + (r.0 - p.0)) * weight;
                    offset.1 += ((l.1 - p.1) + (r.1 - p.1)) * weight;
                }
                // Do not overshoot a straight edge or the bounds of the art.
                section.push(Point(
                    (p.0 + offset.0).clamp(lo.0, hi.0),
                    (p.1 + offset.1).clamp(lo.1, hi.1),
                ));
            }
            // Fine tolerance here is for SVG and fill clipping. Needle
            // placement independently uses the coarser machine resolution.
            let mut curve = simplify(&section, 0.008);
            if reversed {
                curve.reverse();
            }
            if !result.is_empty() {
                result.pop();
            }
            result.extend(curve);
        }
        result
    }
}

impl Raster {
    fn label(&self, x: isize, y: isize) -> u8 {
        if (x as usize) < self.w && (y as usize) < self.h {
            self.labels[y as usize * self.w + x as usize]
        } else {
            EMPTY
        }
    }

    fn junction(&self, v: usize) -> bool {
        let x = (v % (self.w + 1)) as isize;
        let y = (v / (self.w + 1)) as isize;
        let a = self.label(x - 1, y - 1);
        let b = self.label(x, y - 1);
        let c = self.label(x, y);
        let d = self.label(x - 1, y);
        // Three-way material changes and diagonal, point-only contacts.
        u8::from(a != b) + u8::from(b != c) + u8::from(c != d) + u8::from(d != a) > 2
    }
}
