use super::*;
use image::Rgba;

const RED: Rgba<u8> = Rgba([255, 0, 0, 255]);
const BLACK: Rgba<u8> = Rgba([0, 0, 0, 255]);
const WHITE: Rgba<u8> = Rgba([255, 255, 255, 255]);
const CLEAR: Rgba<u8> = Rgba([0, 255, 0, 0]);

fn base() -> Settings {
    Settings {
        width: 24.,
        mode: "fill".into(),
        ..Settings::default()
    }
}
fn split() -> RgbaImage {
    RgbaImage::from_fn(30, 20, |x, _| if x < 20 { RED } else { BLACK })
}
fn solid() -> RgbaImage {
    RgbaImage::from_pixel(50, 50, RED)
}
fn layer(source: usize, thread: u8) -> Layer {
    Layer {
        source,
        thread,
        enabled: true,
        pause: false,
        stops: 0,
    }
}
fn count(plan: &Plan) -> usize {
    plan.blocks.iter().map(|b| b.stitches.len()).sum()
}
fn valid(s: &Settings, plan: &Plan) {
    let (w, h) = s.hoop.size();
    assert!(!plan.blocks.is_empty());
    for block in &plan.blocks {
        assert!(block.stitches[0].jump);
        assert!(block.stitches.iter().any(|p| !p.jump));
        for p in &block.stitches {
            assert!(p.x.abs() as f64 <= 5. * w && p.y.abs() as f64 <= 5. * h);
        }
        for pair in block.stitches.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            assert!(!(a.jump && b.jump));
            if !b.jump {
                let d = ((b.x - a.x) as f64).hypot((b.y - a.y) as f64);
                assert!(d > 0. && d <= 10. * s.length + 1.42, "length {}", d / 10.);
            }
        }
    }
}

#[test]
fn palette_stable_across_geometry_and_respects_budget() {
    let img = split();
    let mut s = base();
    let (plan, palette) = digitize(&img, &s).unwrap();
    assert_eq!(palette, [10, 1]);
    assert_eq!(plan.blocks.len(), 2);
    s.width = 10.;
    s.mirror = true;
    s.rotation = 270;
    s.cleanup = 2.2;
    assert_eq!(digitize(&img, &s).unwrap().1, palette);
    s.colors = 1;
    assert_eq!(digitize(&img, &s).unwrap().1.len(), 1);
}

#[test]
fn background_is_connected_and_alpha_is_respected() {
    let img = RgbaImage::from_fn(40, 40, |x, y| {
        if (10..30).contains(&x)
            && (10..30).contains(&y)
            && !((17..23).contains(&x) && (17..23).contains(&y))
        {
            BLACK
        } else {
            WHITE
        }
    });
    let s = Settings {
        background: true,
        ..base()
    };
    let (plan, palette) = digitize(&img, &s).unwrap();
    assert_eq!(palette, [1, 2], "the enclosed white hole survives");
    assert!(
        plan.blocks
            .iter()
            .flat_map(|b| &b.stitches)
            .all(|p| p.x.abs() <= 62 && p.y.abs() <= 62)
    );
    assert!(digitize(&RgbaImage::from_pixel(4, 4, CLEAR), &base()).is_err());
    assert!(digitize(&solid(), &s).is_err());
}

#[test]
fn mirror_then_clockwise_rotation_then_translate() {
    let img = RgbaImage::from_fn(20, 10, |x, y| if x < 10 && y < 5 { RED } else { CLEAR });
    let s = Settings {
        width: 20.,
        rotation: 90,
        mirror: true,
        x: 5.,
        y: -5.,
        mode: "outline".into(),
        ..base()
    };
    let (plan, palette) = digitize(&img, &s).unwrap();
    assert_eq!(palette, [10]);
    for p in &plan.blocks[0].stitches {
        assert!((49..=100).contains(&p.x) && (-51..=50).contains(&p.y));
    }
}

#[test]
fn reorder_map_disable_merge_and_pause() {
    let mut s = Settings {
        order: vec![layer(1, 2), layer(0, 5)],
        ..base()
    };
    let (p, _) = digitize(&split(), &s).unwrap();
    assert_eq!(
        p.blocks.iter().map(|b| b.thread).collect::<Vec<_>>(),
        [2, 5]
    );
    s.order[1].thread = 2;
    let (p, _) = digitize(&split(), &s).unwrap();
    assert_eq!(p.blocks.len(), 1);
    s.order[1].pause = true;
    s.order[1].stops = 3;
    let (p, _) = digitize(&split(), &s).unwrap();
    valid(&s, &p);
    assert_eq!(p.blocks.len(), 5);
    assert!(p.blocks.iter().all(|b| b.thread == 2));
    for pair in p.blocks[1..].windows(2) {
        let a = pair[0].stitches.last().unwrap();
        let b = pair[1].stitches[0];
        assert_eq!((a.x, a.y), (b.x, b.y));
    }
    s.order[0].enabled = false;
    assert_eq!(digitize(&split(), &s).unwrap().0.blocks.len(), 4);
    s.order[1].enabled = false;
    assert!(digitize(&split(), &s).is_err());
}

