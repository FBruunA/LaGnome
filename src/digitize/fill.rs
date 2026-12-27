//! Rotate regions into scanline space. Pair crossings by the even/odd rule
//! and link overlapping intervals into alternating ribbons. Branches become
//! separate ribbons, avoiding long horizontal stitches over holes.
use super::*;

#[derive(Clone, Copy)]
struct Span {
    lo: f64,
    hi: f64,
    row: usize,
}

#[derive(Clone, Copy)]
struct Axes(f64, f64);
impl Axes {
    fn project(self, p: Point) -> Point {
        Point(p.0 * self.0 + p.1 * self.1, p.1 * self.0 - p.0 * self.1)
    }
    fn unproject(self, u: f64, v: f64) -> Point {
        Point(u * self.0 - v * self.1, v * self.0 + u * self.1)
    }
}

/// Piecewise-linear shear in the angle plane. Every bend is a knot on
/// both the clipping edges and the generated rows. Inverting the shear
/// therefore keeps each stitch inside the original polygon, including holes.
#[derive(Clone, Copy)]
enum Motif {
    Wave,
    Zigzag,
    Scallop,
    // Alternate reflected rows. Each flat segment forms the top of
    // one open hexagon and faces the bottom of the next row of cells.
    Honeycomb(f64),
}

#[derive(Clone, Copy)]
struct Bend {
    pitch: f64,
    motif: Motif,
}
impl Bend {
    fn height(self, k: i32) -> f64 {
        match self.motif {
            Motif::Wave => (k as f64 * std::f64::consts::FRAC_PI_4).sin() * self.pitch * 0.78,
            Motif::Zigzag => self.pitch * if k % 2 == 0 { 0.44 } else { -0.44 },
            Motif::Scallop => {
                // A cusp followed by a rounded arch. Use Euclidean remainder
                // to continue the motif without a seam across the hoop center.
                const ARCH: [f64; 6] = [1., -0.12, -0.64, -0.8, -0.64, -0.12];
                self.pitch * ARCH[k.rem_euclid(6) as usize]
            }
            Motif::Honeycomb(sign) => {
                let half = self.pitch * 3_f64.sqrt() * 0.5;
                sign * if (2..=4).contains(&k.rem_euclid(6)) {
                    half
                } else {
                    -half
                }
            }
        }
    }
    fn offset(self, u: f64) -> f64 {
        let i = u / self.pitch;
        let k = i.floor() as i32;
        let t = i - k as f64;
        (1. - t) * self.height(k) + t * self.height(k + 1)
    }
    fn clip_space(self, loops: &[Vec<Point>], axes: Axes) -> Result<Vec<Vec<Point>>, String> {
        let mut output = Vec::with_capacity(loops.len());
        let mut count = 0;
        for ring in loops {
            let mut path = vec![];
            for edge in ring.windows(2) {
                let a = axes.project(edge[0]);
                let b = axes.project(edge[1]);
                path.push(Point(a.0, a.1 - self.offset(a.0)));
                let forward = b.0 > a.0;
                let lo = (a.0.min(b.0) / self.pitch).floor() as i32 + 1;
                let hi = (a.0.max(b.0) / self.pitch).ceil() as i32;
                for i in lo..hi {
                    let k = if forward { i } else { hi - 1 - (i - lo) };
                    let u = k as f64 * self.pitch;
                    let t = (u - a.0) / (b.0 - a.0);
                    if t > 0. && t < 1. {
                        path.push(Point(u, a.1 + (b.1 - a.1) * t - self.height(k)));
                    }
                }
                if path.len() + count > MAX_COMMANDS * 2 {
                    return Err(COMPLEX.into());
                }
            }
            if !path.is_empty() {
                path.push(path[0]);
                count += path.len();
                output.push(path);
            }
        }
        Ok(output)
    }
    fn row(self, span: Span, v: f64, axes: Axes) -> Vec<Point> {
        let mut path = vec![axes.unproject(span.lo, v + self.offset(span.lo))];
        let lo = (span.lo / self.pitch).floor() as i32 + 1;
        let hi = (span.hi / self.pitch).ceil() as i32;
        for k in lo..hi {
            // Honeycomb flats span two knots. Their midpoint is not a turn
            // and the full side already fits one stitch.
            if matches!(self.motif, Motif::Honeycomb(_)) && k % 3 == 0 {
                continue;
            }
            let u = k as f64 * self.pitch;
            if u > span.lo + 1e-8 && u < span.hi - 1e-8 {
                path.push(axes.unproject(u, v + self.height(k)));
            }
        }
        path.push(axes.unproject(span.hi, v + self.offset(span.hi)));
        // Avoid tiny clipped fragments at the start and end. Retain the
        // actual bends, never replace a peak with a shortcut over a void.
        if path.len() > 2 && path[0].dist(path[1]) < 0.24 {
            path.remove(0);
        }
        let n = path.len();
        if n > 2 && path[n - 1].dist(path[n - 2]) < 0.24 {
            path.pop();
        }
        path
    }
}

