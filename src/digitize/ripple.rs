//! Concentric rings clipped in stitch space. Intersect the actual straight
//! needle-to-needle chords, not ideal circles: a chord can cross a small hole
//! even when both its endpoints and the intervening arc clear that hole.
use super::{COMPLEX, MAX_COMMANDS, Point, Settings};
use std::f64::consts::TAU;

const EPS: f64 = 1e-8;

#[derive(Clone, Copy)]
struct Edge(Point, Point);

fn cross(a: Point, b: Point) -> f64 {
    a.0 * b.1 - a.1 * b.0
}

fn delta(a: Point, b: Point) -> Point {
    Point(a.0 - b.0, a.1 - b.1)
}

// Short vertical bands make clipping local. Bound both the index and the
// total number of edge tests for fragmented, nearly horizontal artwork.
struct Mask {
    low: Point,
    high: Point,
    bands: Vec<Vec<Edge>>,
    remaining: usize,
}

impl Mask {
    fn band(&self, y: f64) -> usize {
        (((y - self.low.1) / 2.) as usize).min(self.bands.len() - 1)
    }

    fn charge(&mut self, work: usize) -> Result<(), String> {
        self.remaining = self.remaining.checked_sub(work).ok_or(COMPLEX)?;
        Ok(())
    }

    fn contains(&mut self, p: Point) -> Result<bool, String> {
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

    fn chord(
        &mut self,
        a: Point,
        b: Point,
        cuts: &mut Vec<f64>,
        arcs: &mut Vec<Vec<Point>>,
    ) -> Result<(), String> {
        let (left, right) = (a.0.min(b.0), a.0.max(b.0));
        let (top, bottom) = (a.1.min(b.1), a.1.max(b.1));
        if right < self.low.0 || left > self.high.0 || bottom < self.low.1 || top > self.high.1 {
            return Ok(());
        }
        let d = delta(b, a);
        cuts.clear();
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
}

pub(super) fn fill(loops: &[Vec<Point>], s: &Settings) -> Result<Vec<Vec<Vec<Point>>>, String> {
    let mut low = Point(f64::INFINITY, f64::INFINITY);
    let mut high = Point(f64::NEG_INFINITY, f64::NEG_INFINITY);
    for &p in loops.iter().flatten() {
        low = Point(low.0.min(p.0), low.1.min(p.1));
        high = Point(high.0.max(p.0), high.1.max(p.1));
    }
    if high.0 <= low.0 || high.1 <= low.1 {
        return Ok(vec![]);
    }
    let center = low.lerp(high, 0.5);
    let mut mask = Mask {
        low,
        high,
        bands: vec![vec![]; ((high.1 - low.1) / 2.) as usize + 1],
        remaining: MAX_COMMANDS * 256,
    };
    let (mut near, mut far) = (f64::INFINITY, 0_f64);
    let mut indexed = 0;
    for ring in loops {
        for edge in ring.windows(2) {
            let (a, b) = (edge[0], edge[1]);
            let d = delta(b, a);
            let v = delta(center, a);
            let t = ((v.0 * d.0 + v.1 * d.1) / a.d2(b).max(1e-16)).clamp(0., 1.);
            near = near.min(center.dist(a.lerp(b, t)));
            far = far.max(center.dist(a)).max(center.dist(b));
            for i in mask.band(a.1.min(b.1))..=mask.band(a.1.max(b.1)) {
                indexed += 1;
                if indexed > MAX_COMMANDS * 4 {
                    return Err(COMPLEX.into());
                }
                mask.bands[i].push(Edge(a, b));
            }
        }
    }
    // A hollow shape may be much thinner than the requested spacing. Center
    // a ring in its occupied radial interval rather than skipping it entirely.
    if mask.contains(center)? {
        near = 0.;
    }
    if far - near < EPS {
        return Ok(vec![]);
    }
    let count = ((far - near) / s.spacing).round().max(1.) as usize;
    let first = (far + near - (count - 1) as f64 * s.spacing) * 0.5;
    let phase = s.angle.to_radians();
    let mut paths = vec![];
    let mut total = 0;
    let mut cuts = Vec::new();
    for i in 0..count {
        let r = first + i as f64 * s.spacing;
        // Limit chord sagitta on small rings independently of maximum stitch
        // length. A short closed ring still gets at least four distinct points.
        let sag = (s.spacing * 0.22).min(0.13).min((far - near) * 0.18);
        let step = s.length.min((8. * sag * r).sqrt());
        let n = ((TAU * r / step).ceil() as usize).max(4);
        mask.charge(n)?;
        if n > MAX_COMMANDS {
            return Err(COMPLEX.into());
        }
        let vertex = |k: usize| {
            let a = phase + TAU * (k % n) as f64 / n as f64;
            Point(center.0 + r * a.cos(), center.1 + r * a.sin())
        };
        let mut arcs = vec![];
        let mut a = vertex(0);
        for k in 1..=n {
            let b = vertex(k);
            mask.chord(a, b, &mut cuts, &mut arcs)?;
            a = b;
        }
        // Join across the phase seam only if it lies on a continuous arc.
        if arcs.len() > 1 && arcs.last().unwrap().last().unwrap().d2(arcs[0][0]) < EPS * EPS {
            let mut last = arcs.pop().unwrap();
            last.pop();
            last.append(&mut arcs[0]);
            arcs[0] = last;
        }
        for mut arc in arcs {
            let closed = arc[0].d2(*arc.last().unwrap()) < EPS * EPS;
            if closed {
                let start = arc[0];
                *arc.last_mut().unwrap() = start;
            } else {
                if arc.len() > 2 && arc[0].dist(arc[1]) < 0.2 {
                    arc.remove(0);
                }
                let len = arc.len();
                if len > 2 && arc[len - 1].dist(arc[len - 2]) < 0.2 {
                    arc.pop();
                }
                if arc.len() == 2 && arc[0].dist(arc[1]) < 0.19 {
                    continue;
                }
            }
            total += arc.len();
            if total > MAX_COMMANDS {
                return Err(COMPLEX.into());
            }
            // Let the route planner check travel across every clipped gap.
            paths.push(vec![arc]);
        }
    }
    Ok(paths)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn square(r: f64) -> Vec<Point> {
        vec![
            Point(-r, -r),
            Point(r, -r),
            Point(r, r),
            Point(-r, r),
            Point(-r, -r),
        ]
    }

    #[test]
    fn rings_are_closed_and_angle_selects_the_seam() {
        let mut settings = Settings {
            spacing: 0.6,
            length: 1.2,
            ..Settings::default()
        };
        let loops = [square(9.)];
        let first = fill(&loops, &settings).unwrap();
        let ring = &first[0][0];
        assert!(ring.len() >= 5);
        assert!(ring[0].d2(*ring.last().unwrap()) < EPS);
        assert!(ring[0].0 > 0. && ring[0].1.abs() < EPS);
        let next = first[1][0][0];
        assert!((next.0 - ring[0].0 - settings.spacing).abs() < EPS);
        settings.angle = 90.;
        let rotated = fill(&loops, &settings).unwrap();
        assert!(rotated[0][0][0].0.abs() < EPS && rotated[0][0][0].1 > 0.);
    }

    #[test]
    fn clipped_stitch_segments_do_not_cross_voids() {
        let loops = [square(11.), square(4.)];
        for angle in [0., 31., 90., 135.] {
            let s = Settings {
                spacing: 0.4,
                length: 5.,
                angle,
                ..Settings::default()
            };
            let paths = fill(&loops, &s).unwrap();
            assert!(!paths.is_empty());
            for group in paths {
                assert_eq!(group.len(), 1);
                for edge in group[0].windows(2) {
                    assert!(edge[0].dist(edge[1]) <= s.length + EPS);
                    for t in 0..=10 {
                        let p = edge[0].lerp(edge[1], t as f64 / 10.);
                        let r = p.0.abs().max(p.1.abs());
                        assert!((4. - EPS..=11. + EPS).contains(&r));
                    }
                }
            }
        }
    }

    #[test]
    fn small_islands_survive_wide_spacing() {
        let s = Settings {
            spacing: 1.5,
            ..Settings::default()
        };
        let result = fill(&[square(0.28)], &s).unwrap();
        assert_eq!(result.len(), 1);
        assert!(result[0][0].len() >= 5);
        assert!(fill(&[], &s).unwrap().is_empty());
    }
}