#[test]
fn modes_density_and_stagger_change_stitch_plan() {
    let s = base();
    let img = solid();
    let (plain, _) = digitize(&img, &s).unwrap();
    let (under, _) = digitize(
        &img,
        &Settings {
            underlay: true,
            ..s.clone()
        },
    )
    .unwrap();
    let (both, _) = digitize(
        &img,
        &Settings {
            mode: "both".into(),
            ..s.clone()
        },
    )
    .unwrap();
    let (outline, _) = digitize(
        &img,
        &Settings {
            mode: "outline".into(),
            ..s.clone()
        },
    )
    .unwrap();
    let (sparse, _) = digitize(
        &img,
        &Settings {
            spacing: 0.9,
            ..s.clone()
        },
    )
    .unwrap();
    for p in [&plain, &under, &both, &outline, &sparse] {
        valid(&s, p);
    }
    assert!(count(&plain) < count(&under));
    assert!(count(&outline) < count(&plain) && count(&plain) < count(&both));
    assert!(count(&sparse) * 3 < count(&plain) * 2);
    let st = &plain.blocks[0].stitches;
    assert_eq!(st.iter().filter(|s| s.jump).count(), 1);
    let interior: std::collections::BTreeSet<_> = st
        .iter()
        .filter(|p| p.x.abs() < 80)
        .map(|p| p.x.rem_euclid(30))
        .collect();
    assert!(interior.len() >= 4, "four stagger phases expected");
    assert!(
        outline.blocks[0]
            .stitches
            .iter()
            .all(|p| p.x.abs() == 120 || p.y.abs() == 120)
    );
}

#[test]
fn holes_and_disjoint_islands_are_not_sewn_over() {
    let img = RgbaImage::from_fn(80, 80, |x, y| {
        if (20..60).contains(&x) && (20..60).contains(&y) {
            CLEAR
        } else {
            RED
        }
    });
    for angle in [0., 37., 90., 135., 180.] {
        let s = Settings {
            angle,
            underlay: true,
            mode: "both".into(),
            ..base()
        };
        let (p, _) = digitize(&img, &s).unwrap();
        valid(&s, &p);
        for pair in p.blocks[0].stitches.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            if !b.jump {
                let x = (a.x + b.x) / 2;
                let y = (a.y + b.y) / 2;
                assert!(x.abs() >= 57 || y.abs() >= 57, "{angle}° {pair:?}");
            }
        }
    }
    let img = RgbaImage::from_fn(
        40,
        20,
        |x, _| if (14..26).contains(&x) { CLEAR } else { BLACK },
    );
    let (p, _) = digitize(&img, &base()).unwrap();
    assert_eq!(p.blocks[0].stitches.iter().filter(|s| s.jump).count(), 2);
}

#[test]
fn all_hoops_full_extent_and_invalid_settings() {
    for hoop in [Hoop::A, Hoop::B, Hoop::C] {
        let (w, h) = hoop.size();
        let img = RgbaImage::from_pixel(w as u32, h as u32, BLACK);
        let mut s = Settings {
            hoop,
            width: w,
            angle: 33.,
            mode: "both".into(),
            ..base()
        };
        let (p, _) = digitize(&img, &s).unwrap();
        valid(&s, &p);
        s.x = 0.1;
        assert!(digitize(&img, &s).is_err());
        s.x = f64::NAN;
        assert!(digitize(&img, &s).is_err());
    }
    for s in [
        Settings {
            length: 0.,
            ..base()
        },
        Settings {
            spacing: f64::INFINITY,
            ..base()
        },
        Settings {
            colors: 13,
            ..base()
        },
        Settings {
            order: vec![layer(0, 0)],
            ..base()
        },
        Settings {
            order: vec![layer(0, 1), layer(0, 1)],
            ..base()
        },
        Settings {
            order: vec![layer(3, 1)],
            ..base()
        },
    ] {
        assert!(digitize(&solid(), &s).is_err());
    }
}

#[test]
fn small_irregular_regions_are_deterministic() {
    for i in 0..12u32 {
        let mut seed = 3187 + i;
        let img = RgbaImage::from_fn(18, 19, |_, _| {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            [RED, BLACK, CLEAR, WHITE][(seed >> 30) as usize]
        });
        let s = Settings {
            width: 11.,
            cleanup: 0.,
            length: 1.,
            angle: i as f64 * 15.,
            spacing: 0.3,
            mode: "both".into(),
            underlay: true,
            ..base()
        };
        let (p, _) = digitize(&img, &s).unwrap();
        valid(&s, &p);
        assert_eq!(
            p.blocks[0].stitches,
            digitize(&img, &s).unwrap().0.blocks[0].stitches
        );
    }
}

#[test]
fn simple_curves_do_not_need_repeated_jumps() {
    let circle = RgbaImage::from_fn(540, 540, |x, y| {
        if (x as i32 - 270).pow(2) + (y as i32 - 270).pow(2) < 250 * 250 {
            RED
        } else {
            CLEAR
        }
    });
    let (p, _) = digitize(&circle, &Settings::default()).unwrap();
    assert!(p.blocks[0].stitches.iter().filter(|p| p.jump).count() <= 3);
}

#[test]
fn background_recommended_only_for_flat_opaque_art() {
    let logo = RgbaImage::from_fn(128, 128, |x, y| {
        if (20..110).contains(&x) && (20..110).contains(&y) {
            RED
        } else {
            WHITE
        }
    });
    assert!(recommend_background(&logo));
    assert!(!recommend_background(&solid()));
    let mut transparent = logo.clone();
    transparent.put_pixel(0, 0, CLEAR);
    assert!(!recommend_background(&transparent));
    let gradient = RgbaImage::from_fn(128, 128, |x, y| {
        if (10..118).contains(&x) && (10..118).contains(&y) {
            Rgba([(2 * x) as u8, (2 * y) as u8, (x + y) as u8, 255])
        } else {
            WHITE
        }
    });
    assert!(!recommend_background(&gradient));
}