/// Grain changes direction through the field, Herringbone doubles back
/// before each diagonal, and Steps turns vertically. A single shear cannot
/// represent these motifs. Generate each continuous ribbon in its own axes
/// and clip its actual needle segments at every edge.
fn ribbons_with_turns(
    source: &[Vec<Point>],
    s: &Settings,
    axes: Axes,
    scale: f64,
) -> Result<Vec<Vec<Vec<Point>>>, String> {
    let projected: Vec<Vec<_>> = source
        .iter()
        .map(|line| line.iter().map(|&p| axes.project(p)).collect())
        .collect();
    let Some(mut mask) = clip::Mask::new(&projected)? else {
        return Ok(vec![]);
    };
    let grain = s.pattern == "grain";
    let crossed = s.pattern == "herringbone";
    let (pitch, reach, tile) = match s.pattern.as_str() {
        "grain" => ((0.72 * s.length).min(1.7) * scale, 1.75, 1.),
        "herringbone" => (((0.49 * s.length).min(1.6) * scale).max(0.55), 0.62, 1.8),
        _ => (((0.52 * s.length).min(1.8) * scale).max(0.46), 0.60, 2.),
    };
    let height = mask.high.1 - mask.low.1;
    let (radius, row_spacing, count) = if grain {
        let step = s.spacing * 1.08;
        // Generate beyond the bounding box so the outer curves still meet
        // all sides of the zone. The field amplitude is bounded by reach.
        (
            0.,
            step,
            ((height + 2. * pitch * reach) / step).ceil() as usize,
        )
    } else {
        let r = (pitch * reach).min(height * 0.42);
        if r < 0.12 {
            return Ok(vec![]);
        }
        let step = 2. * r + s.spacing;
        (
            r,
            step,
            ((height + s.spacing) / step).floor().max(1.) as usize,
        )
    };
    let first = (mask.low.1 + mask.high.1 - (count - 1) as f64 * row_spacing) * 0.5;
    let center = mask.low.lerp(mask.high, 0.5);
    let repeat = pitch * tile;
    let mut groups = Vec::new();
    let mut cuts = Vec::new();
    let mut total = 0;
    for row in 0..count {
        let y = first + row as f64 * row_spacing;
        let phase = if grain {
            center.0
        } else if row.is_multiple_of(2) {
            0.
        } else {
            repeat * 0.5
        };
        let begin = ((mask.low.0 - phase) / repeat).floor() as i32 - 1;
        let end = ((mask.high.0 - phase) / repeat).ceil() as i32;
        let mut arcs = vec![];
        mask.charge(4 * (end - begin) as usize)?;
        for k in begin..end {
            let x = k as f64 * repeat + phase;
            if grain {
                // Two counter-moving waves and a short secondary bend.
                // The derivative in v stays below 0.18 in magnitude. With
                // common x knots even the straight chords cannot cross.
                let point = |u: f64| {
                    let t = (u - center.0) / pitch;
                    let v = (y - center.1) / pitch;
                    Point(
                        u,
                        y + pitch
                            * (1.08 * (0.40 * t + 0.11 * v).sin()
                                + 0.48 * (0.61 * t - 0.09 * v + 0.8).sin()
                                + 0.19 * (1.08 * t + 0.07 * v - 0.45).sin()),
                    )
                };
                mask.chord(point(x), point(x + pitch), &mut cuts, &mut arcs)?;
                continue;
            }
            let mut start = Point(x, y + radius);
            let turns = if crossed {
                [
                    (1.5, -radius),
                    (0.9, -radius),
                    (2.4, radius),
                    (tile, radius),
                ]
            } else {
                [(1., radius), (1., -radius), (tile, -radius), (tile, radius)]
            };
            for (dx, dy) in turns {
                let next = Point(x + pitch * dx, y + dy);
                mask.chord(start, next, &mut cuts, &mut arcs)?;
                start = next;
            }
        }
        for mut arc in arcs {
            if arc.len() > 2 && arc[0].dist(arc[1]) < 0.24 {
                arc.remove(0);
            }
            let n = arc.len();
            if n > 2 && arc[n - 1].dist(arc[n - 2]) < 0.24 {
                arc.pop();
            }
            if arc.len() == 2 && arc[0].dist(arc[1]) < 0.3 {
                continue;
            }
            total += arc.len();
            if total > MAX_COMMANDS {
                return Err(COMPLEX.into());
            }
            for p in &mut arc {
                *p = axes.unproject(p.0, p.1);
            }
            groups.push(vec![arc]);
        }
    }
    Ok(groups)
}

