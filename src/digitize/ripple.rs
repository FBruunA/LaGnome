//! Rings and continuous spirals clipped in stitch space. Intersect the actual
//! needle-to-needle chords, not ideal circles: a chord can cross a small hole
//! even when both its endpoints and the intervening arc clear that hole.
use super::{
    COMPLEX, MAX_COMMANDS, Point, Settings,
    clip::{EPS, Mask, delta},
};
use std::f64::consts::TAU;

pub(super) fn fill(loops: &[Vec<Point>], s: &Settings) -> Result<Vec<Vec<Vec<Point>>>, String> {
    let Some(mut mask) = Mask::new(loops)? else {
        return Ok(vec![]);
    };
    let center = mask.low.lerp(mask.high, 0.5);
    let (mut near, mut far) = (f64::INFINITY, 0_f64);
    for ring in loops {
        for edge in ring.windows(2) {
            let (a, b) = (edge[0], edge[1]);
            let d = delta(b, a);
            let v = delta(center, a);
            let t = ((v.0 * d.0 + v.1 * d.1) / a.d2(b).max(1e-16)).clamp(0., 1.);
            near = near.min(center.dist(a.lerp(b, t)));
            far = far.max(center.dist(a)).max(center.dist(b));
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
    // Connecting a stack of closed circles at the same angle makes a visible
    // spoke. Let each turn grow by one row spacing instead. Retain the old
    // closed path for existing projects and single-turn details.
    let spiral = s.adaptive_trace && count > 1;
    let growth = if spiral { s.spacing } else { 0. };
    let first = if spiral { near + 0.5 * growth } else { first };
    let phase = s.angle.to_radians();
    let mut paths = vec![];
    let mut total = 0;
    let mut cuts = Vec::new();
    let mut arcs = vec![];
    let mut intersections = 0;
    for i in 0..count {
        let r = first + i as f64 * s.spacing;
        // Limit chord sagitta on small rings independently of maximum stitch
        // length. A short closed ring still gets at least four distinct points.
        let sag = (s.spacing * 0.22).min(0.13).min((far - near) * 0.18);
        // Bound both angular and radial motion at the outside of a turn.
        let speed = if spiral {
            (r + growth).hypot(growth / TAU)
        } else {
            r
        };
        let step = s.length.min((8. * sag * speed).sqrt());
        let n = ((TAU * speed / step).ceil() as usize).max(4);
        mask.charge(n)?;
        if n > MAX_COMMANDS {
            return Err(COMPLEX.into());
        }
        let vertex = |k: usize| {
            let a = phase + TAU * (k % n) as f64 / n as f64;
            let r = r + growth * k as f64 / n as f64;
            Point(center.0 + r * a.cos(), center.1 + r * a.sin())
        };
        let mut a = vertex(0);
        for k in 1..=n {
            let b = vertex(k);
            mask.chord(a, b, &mut cuts, &mut arcs)?;
            if spiral {
                intersections += cuts.len();
                if intersections > MAX_COMMANDS * 2 {
                    return Err(COMPLEX.into());
                }
            }
            a = b;
        }
        if spiral && i + 1 < count {
            continue;
        }
        // Join across the phase seam only if it lies on a continuous arc.
        if !spiral
            && arcs.len() > 1
            && arcs.last().unwrap().last().unwrap().d2(arcs[0][0]) < EPS * EPS
        {
            let mut last = arcs.pop().unwrap();
            last.pop();
            last.append(&mut arcs[0]);
            arcs[0] = last;
        }
        for mut arc in arcs.drain(..) {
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
    fn new_traces_use_one_outward_path_without_radial_connectors() {
        let s = Settings {
            precise_trace: true,
            adaptive_trace: true,
            spacing: 0.6,
            length: 1.2,
            angle: 90.,
            ..Settings::default()
        };
        let result = fill(&[square(9.)], &s).unwrap();
        let arc = &result[0][0];
        let origin = Point(0., 0.);
        assert!(arc[0].0.abs() < EPS && arc[0].1 > 0.);
        assert!(arc.last().unwrap().dist(origin) >= 9. - EPS);
        for (i, pair) in arc.windows(2).enumerate() {
            let (a, b) = (pair[0], pair[1]);
            assert!(a.dist(b) <= s.length + EPS);
            if i + 2 == arc.len() {
                // The clipped endpoint can fall on the inward part of the
                // final straight chord, within the sagitta allowance.
                assert!(a.dist(origin) - b.dist(origin) < 0.13 + EPS);
            } else {
                assert!(a.dist(origin) < b.dist(origin));
            }
            // Every stitch advances angularly, never straight up a spoke.
            assert!(a.0 * b.1 - a.1 * b.0 > EPS);
        }
    }

    #[test]
    fn clipped_stitch_segments_do_not_cross_voids() {
        let loops = [square(11.), square(4.)];
        for (angle, adaptive_trace) in [0., 31., 90., 135.]
            .into_iter()
            .flat_map(|angle| [(angle, false), (angle, true)])
        {
            let s = Settings {
                precise_trace: adaptive_trace,
                adaptive_trace,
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