#[test]
fn trace_matches_exclusions_holes_and_thread_selection() {
    let img = RgbaImage::from_fn(50, 20, |x, y| {
        if x < 16 && !((4..12).contains(&x) && (4..15).contains(&y)) || (20..35).contains(&x) {
            RED
        } else if x >= 40 {
            BLACK
        } else {
            CLEAR
        }
    });
    let mut s = Settings {
        order: vec![layer(1, 6), layer(0, 8)],
        ..base()
    };
    let raw = trace(&img, &s).unwrap();
    assert_eq!(raw.len(), 3);
    assert_eq!(raw[0].thread, 6);
    assert_eq!(raw[1].paths.len(), 2);
    assert_eq!(raw[1].region, 0);
    assert_eq!(raw[2].region, 1);
    for shape in &raw {
        for ring in &shape.paths {
            assert!(ring.len() >= 4);
            assert_eq!(ring.first(), ring.last());
        }
    }
    s.exclude = vec![[0, 0]];
    s.order[0].enabled = false;
    let traced = trace(&img, &s).unwrap();
    assert_eq!(traced.len(), 2);
    assert!(traced[0].excluded && !traced[1].excluded);
    assert_eq!(traced[1].paths, raw[2].paths);
    let (p, _) = digitize(&img, &s).unwrap();
    assert_eq!(p.blocks.len(), 1);
    assert!(p.blocks[0].stitches.iter().all(|p| p.x >= -26 && p.x <= 50));
    s.exclude.push([0, usize::MAX]);
    assert!(trace(&img, &s).is_err());
    assert!(digitize(&img, &s).is_err());
}

#[test]
fn placement_translates_without_redigitizing_the_route() {
    let img = RgbaImage::from_fn(29, 21, |x, y| {
        if (8..15).contains(&x) && y < 15 {
            CLEAR
        } else if x < 23 {
            RED
        } else {
            BLACK
        }
    });
    let mut s = Settings {
        width: 24.3,
        angle: 31.,
        mode: "both".into(),
        underlay: true,
        ..base()
    };
    let (a, _) = digitize(&img, &s).unwrap();
    let original = trace(&img, &s).unwrap();
    s.x = 12.7;
    s.y = -19.3;
    let (b, _) = digitize(&img, &s).unwrap();
    let moved = trace(&img, &s).unwrap();
    assert_eq!(count(&a), count(&b));
    for (a, b) in a.blocks.iter().zip(&b.blocks) {
        assert_eq!(a.stitches.len(), b.stitches.len());
        for (u, v) in a.stitches.iter().zip(&b.stitches) {
            assert_eq!((u.x + 127, u.y - 193, u.jump), (v.x, v.y, v.jump));
        }
    }
    assert_eq!(original.len(), moved.len());
    for (p, q) in original.iter().zip(&moved) {
        assert_eq!((p.source, p.region), (q.source, q.region));
        assert_eq!(p.paths.len(), q.paths.len());
        for (a, b) in p.paths.iter().zip(&q.paths) {
            assert_eq!(a.len(), b.len());
            for (u, v) in a.iter().zip(b) {
                assert!((u[0] + s.x - v[0]).abs() < 1e-8 && (u[1] + s.y - v[1]).abs() < 1e-8);
            }
        }
    }
}

#[test]
fn mirror_and_quarter_turns_preserve_sampling_at_half_cell_ties() {
    // The source is even while the target mask is odd in both dimensions.
    let img = RgbaImage::from_fn(4, 4, |x, y| if x < 2 && y < 2 { BLACK } else { CLEAR });
    let mut s = Settings {
        width: 3.0,
        cleanup: 0.,
        ..base()
    };
    let location = |s: &Settings| {
        let p = prepare(&img, s).unwrap();
        let r = &p.regions[0][0];
        let Point(mut x, y) = r.center;
        let (u, v) = match s.rotation {
            90 => (y, -x),
            180 => (-x, -y),
            270 => (-y, x),
            _ => (x, y),
        };
        x = if s.mirror { -u } else { u };
        (
            r.cells.len(),
            (x * 1000.).round() as i32,
            (v * 1000.).round() as i32,
        )
    };
    let expected = location(&s);
    for angle in [0, 90, 180, 270] {
        for mirror in [false, true] {
            s.rotation = angle;
            s.mirror = mirror;
            assert_eq!(location(&s), expected, "mirror={mirror}, rotation={angle}");
        }
    }
}

#[test]
fn all_three_by_three_masks_trace_their_opaque_cells() {
    use quantize::Indexed;
    for bits in 1..512usize {
        let indexed = Indexed {
            w: 3,
            h: 3,
            pixels: (0..9)
                .map(|k| if bits & (1 << k) != 0 { 0 } else { EMPTY })
                .collect(),
            palette: vec![1],
            background_source: None,
            colors_rgb: vec![[0, 0, 0]],
        };
        let mut raster = Raster::new(&indexed, &base(), 2.7, 2.7);
        let mut paths = Vec::new();
        for r in &raster.regions(1).unwrap()[0] {
            for path in raster.contours(r).unwrap() {
                assert!(path.len() >= 4 && path[0].d2(*path.last().unwrap()) == 0.);
                paths.push(path);
            }
        }
        for (k, &pixel) in indexed.pixels.iter().enumerate() {
            let x = (k % 3) as f64 * 0.9 - 0.9;
            let y = (k / 3) as f64 * 0.9 - 0.9;
            let mut inside = false;
            for edge in paths.iter().flat_map(|p| p.windows(2)) {
                let (a, b) = (edge[0], edge[1]);
                if (a.1 > y) != (b.1 > y) && a.0 + (b.0 - a.0) * (y - a.1) / (b.1 - a.1) > x {
                    inside = !inside;
                }
            }
            assert_eq!(inside, pixel == 0, "bits {bits:09b}, pixel {k}");
        }
    }
}

#[test]
fn outline_only_must_jump_between_outer_edge_and_nearby_hole() {
    // A visible diagonal shortcut across an otherwise empty outline is wrong.
    let img = RgbaImage::from_fn(40, 40, |x, y| {
        if (3..37).contains(&x) && (3..37).contains(&y) {
            CLEAR
        } else {
            BLACK
        }
    });
    let s = Settings {
        mode: "outline".into(),
        ..base()
    };
    let (p, _) = digitize(&img, &s).unwrap();
    let stitches = &p.blocks[0].stitches;
    assert_eq!(stitches.iter().filter(|pt| pt.jump).count(), 2);
    for pair in stitches.windows(2) {
        if !pair[1].jump {
            assert!(
                pair[0].x == pair[1].x || pair[0].y == pair[1].y,
                "off-contour {pair:?}"
            );
        }
    }
}