fn ribbons(rows: Vec<Vec<f64>>, inset: f64) -> Vec<Vec<Span>> {
    let mut chains: Vec<Vec<Span>> = vec![];
    let mut prev: Vec<(Span, usize)> = vec![];
    for (row, mut hits) in rows.into_iter().enumerate() {
        hits.sort_unstable_by(f64::total_cmp);
        let mut current = vec![];
        let mut first = 0;
        for pair in hits.as_chunks::<2>().0 {
            let lo = pair[0] + inset;
            let hi = pair[1] - inset;
            if hi - lo < 0.32 {
                continue;
            }
            let span = Span { lo, hi, row };
            while first < prev.len() && prev[first].0.hi < lo {
                first += 1;
            }
            let mut choice = None;
            let mut overlap = 0.;
            for (j, &(p, _)) in prev.iter().enumerate().skip(first) {
                if p.lo > hi {
                    break;
                }
                let width = p.hi.min(hi) - p.lo.max(lo);
                if width > overlap {
                    overlap = width;
                    choice = Some(j);
                }
            }
            let chain = if let Some(j) = choice {
                first = j + 1;
                prev[j].1
            } else {
                chains.push(Vec::new());
                chains.len() - 1
            };
            chains[chain].push(span);
            current.push((span, chain));
        }
        prev = current;
    }
    chains
}

pub(super) fn fill(
    loops: &[Vec<Point>],
    s: &Settings,
    underlay: bool,
) -> Result<Vec<Vec<Vec<Point>>>, String> {
    if s.pattern == "ripple" && !underlay {
        return ripple::fill(loops, s);
    }
    pass(loops, s, underlay, 0)
}

pub(super) fn hatch(loops: &[Vec<Point>], s: &Settings) -> Result<Vec<Vec<Vec<Point>>>, String> {
    pass(loops, s, false, 1)
}

pub(super) fn lattice(loops: &[Vec<Point>], s: &Settings) -> Result<Vec<Vec<Vec<Point>>>, String> {
    pass(loops, s, false, 2)
}

