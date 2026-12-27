//! Segment clipping for freeform embroidery paths and short thread travel.
//! Use fitted, even-odd vector contours at actual needle positions.
use super::{COMPLEX, MAX_COMMANDS, Point, geometry};

pub(super) const EPS: f64 = 1e-8;

#[derive(Clone, Copy)]
struct Edge(Point, Point);

fn cross(a: Point, b: Point) -> f64 {
    a.0 * b.1 - a.1 * b.0
}

pub(super) fn delta(a: Point, b: Point) -> Point {
    Point(a.0 - b.0, a.1 - b.1)
}

// Short vertical bands make clipping local. Bound both the index and the
// total number of edge tests for fragmented, nearly horizontal artwork.
pub(super) struct Mask {
    pub low: Point,
    pub high: Point,
    bands: Vec<Vec<Edge>>,
    remaining: usize,
}

impl Mask {
    fn band(&self, y: f64) -> usize {
        (((y - self.low.1) / 2.) as usize).min(self.bands.len() - 1)
    }

    pub fn charge(&mut self, work: usize) -> Result<(), String> {
        self.remaining = self.remaining.checked_sub(work).ok_or(COMPLEX)?;
        Ok(())
    }

    pub fn contains(&mut self, p: Point) -> Result<bool, String> {
        let i = self.band(p.1);
        self.charge(self.bands[i].len())?;
        let mut inside = false;
        for &Edge(a, b) in &self.bands[i] {
            if (a.1 > p.1) != (b.1 > p.1) && a.0 + (p.1 - a.1) * (b.0 - a.0) / (b.1 - a.1) > p.0 {
                inside = !inside;
            }
        }
        Ok(inside)
    }

    fn intersections(&mut self, a: Point, b: Point, cuts: &mut Vec<f64>) -> Result<(), String> {
        cuts.clear();
        let (left, right) = (a.0.min(b.0), a.0.max(b.0));
        let (top, bottom) = (a.1.min(b.1), a.1.max(b.1));
        if right < self.low.0 || left > self.high.0 || bottom < self.low.1 || top > self.high.1 {
            return Ok(());
        }
        let d = delta(b, a);
        cuts.extend([0., 1.]);
        for i in self.band(top)..=self.band(bottom) {
            self.charge(self.bands[i].len())?;
            for &Edge(p, q) in &self.bands[i] {
                if p.0.min(q.0) > right
                    || p.0.max(q.0) < left
                    || p.1.min(q.1) > bottom
                    || p.1.max(q.1) < top
                {
                    continue;
                }
                let e = delta(q, p);
                let determinant = cross(d, e);
                if determinant.abs() < 1e-12 {
                    continue;
                }
                let v = delta(p, a);
                let (t, u) = (cross(v, e) / determinant, cross(v, d) / determinant);
                if t > EPS && t < 1. - EPS && (-EPS..=1. + EPS).contains(&u) {
                    cuts.push(t);
                }
            }
        }
        cuts.sort_unstable_by(f64::total_cmp);
        cuts.dedup_by(|a, b| (*a - *b).abs() < EPS);
        Ok(())
    }

    /// Validate every segment between successive crossings. In particular,
    /// adjacent fill rows can straddle a slot narrower than the row spacing.
    /// Accept travel along an edge within half a machine increment. Even-odd
    /// containment alone would classify one side of a rectangle as outside.
    pub fn allows_link(&mut self, a: Point, b: Point, cuts: &mut Vec<f64>) -> Result<bool, String> {
        self.intersections(a, b, cuts)?;
        // Rotation can put both endpoints of a boundary link a few ulps
        // beyond the bounding box. Still test their distance to the edge.
        if cuts.is_empty() {
            cuts.extend([0., 1.]);
        }
        for pair in cuts.windows(2) {
            let mid = a.lerp(b, (pair[0] + pair[1]) * 0.5);
            if self.contains(mid)? {
                continue;
            }
            if !self.near_edge(mid)? {
                return Ok(false);
            }
            let distance = a.dist(b) * (pair[1] - pair[0]);
            let steps = (distance / 0.12).ceil() as usize;
            for k in 1..steps {
                let t = pair[0] + (pair[1] - pair[0]) * k as f64 / steps as f64;
                if !self.near_edge(a.lerp(b, t))? {
                    return Ok(false);
                }
            }
        }
        Ok(true)
    }

    fn near_edge(&mut self, p: Point) -> Result<bool, String> {
        const MARGIN: f64 = 0.05;
        for i in self.band(p.1 - MARGIN)..=self.band(p.1 + MARGIN) {
            self.charge(self.bands[i].len())?;
            if self.bands[i]
                .iter()
                .any(|&Edge(a, b)| geometry::deviation_squared(a, p, b) <= MARGIN * MARGIN)
            {
                return Ok(true);
            }
        }
        Ok(false)
    }

    pub fn chord(
        &mut self,
        a: Point,
        b: Point,
        cuts: &mut Vec<f64>,
        arcs: &mut Vec<Vec<Point>>,
    ) -> Result<(), String> {
        self.intersections(a, b, cuts)?;
        for pair in cuts.windows(2) {
            if !self.contains(a.lerp(b, (pair[0] + pair[1]) * 0.5))? {
                continue;
            }
            let start = a.lerp(b, pair[0]);
            let end = a.lerp(b, pair[1]);
            if let Some(path) = arcs.last_mut()
                && path.last().unwrap().d2(start) < EPS * EPS
            {
                path.push(end);
            } else {
                arcs.push(vec![start, end]);
            }
        }
        Ok(())
    }

    pub fn new(loops: &[Vec<Point>]) -> Result<Option<Self>, String> {
        let mut low = Point(f64::INFINITY, f64::INFINITY);
        let mut high = Point(f64::NEG_INFINITY, f64::NEG_INFINITY);
        for &p in loops.iter().flatten() {
            low = Point(low.0.min(p.0), low.1.min(p.1));
            high = Point(high.0.max(p.0), high.1.max(p.1));
        }
        if high.0 <= low.0 || high.1 <= low.1 {
            return Ok(None);
        }
        let mut mask = Mask {
            low,
            high,
            bands: vec![vec![]; ((high.1 - low.1) / 2.) as usize + 1],
            remaining: MAX_COMMANDS * 256,
        };
        let mut indexed = 0;
        for ring in loops {
            for edge in ring.windows(2) {
                let (a, b) = (edge[0], edge[1]);
                for i in mask.band(a.1.min(b.1))..=mask.band(a.1.max(b.1)) {
                    indexed += 1;
                    if indexed > MAX_COMMANDS * 4 {
                        return Err(COMPLEX.into());
                    }
                    mask.bands[i].push(Edge(a, b));
                }
            }
        }
        Ok(Some(mask))
    }
}