#[test]
fn single_thread_remap_preserves_regions_and_sewn_geometry() {
    let img = split();
    let mut s = base();
    let (original, _) = digitize(&img, &s).unwrap();
    s.order = vec![layer(0, 29), layer(1, 29)];
    let (mono, _) = digitize(&img, &s).unwrap();
    assert_eq!(mono.blocks.len(), 1);
    assert_eq!(mono.blocks[0].thread, 29);
    assert!(
        original
            .blocks
            .iter()
            .flat_map(|b| &b.stitches)
            .eq(mono.blocks[0].stitches.iter())
    );
    let traced = trace(&img, &s).unwrap();
    assert_eq!(traced.len(), 2);
    assert!(traced.iter().all(|p| p.thread == 29));
    s.order.clear();
    s.colors = 1;
    assert_eq!(trace(&img, &s).unwrap().len(), 1);
}

#[test]
fn fragmented_designs_fail_with_a_recoverable_complexity_message() {
    let checker = RgbaImage::from_fn(
        220,
        220,
        |x, y| if (x + y) % 2 == 0 { BLACK } else { CLEAR },
    );
    let s = Settings {
        width: 40.,
        cleanup: 0.,
        ..base()
    };
    assert_eq!(digitize(&checker, &s).unwrap_err(), COMPLEX);
    assert_eq!(trace(&checker, &s).unwrap_err(), COMPLEX);
    assert!(digitize(&solid(), &s).is_ok());
}

#[test]
fn cleanup_removes_small_adjacent_noise_without_spreading_it() {
    let img = RgbaImage::from_fn(12, 12, |x, y| {
        if (4..8).contains(&x) && (4..8).contains(&y) {
            if (x + y) % 2 == 0 { RED } else { BLACK }
        } else {
            CLEAR
        }
    });
    let s = Settings {
        width: 4.32,
        cleanup: 0.6,
        ..base()
    };
    assert!(trace(&img, &s).unwrap().is_empty());
}

#[test]
fn alpha_cutoff_and_border_crossings_do_not_leak_hidden_rgb() {
    let img = RgbaImage::from_fn(40, 40, |x, _| {
        if x < 20 {
            Rgba([0, 255, 0, 127])
        } else {
            Rgba([255, 0, 0, 128])
        }
    });
    let (plan, palette) = digitize(&img, &base()).unwrap();
    assert_eq!(palette, [10]);
    assert!(plan.blocks[0].stitches.iter().all(|s| s.x >= -1));
}

#[test]
fn fractional_frame_offsets_and_tiny_inputs_are_safe() {
    for size in [1., 1.1, 17.3, 49.8, 49.9, 49.91, 50.] {
        let img = RgbaImage::from_pixel(1, 1, BLACK);
        for sign in [-1., 1.] {
            let s = Settings {
                hoop: Hoop::C,
                width: size,
                x: sign * (50. - size) / 2.,
                y: -sign * (50. - size) / 2.,
                mode: "both".into(),
                ..base()
            };
            valid(&s, &digitize(&img, &s).unwrap().0);
        }
    }
    assert!(digitize(&RgbaImage::new(0, 0), &base()).is_err());
    let line = RgbaImage::from_pixel(2400, 1, BLACK);
    assert!(digitize(&line, &base()).is_err());
}

#[test]
fn nearly_uniform_jpeg_border_is_a_background_candidate() {
    // All values are clustered around a single color but distributed across
    // eight 5-bit histogram buckets, as can happen after compression.
    let img = RgbaImage::from_fn(160, 160, |x, y| {
        if (25..130).contains(&x) && (20..140).contains(&y) {
            RED
        } else {
            let hash = (x + y) % 8;
            Rgba([
                127 + (hash % 2) as u8,
                127 + ((hash / 2) % 2) as u8,
                127 + ((hash / 4) % 2) as u8,
                255,
            ])
        }
    });
    assert!(recommend_background(&img));
    let (_, palette) = digitize(
        &img,
        &Settings {
            background: true,
            ..base()
        },
    )
    .unwrap();
    assert_eq!(palette, [10]);
}

#[test]
fn cleanup_is_independent_of_left_to_right_scan_order() {
    let img = RgbaImage::from_fn(12, 12, |x, y| {
        if x < 4 {
            BLACK
        } else if x >= 8 {
            RED
        } else if (x + y) % 2 == 0 {
            CLEAR
        } else {
            WHITE
        }
    });
    let s = Settings {
        width: 4.32,
        cleanup: 0.6,
        ..base()
    };
    let a = prepare(&img, &s).unwrap();
    let b = prepare(&img, &Settings { mirror: true, ..s }).unwrap();
    let sizes = |p: &Prepared| {
        p.regions
            .iter()
            .map(|rs| rs.iter().map(|r| r.cells.len()).sum::<usize>())
            .collect::<Vec<_>>()
    };
    assert_eq!(sizes(&a), sizes(&b));
}

#[test]
fn combined_trace_matches_standalone_previews_and_machine_plan() {
    let img = RgbaImage::from_fn(81, 63, |x, y| {
        if (35..45).contains(&x) {
            CLEAR
        } else if (10..26).contains(&y) {
            BLACK
        } else {
            RED
        }
    });
    let mut s = Settings {
        width: 26.3,
        angle: 37.,
        x: 8.1,
        y: -11.3,
        mirror: true,
        rotation: 90,
        underlay: true,
        mode: "both".into(),
        order: vec![layer(1, 11), layer(0, 11)],
        exclude: vec![[0, 0]],
        ..base()
    };
    s.order[1].stops = 1;
    let (a, palette, shapes) = digitize_with_trace(&img, &s).unwrap();
    let (b, expected) = digitize(&img, &s).unwrap();
    assert_eq!(palette, expected);
    assert_eq!(
        serde_json::to_value(&a).unwrap(),
        serde_json::to_value(&b).unwrap()
    );
    assert_eq!(
        shapes.iter().map(|t| t.sewn).sum::<usize>(),
        a.blocks
            .iter()
            .flat_map(|b| &b.stitches)
            .filter(|p| !p.jump)
            .count()
    );
    assert!(
        shapes
            .iter()
            .all(|t| t.bounds.is_some() == (t.sewn > 0) && (!t.excluded || t.sewn == 0))
    );
    let mut geometry = shapes;
    for t in &mut geometry {
        t.sewn = 0;
        t.bounds = None;
    }
    assert_eq!(
        serde_json::to_value(geometry).unwrap(),
        serde_json::to_value(trace(&img, &s).unwrap()).unwrap()
    );
    assert!(crate::jef::validate(&a, s.hoop).is_ok());
}