fn pass(
    source: &[Vec<Point>],
    s: &Settings,
    underlay: bool,
    pass_index: usize,
) -> Result<Vec<Vec<Vec<Point>>>, String> {
    let second = pass_index == 1;
    let lattice = !underlay && s.pattern == "lattice";
    let cross = matches!(s.pattern.as_str(), "crosshatch" | "diamond");
    let offset = if lattice {
        [0., 60., -60.][pass_index]
    } else if !underlay && s.pattern == "diamond" {
        if second { 30. } else { -30. }
    } else if underlay && s.pattern == "crosshatch" {
        45.
    } else if underlay || second {
        90.
    } else {
        0.
    };
    let angle = (s.angle + offset).to_radians();
    // Exact axis directions keep horizontal edges on a single side of
    // the half-open crossing test, even when a row hits a corner.
    let snap = |value: f64| if value.abs() < 1e-12 { 0. } else { value };
    let axes = Axes(snap(angle.cos()), snap(angle.sin()));
    let scale = f64::from(s.scale) / 100.;
    if !underlay && matches!(s.pattern.as_str(), "grain" | "herringbone" | "steps") {
        return ribbons_with_turns(source, s, axes, scale);
    }
    let bend = if underlay {
        None
    } else {
        match s.pattern.as_str() {
            "wave" => Some(Bend {
                pitch: (0.83 * s.length).min(1.75) * scale,
                motif: Motif::Wave,
            }),
            "zigzag" => Some(Bend {
                pitch: 0.73 * s.length * scale,
                motif: Motif::Zigzag,
            }),
            "scallop" => Some(Bend {
                pitch: (0.65 * s.length).min(1.52) * scale,
                motif: Motif::Scallop,
            }),
            "honeycomb" => Some(Bend {
                pitch: ((0.5 * s.length).min(1.38).min(0.5 + 1.35 * s.spacing) * scale).max(0.42),
                motif: Motif::Honeycomb(1.),
            }),
            _ => None,
        }
    };
    let alternate = bend.and_then(|b| {
        matches!(b.motif, Motif::Honeycomb(_)).then_some(Bend {
            motif: Motif::Honeycomb(-1.),
            ..b
        })
    });
    let reflected = alternate.map(|b| b.clip_space(source, axes)).transpose()?;
    let warped;
    let (loops, projection) = if let Some(shape) = bend {
        warped = shape.clip_space(source, axes)?;
        (warped.as_slice(), Axes(1., 0.))
    } else {
        (source, axes)
    };
    let spacing = if underlay {
        (s.spacing * 3.).max(1.2)
    } else if lattice {
        (s.spacing * 4.2).max(1.6)
    } else if cross {
        (s.spacing * 2.7).max(1.)
    } else if s.pattern == "zigzag" {
        s.spacing * 1.35
    } else if s.pattern == "scallop" {
        s.spacing * 1.3
    } else if let Some(b) = alternate {
        // Leave the selected gap between neighboring flats. Reflecting
        // alternating rows keeps adjacent edges from double stitching.
        s.spacing + 3_f64.sqrt() * b.pitch
    } else {
        s.spacing
    };
    let inset = if underlay { 0.45 } else { 0. };
    let mut v_min = f64::INFINITY;
    let mut v_max = f64::NEG_INFINITY;
    for &p in loops.iter().chain(reflected.iter().flatten()).flatten() {
        let v = projection.project(p).1;
        v_min = v_min.min(v);
        v_max = v_max.max(v);
    }
    v_min += inset;
    v_max -= inset;
    if v_max - v_min < 0.16 {
        return Ok(vec![]);
    }
    let (count, first) = if lattice && v_max - v_min >= 1.5 * spacing {
        // The three projected coordinates obey v0 = v1 + v2. Half-pitch
        // offsets produce open stars instead of three lines meeting at one
        // needle point. Align adjacent areas on the same lattice.
        let first = ((v_min / spacing - 0.5 + 1e-10).ceil() + 0.5) * spacing;
        (((v_max - first) / spacing - 1e-10).ceil() as usize, first)
    } else {
        let count = ((v_max - v_min) / spacing).round().max(1.) as usize;
        (count, (v_min + v_max - (count - 1) as f64 * spacing) * 0.5)
    };
    let mut rows = vec![vec![]; count];
    let mut total = 0usize;
    // Snap near-coincident projected vertices to the same half-open row.
    // In particular a diagonal can become exactly horizontal after rotation.
    let index = |v: f64| (((v - first) / spacing) - 1e-10).ceil() as usize;
    // For alternating hexagons use the corresponding transformed boundary
    // for even and odd rows. Both families share a single ribbon planner.
    let mut collect = |paths: &[Vec<Point>], odd: bool| -> Result<(), String> {
        for path in paths {
            for edge in path.windows(2) {
                let (mut a, mut b) = (projection.project(edge[0]), projection.project(edge[1]));
                if a.1 > b.1 {
                    std::mem::swap(&mut a, &mut b);
                }
                if b.1 == a.1 {
                    continue;
                }
                // Half-open vertical range counts a vertex once at its crossing.
                let from = index(a.1);
                let to = index(b.1);
                for (i, hits) in rows.iter_mut().enumerate().take(to).skip(from) {
                    if alternate.is_some() && (i % 2 != 0) != odd {
                        continue;
                    }
                    let t = (first + i as f64 * spacing - a.1) / (b.1 - a.1);
                    hits.push(a.0 + t.clamp(0., 1.) * (b.0 - a.0));
                    total += 1;
                    if total > 2 * MAX_COMMANDS {
                        return Err(COMPLEX.into());
                    }
                }
            }
        }
        Ok(())
    };
    collect(loops, false)?;
    if let Some(other) = &reflected {
        collect(other, true)?;
    }

    if rows.iter().any(|r| !r.len().is_multiple_of(2)) {
        return Err(
            "A fill row crossed an open contour. Adjust the angle or increase cleanup.".into(),
        );
    }
    let mut paths = vec![];
    let mut points = 0;
    for chain in ribbons(rows, inset) {
        let mut group = Vec::new();
        // Compare both possible starting directions and favor the orientation
        // with shorter connections on nonparallel edges.
        let mut cost = [0., 0.];
        for (i, pair) in chain.windows(2).enumerate() {
            cost[i % 2] += (pair[0].hi - pair[1].hi).abs();
            cost[1 - i % 2] += (pair[0].lo - pair[1].lo).abs();
        }
        for (i, span) in chain.into_iter().enumerate() {
            let v = first + span.row as f64 * spacing;
            let shape = if span.row % 2 == 1 {
                alternate.or(bend)
            } else {
                bend
            };
            let mut path = if let Some(shape) = shape {
                shape.row(span, v, axes)
            } else {
                let mut path = Vec::new();
                path.push(axes.unproject(span.lo, v));
                // Four-row stagger. Keep a minimum end segment and share short
                // remainders with the preceding stitch instead of adding a sliver.
                let len = s.length;
                let phase = (span.row % 4) as f64 * 0.25 * len;
                let mut u = ((span.lo - phase) / len).floor() * len + phase + len;
                if u - span.lo < 0.42 {
                    u += len;
                    if span.hi - span.lo > len {
                        path.push(axes.unproject((span.lo + u) * 0.5, v));
                    }
                }
                while u < span.hi - 1e-7 {
                    if span.hi - u < 0.42 {
                        let last = axes.project(*path.last().unwrap()).0;
                        if span.hi - last > len {
                            path.push(axes.unproject((span.hi + last) * 0.5, v));
                        }
                    } else {
                        path.push(axes.unproject(u, v));
                    }
                    u += len;
                }
                path.push(axes.unproject(span.hi, v));
                path
            };
            if (i % 2 == 1) ^ (cost[1] < cost[0]) {
                path.reverse();
            }
            points += path.len();
            group.push(path);
            if points > MAX_COMMANDS {
                return Err(COMPLEX.into());
            }
        }
        if !group.is_empty() {
            paths.push(group);
        }
    }
    Ok(paths)
}