#[test]
fn compressed_logo_recommends_removal_and_retains_foreground() {
    use image::{Rgb, RgbImage, codecs::jpeg::JpegEncoder};
    let img = RgbImage::from_fn(240, 150, |x, y| {
        if (60..175).contains(&x) && (22..125).contains(&y) {
            Rgb([245, 12, 23])
        } else {
            Rgb([249, 249, 249])
        }
    });
    let mut jpeg = vec![];
    JpegEncoder::new_with_quality(&mut jpeg, 75)
        .encode_image(&img)
        .unwrap();
    let decoded = image::load_from_memory(&jpeg).unwrap().to_rgba8();
    assert!(recommend_background(&decoded));
    let s = Settings {
        background: true,
        colors: 1,
        ..base()
    };
    let (p, _, shapes) = digitize_with_trace(&decoded, &s).unwrap();
    valid(&s, &p);
    assert!(!shapes.is_empty());
    assert!(
        p.blocks[0]
            .stitches
            .iter()
            .all(|s| s.x.abs() < 70 && s.y.abs() < 61)
    );
}

#[test]
fn twelve_colors_merge_to_one_without_losing_any_geometry() {
    let threads = crate::jef::chart();
    let img = RgbaImage::from_fn(120, 50, |x, _| {
        let [r, g, b] = threads[x as usize / 10].rgb;
        Rgba([r, g, b, 255])
    });
    let mut s = Settings {
        colors: 12,
        width: 60.,
        ..base()
    };
    let (original, palette, shapes) = digitize_with_trace(&img, &s).unwrap();
    assert_eq!(
        (original.blocks.len(), palette.len(), shapes.len()),
        (12, 12, 12)
    );
    crate::jef::validate(&original, s.hoop).unwrap();
    s.order = (0..12).map(|id| layer(id, 1)).collect();
    let (mono, _, traces) = digitize_with_trace(&img, &s).unwrap();
    assert_eq!(mono.blocks.len(), 1);
    assert_eq!(count(&mono), count(&original));
    assert!(traces.iter().all(|t| t.thread == 1));
    crate::jef::validate(&mono, s.hoop).unwrap();
    s.order.iter_mut().for_each(|l| l.pause = true);
    let (paused, _) = digitize(&img, &s).unwrap();
    assert_eq!(paused.blocks.len(), 12);
    crate::jef::validate(&paused, s.hoop).unwrap();
    s.order[0].stops = 1;
    let (too_many, _) = digitize(&img, &s).unwrap();
    assert_eq!(too_many.blocks.len(), 13);
    assert!(crate::jef::validate(&too_many, s.hoop).is_err());
}

#[test]
fn maximum_density_previews_but_does_not_export_over_capacity() {
    let img = RgbaImage::from_pixel(140, 200, BLACK);
    let s = Settings {
        hoop: Hoop::B,
        width: 140.,
        angle: 43.,
        length: 1.,
        spacing: 0.3,
        mode: "both".into(),
        underlay: true,
        ..base()
    };
    let (p, _, _) = digitize_with_trace(&img, &s).unwrap();
    valid(&s, &p);
    assert!(count(&p) > 64000 && count(&p) <= MAX_COMMANDS);
    assert!(crate::jef::validate(&p, s.hoop).is_err());
}

#[test]
fn tiny_isolated_run_does_not_repeat_both_ties_on_the_same_points() {
    let img = RgbaImage::from_fn(6, 3, |x, _| if (1..5).contains(&x) { RED } else { CLEAR });
    let s = Settings {
        width: 1.,
        spacing: 1.5,
        cleanup: 0.,
        ..base()
    };
    let (p, _) = digitize(&img, &s).unwrap();
    valid(&s, &p);
    assert!(count(&p) <= 4, "repeated ties: {:?}", p.blocks[0].stitches);
}

#[test]
fn command_budget_stops_excessively_fragmented_stitch_paths() {
    let img = RgbaImage::from_fn(140, 154, |x, y| if (x + y) % 2 == 0 { RED } else { BLACK });
    let s = Settings {
        hoop: Hoop::B,
        width: 140.,
        length: 1.,
        spacing: 0.3,
        cleanup: 0.,
        mode: "both".into(),
        ..base()
    };
    assert_eq!(digitize(&img, &s).unwrap_err(), COMPLEX);
}

#[test]
fn sweep_diagonal_boundaries_at_every_integer_angle() {
    let diamond = |r| {
        vec![
            Point(r, 0.),
            Point(0., r),
            Point(-r, 0.),
            Point(0., -r),
            Point(r, 0.),
        ]
    };
    let contours = [diamond(10.), diamond(4.)];
    for angle in 0..=180 {
        for underlay in [false, true] {
            let settings = Settings {
                angle: angle as f64,
                spacing: std::f64::consts::FRAC_1_SQRT_2,
                ..base()
            };
            let rows = fill::fill(&contours, &settings, underlay).unwrap();
            assert!(!rows.is_empty());
            for row in rows.iter().flatten() {
                for segment in row.windows(2) {
                    for t in [0., 0.25, 0.5, 0.75, 1.] {
                        let p = segment[0].lerp(segment[1], t);
                        let radius = p.0.abs() + p.1.abs();
                        assert!(
                            (3.99999..=10.00001).contains(&radius),
                            "angle {angle}, point {p:?}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn downscaled_rgba_ignores_hidden_saturated_pixels() {
    let img = RgbaImage::from_fn(2560, 256, |x, _| if x < 1279 { BLACK } else { CLEAR });
    let (p, palette, shapes) = digitize_with_trace(
        &img,
        &Settings {
            width: 120.,
            ..base()
        },
    )
    .unwrap();
    assert_eq!(palette, [1]);
    assert_eq!(shapes.len(), 1);
    assert!(p.blocks[0].stitches.iter().all(|s| s.x <= 1));
}

fn zone(region: usize, mode: &str, pattern: &str) -> Zone {
    Zone {
        overrides: None,
        source: 0,
        region,
        mode: mode.into(),
        pattern: pattern.into(),
        scale: 100,
        length: 1.2,
        spacing: 0.66,
        angle: 33.,
        underlay: true,
    }
}

#[test]
fn patterns_produce_distinct_machine_geometry_and_stay_inside_holes() {
    let img = RgbaImage::from_fn(80, 80, |x, y| {
        if (20..60).contains(&x) && (20..60).contains(&y) {
            CLEAR
        } else {
            RED
        }
    });
    let mut signatures = vec![];
    for pattern in FILL_PATTERNS {
        for (angle, length) in [(0., 3.), (45., 1.), (90., 5.), (163., 2.8)] {
            let s = Settings {
                pattern: pattern.into(),
                angle,
                length,
                underlay: angle > 0.,
                ..base()
            };
            let (plan, _) = digitize(&img, &s).unwrap();
            valid(&s, &plan);
            crate::jef::validate(&plan, s.hoop).unwrap();
            for pair in plan.blocks[0].stitches.windows(2) {
                if pair[1].jump {
                    continue;
                }
                let (a, b) = (pair[0], pair[1]);
                for i in 0..=4 {
                    let x = (a.x * (4 - i) + b.x * i) / 4;
                    let y = (a.y * (4 - i) + b.y * i) / 4;
                    assert!(
                        x.abs() >= 56 || y.abs() >= 56,
                        "{pattern}, {angle} degrees, {pair:?}"
                    );
                }
            }
            if angle == 0. {
                let st = plan.blocks[0].stitches.clone();
                assert!(!signatures.contains(&st));
                signatures.push(st);
            }
        }
    }
}

#[test]
fn curved_and_zigzag_patterns_use_alternating_peaks() {
    let ring = vec![
        Point(-25., -8.),
        Point(25., -8.),
        Point(25., 8.),
        Point(-25., 8.),
        Point(-25., -8.),
    ];
    for pattern in ["wave", "zigzag"] {
        let s = Settings {
            pattern: pattern.into(),
            ..base()
        };
        let groups = fill::fill(std::slice::from_ref(&ring), &s, false).unwrap();
        let row = groups.iter().flatten().max_by_key(|r| r.len()).unwrap();
        let peaks = row
            .windows(3)
            .filter(|p| (p[1].1 - p[0].1) * (p[2].1 - p[1].1) < 0.)
            .count();
        if pattern == "wave" {
            assert!(peaks >= 5 && peaks < row.len() / 2);
        } else {
            assert!(peaks >= row.len() - 3);
        }
        assert!(row.windows(2).all(|p| p[0].dist(p[1]) <= s.length + 1e-6));
    }
}

#[test]
fn crossed_fill_uses_two_perpendicular_open_passes() {
    let s = Settings {
        pattern: "crosshatch".into(),
        ..base()
    };
    let (p, _) = digitize(&solid(), &s).unwrap();
    let mut horizontal = 0;
    let mut vertical = 0;
    for pair in p.blocks[0].stitches.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        if !b.jump {
            horizontal += usize::from((a.x - b.x).abs() >= 20 && a.y == b.y);
            vertical += usize::from((a.y - b.y).abs() >= 20 && a.x == b.x);
        }
    }
    assert!(horizontal > 80 && vertical > 80);
}

#[test]
fn bean_reinforces_every_segment_even_on_subdivided_edges() {
    let s = Settings {
        mode: "bean".into(),
        length: 1.7,
        ..base()
    };
    let (p, _) = digitize(&solid(), &s).unwrap();
    valid(&s, &p);
    let st = &p.blocks[0].stitches;
    assert_eq!((st.len() - 1) % 3, 0);
    assert_eq!(st.iter().filter(|p| p.jump).count(), 1);
    for pass in st.windows(4).step_by(3) {
        assert_eq!((pass[0].x, pass[0].y), (pass[2].x, pass[2].y));
        assert_eq!(pass[1], pass[3]);
        assert!(pass.iter().all(|p| p.x.abs() == 120 || p.y.abs() == 120));
    }
}

#[test]
fn zones_are_local_to_trace_ids_and_do_not_change_neighbors() {
    let img = RgbaImage::from_fn(
        60,
        30,
        |x, _| if (21..34).contains(&x) { CLEAR } else { BLACK },
    );
    let mut s = base();
    let (a, _, traces) = digitize_with_trace(&img, &s).unwrap();
    let left = |p: &Plan| {
        p.blocks[0]
            .stitches
            .iter()
            .copied()
            .filter(|s| s.x < 0)
            .collect::<Vec<_>>()
    };
    s.zones = vec![zone(1, "bean", "tatami")];
    let (b, _, changed) = digitize_with_trace(&img, &s).unwrap();
    assert_eq!(left(&a), left(&b));
    assert_ne!(count(&a), count(&b));
    assert_eq!(traces[0].sewn, changed[0].sewn);
    assert_eq!(traces[0].bounds, changed[0].bounds);
    assert_ne!(traces[1].sewn, changed[1].sewn);
    let geometry = |rows: Vec<Shape>| {
        rows.into_iter()
            .map(|r| (r.source, r.region, r.excluded, r.thread, r.paths))
            .collect::<Vec<_>>()
    };
    assert_eq!(geometry(traces), geometry(changed));
    for pair in b.blocks[0].stitches.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        if b.x > 0 && !b.jump {
            assert!(((a.x - b.x) as f64).hypot((a.y - b.y) as f64) <= 13.42);
        }
    }
    s.zones.push(zone(0, "both", "wave"));
    let (c, _) = digitize(&img, &s).unwrap();
    assert_ne!(left(&b), left(&c));
    s.exclude.push([0, 1]);
    let (d, _, regions) = digitize_with_trace(&img, &s).unwrap();
    assert!(d.blocks[0].stitches.iter().all(|p| p.x < 0));
    assert!(regions[1].excluded);
    assert_eq!(left(&d), left(&c));
}

#[test]
fn local_recipe_replaces_every_global_pattern_setting() {
    let img = solid();
    for pattern in FILL_PATTERNS {
        let z = zone(0, "both", pattern);
        let full = Settings {
            mode: z.mode.clone(),
            pattern: z.pattern.clone(),
            angle: z.angle,
            length: z.length,
            spacing: z.spacing,
            underlay: z.underlay,
            ..base()
        };
        let local = Settings {
            mode: "bean".into(),
            zones: vec![z],
            ..base()
        };
        let a = digitize(&img, &full).unwrap().0;
        let b = digitize(&img, &local).unwrap().0;
        assert_eq!(a.blocks[0].stitches, b.blocks[0].stitches);
    }
}

#[test]
fn invalid_zone_indices_duplicates_and_unknown_styles_fail_cleanly() {
    let z = zone(0, "both", "wave");
    let mut invalid = z.clone();
    invalid.length = f64::NAN;
    for zones in [
        vec![z.clone(), z],
        vec![invalid],
        vec![zone(usize::MAX, "bean", "tatami")],
        vec![zone(0, "invalid", "wave")],
        vec![zone(0, "fill", "unknown")],
    ] {
        let s = Settings { zones, ..base() };
        assert!(digitize(&solid(), &s).is_err());
        assert!(trace(&solid(), &s).is_err());
    }
    let old: Settings = serde_json::from_str(r#"{"mode":"fill","width":24.0}"#).unwrap();
    assert!(old.zones.is_empty());
    assert_eq!(old.pattern, "tatami");
    assert_eq!(
        digitize(&solid(), &old).unwrap().0.blocks[0].stitches,
        digitize(&solid(), &base()).unwrap().0.blocks[0].stitches
    );
}

#[test]
fn smoothing_improves_roundness_without_cutting_square_corners() {
    // At 40 mm this is a circle of radius 16 mm. Sample the full trace
    // including the interiors of chords, not just the fitted control points.
    let circle = RgbaImage::from_fn(1000, 1000, |x, y| {
        let r = (x as f64 - 499.5).hypot(y as f64 - 499.5);
        if r < 400. { RED } else { CLEAR }
    });
    let measure = |smoothing| {
        let s = Settings {
            width: 40.,
            smoothing,
            ..base()
        };
        let shapes = trace(&circle, &s).unwrap();
        let ring = &shapes[0].paths[0];
        let (mut length, mut squared) = (0., 0.);
        for pair in ring.windows(2) {
            let [x, y] = pair[0];
            let dx = pair[1][0] - x;
            let dy = pair[1][1] - y;
            let d = dx.hypot(dy);
            length += d;
            for k in 0..20 {
                let t = (k as f64 + 0.5) / 20.;
                squared += d / 20. * ((x + t * dx).hypot(y + t * dy) - 16.).powi(2);
            }
        }
        let rms = (squared / length).sqrt();
        let perimeter_error = (length - 32. * std::f64::consts::PI).abs();
        (rms, perimeter_error)
    };
    let legacy = measure(0);
    for smoothing in [65, 100] {
        let improved = measure(smoothing);
        assert!(
            improved.0 < legacy.0 * 0.5 && improved.1 < 0.25,
            "{improved:?} vs {legacy:?}"
        );
        let s = Settings {
            smoothing,
            ..base()
        };
        let square = trace(&solid(), &s).unwrap();
        let corners = &square[0].paths[0];
        assert_eq!(corners.len(), 5);
        assert!(
            corners
                .iter()
                .flatten()
                .all(|v| (v.abs() - 12.).abs() < 1e-10)
        );
    }
}

#[test]
fn neighboring_colors_share_identical_edges_at_junctions_and_holes() {
    use std::collections::HashMap;
    // Three colors meet along a wavy border. A fourth color is an island.
    let image = RgbaImage::from_fn(250, 250, |x, y| {
        if (x as f64 - 64.).hypot(y as f64 - 84.) < 24. {
            WHITE
        } else if (x as f64) < 125. + 26. * (y as f64 * 0.06).sin() {
            RED
        } else if y < 150 {
            BLACK
        } else {
            Rgba([0, 200, 0, 255])
        }
    });
    for smoothing in [1, 65, 100] {
        let s = Settings {
            smoothing,
            ..base()
        };
        let shapes = trace(&image, &s).unwrap();
        assert_eq!(shapes.len(), 4);
        let mut edges = HashMap::new();
        for path in shapes.iter().flat_map(|sh| &sh.paths) {
            assert_eq!(path.first(), path.last());
            for segment in path.windows(2) {
                let (a, b) = (segment[0], segment[1]);
                if (0..2).any(|axis| a[axis] == b[axis] && (a[axis].abs() - 12.).abs() < 1e-10) {
                    continue;
                }
                let (a, b) = (a.map(f64::to_bits), b.map(f64::to_bits));
                *edges.entry((a, b)).or_insert(0) += 1;
            }
        }
        assert!(edges.len() > 50);
        for (&(a, b), &count) in &edges {
            assert_eq!(count, 1);
            assert_eq!(
                edges.get(&(b, a)),
                Some(&1),
                "missing reverse edge at {smoothing}%"
            );
        }
    }
}

#[test]
fn tiny_holes_and_thin_strokes_survive_at_full_smoothing() {
    // A one-cell hole and two independent strokes, both one cell wide.
    let image = RgbaImage::from_fn(100, 100, |x, y| {
        let square = (20..80).contains(&x) && (20..80).contains(&y);
        if (square && (x, y) != (48, 48)) || x == 6 || x == 8 {
            RED
        } else {
            CLEAR
        }
    });
    let s = Settings {
        width: 18.,
        cleanup: 0.,
        smoothing: 100,
        mode: "outline".into(),
        ..base()
    };
    let (plan, _, shapes) = digitize_with_trace(&image, &s).unwrap();
    assert_eq!(shapes.len(), 3);
    assert_eq!(shapes.iter().map(|s| s.paths.len()).sum::<usize>(), 4);
    assert_eq!(plan.blocks[0].stitches.iter().filter(|s| s.jump).count(), 4);
    valid(&s, &plan);
}

#[test]
fn scallop_and_honeycomb_generate_valid_rows_at_each_integer_angle() {
    let square = |r: f64| {
        vec![
            Point(-r, -r),
            Point(r, -r),
            Point(r, r),
            Point(-r, r),
            Point(-r, -r),
        ]
    };
    let rings = [square(13.), square(4.)];
    for pattern in ["scallop", "honeycomb"] {
        for angle in 0..=180 {
            for (length, spacing) in [(1., 0.3), (2.8, 0.4), (5., 1.5)] {
                let s = Settings {
                    angle: f64::from(angle),
                    pattern: pattern.into(),
                    length,
                    spacing,
                    ..base()
                };
                let rows = fill::fill(&rings, &s, false).unwrap();
                assert!(!rows.is_empty());
                for row in rows.iter().flatten() {
                    assert!(row.len() >= 2);
                    for pair in row.windows(2) {
                        let (a, b) = (pair[0], pair[1]);
                        assert!(a.dist(b) <= length + 1e-6, "{pattern} {angle}: {a:?} {b:?}");
                        for i in 0..=8 {
                            let p = a.lerp(b, i as f64 / 8.);
                            let extent = p.0.abs().max(p.1.abs());
                            assert!(
                                (3.99999..=13.00001).contains(&extent),
                                "{pattern} {angle} {p:?}"
                            );
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn honeycomb_alternates_flat_edges_and_sixty_degree_sides() {
    let rings = [vec![
        Point(-26., -15.),
        Point(26., -15.),
        Point(26., 15.),
        Point(-26., 15.),
        Point(-26., -15.),
    ]];
    let s = Settings {
        pattern: "honeycomb".into(),
        length: 2.6,
        spacing: 0.72,
        ..base()
    };
    let rows = fill::fill(&rings, &s, false).unwrap();
    let mut flats = vec![];
    let mut diagonals = 0;
    for line in rows.iter().flatten() {
        for p in line.windows(2) {
            let dx = (p[1].0 - p[0].0).abs();
            let dy = (p[1].1 - p[0].1).abs();
            if dy < 1e-6 {
                if p[0].0 * p[1].0 < 0. {
                    flats.push(p[0].1);
                }
            } else {
                assert!((dy - 3_f64.sqrt() * dx).abs() < 1e-6);
                diagonals += 1;
            }
        }
    }
    assert!(diagonals > 50);
    flats.sort_by(f64::total_cmp);
    assert!(flats.len() > 6);
    for gap in flats.windows(2) {
        let d = gap[1] - gap[0];
        assert!(
            (d - s.spacing).abs() < 1e-6 || (d - s.spacing - s.length * 3_f64.sqrt()).abs() < 1e-6
        );
    }
}

#[test]
fn wave_responds_to_profile_density_independently_of_the_fill_selection() {
    let s = Settings {
        pattern: "wave".into(),
        length: 2.8,
        spacing: 0.4,
        ..base()
    };
    let p = digitize(&solid(), &s).unwrap().0;
    let q = digitize(&solid(), &Settings { spacing: 0.60, ..s })
        .unwrap()
        .0;
    assert!(count(&p) as f64 > count(&q) as f64 * 1.35);
}

#[test]
fn local_pattern_inherits_live_profile_and_bounds_are_needle_extents() {
    let img = solid();
    let mut recipe = zone(0, "bean", "wave");
    recipe.overrides = Some(vec![StyleField::Pattern]);
    let mut s = Settings {
        x: 2.7,
        y: -7.3,
        spacing: 0.4,
        underlay: true,
        zones: vec![recipe],
        ..base()
    };
    for angle in [0., 43.] {
        s.angle = angle;
        let (p, _, shapes) = digitize_with_trace(&img, &s).unwrap();
        let global = Settings {
            pattern: "wave".into(),
            zones: vec![],
            ..s.clone()
        };
        let (same, _) = digitize(&img, &global).unwrap();
        let points = p
            .blocks
            .iter()
            .flat_map(|b| &b.stitches)
            .filter(|p| !p.jump)
            .collect::<Vec<_>>();
        assert_eq!(p.blocks[0].stitches, same.blocks[0].stitches);
        assert_eq!(shapes[0].sewn, points.len());
        assert_eq!(
            shapes[0].bounds,
            Some([
                points.iter().map(|p| p.x).min().unwrap(),
                points.iter().map(|p| p.y).min().unwrap(),
                points.iter().map(|p| p.x).max().unwrap(),
                points.iter().map(|p| p.y).max().unwrap()
            ])
        );
    }
    s.zones[0].overrides = Some(vec![StyleField::Pattern, StyleField::Pattern]);
    assert!(digitize(&img, &s).is_err());
}
