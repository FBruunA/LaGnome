//! Public-pipeline regressions for the version 4 trace and stitch planner.
use image::{Rgba, RgbaImage};
use lagnome::{
    digitize::{suggested_colors, trace},
    document::Document,
    jef,
    model::{AreaThread, FILL_PATTERNS, Plan, Settings},
    studio,
};
use std::{fs, path::Path};

const RED: Rgba<u8> = Rgba([255, 0, 0, 255]);
const BLUE: Rgba<u8> = Rgba([0, 0, 255, 255]);
const PURPLE: Rgba<u8> = Rgba([130, 0, 130, 255]);
const CLEAR: Rgba<u8> = Rgba([0, 0, 0, 0]);

fn artwork() -> RgbaImage {
    RgbaImage::from_fn(100, 80, |x, y| match x {
        0..=48 => RED,
        49 => Rgba([127, 0, 128, 255]),
        70..=95 if (12..=54).contains(&y) => PURPLE,
        _ => BLUE,
    })
}

fn settings() -> Settings {
    Settings {
        width: 18.,
        precise_trace: true,
        adaptive_trace: true,
        colors: 3,
        smoothing: 0,
        cleanup: 0.,
        mode: "fill".into(),
        ..Settings::default()
    }
}

fn sewn(plan: &Plan) -> usize {
    plan.blocks
        .iter()
        .flat_map(|b| &b.stitches)
        .filter(|s| !s.jump)
        .count()
}

#[test]
fn distant_ink_cannot_turn_an_antialiased_edge_into_a_separate_stripe() {
    let image = artwork();
    assert_eq!(suggested_colors(&image, false), 3);
    for rotation in [0, 90, 180, 270] {
        for mirror in [false, true] {
            let s = Settings {
                width: 100.,
                rotation,
                mirror,
                ..settings()
            };
            let (plan, ids, shapes) = studio::preview(&image, &s).unwrap();
            assert_eq!(ids.len(), 3);
            assert_eq!(shapes.len(), 3);
            assert_eq!(plan.blocks.len(), 3);
            for ink in [RED, BLUE, PURPLE] {
                assert!(shapes.iter().any(|a| a.rgb == ink.0[..3] && a.sewn > 0));
            }
        }
    }
}

#[test]
fn thin_intentional_midtones_away_from_a_blended_edge_remain_editable() {
    let img = RgbaImage::from_fn(100, 80, |x, _| match x {
        0..=39 => Rgba([0, 0, 0, 255]),
        72 => Rgba([181, 181, 181, 255]),
        _ => Rgba([255; 4]),
    });
    for background in [false, true] {
        assert_eq!(
            suggested_colors(&img, background),
            if background { 2 } else { 3 }
        );
        let s = Settings {
            width: 80.,
            background,
            ..settings()
        };
        let shapes = trace(&img, &s).unwrap();
        assert!(shapes.iter().any(|s| s.rgb == [181; 3] && !s.excluded));
    }
}

#[test]
fn short_ribbon_connections_do_not_sew_across_a_transparent_notch() {
    // At 18 mm the opening is 0.36 mm tall. Each of these row spacings
    // straddles the opening with no fill row to split the ribbon.
    let img = RgbaImage::from_fn(100, 100, |x, y| {
        if x < 85 && (49..51).contains(&y) {
            CLEAR
        } else {
            RED
        }
    });
    for spacing in [0.45, 0.5, 0.75] {
        let s = Settings {
            spacing,
            ..settings()
        };
        let (plan, _) = studio::slice(&img, &s).unwrap();
        let steps = &plan.blocks[0].stitches;
        assert!(steps.iter().filter(|s| s.jump).count() >= 2);
        for pair in steps.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            assert!(
                b.jump || a.y * b.y >= 0 || a.x.min(b.x) >= 62,
                "connector crossed notch at spacing {spacing}: {a:?} to {b:?}"
            );
        }
    }
}

#[test]
fn all_patterns_respect_a_narrow_skipped_zone_and_preserve_explicit_threads() {
    let img = RgbaImage::from_fn(100, 100, |x, y| {
        if (10..90).contains(&x) && (49..51).contains(&y) {
            BLUE
        } else {
            RED
        }
    });
    for pattern in FILL_PATTERNS {
        for angle in [0., 33., 90., 151.] {
            let s = Settings {
                pattern: pattern.into(),
                angle,
                exclude: vec![[1, 0]],
                area_threads: vec![AreaThread {
                    source: 0,
                    region: 0,
                    thread: 7,
                }],
                underlay: true,
                ..settings()
            };
            let (plan, _, shapes) = studio::preview(&img, &s).unwrap();
            assert_eq!(plan.blocks.len(), 1);
            assert_eq!(plan.blocks[0].thread, 7);
            assert_eq!(shapes[0].sewn, sewn(&plan));
            assert!(shapes[1].excluded && shapes[1].sewn == 0);
            jef::validate(&plan, s.hoop).unwrap();
            for pair in plan.blocks[0].stitches.windows(2) {
                let (a, b) = (pair[0], pair[1]);
                if b.jump {
                    continue;
                }
                // Allow 0.1 mm at both edges for the machine's coordinate grid.
                for k in 0..=32 {
                    let x = a.x * k + b.x * (32 - k);
                    let y = a.y * k + b.y * (32 - k);
                    assert!(
                        y.abs() >= 32 || x.abs() >= 71 * 32,
                        "{pattern} at {angle} crosses skipped area: {a:?} to {b:?}"
                    );
                }
            }
        }
    }
}

#[test]
fn new_imports_save_as_v4_but_unmodified_older_projects_keep_their_masks_and_pins() {
    let root = tempfile::tempdir().unwrap();
    let png = root.path().join("art.png");
    artwork().save(&png).unwrap();
    let doc = Document::open(&png).unwrap();
    assert!(doc.settings.precise_trace && doc.settings.adaptive_trace);
    let path = root.path().join("project.loom");
    for (adaptive_trace, version, areas) in [(true, 4, 3), (false, 3, 4)] {
        let s = Settings {
            adaptive_trace,
            width: 96.,
            marks: vec![63, 227],
            black_outline: true,
            area_threads: vec![AreaThread {
                source: 0,
                region: 0,
                thread: 7,
            }],
            ..settings()
        };
        let original = studio::preview(&doc.image, &s).unwrap();
        assert_eq!(original.2.len(), areas);
        doc.save_project(&s, &path).unwrap();
        let saved: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        assert_eq!(saved["version"], version);
        assert_eq!(
            saved["settings"].get("adaptive_trace").is_some(),
            adaptive_trace
        );
        let restored = Document::open(&path).unwrap();
        assert_eq!(restored.settings.adaptive_trace, adaptive_trace);
        let preview = studio::preview(&restored.image, &restored.settings).unwrap();
        assert_eq!(
            serde_json::to_value(original).unwrap(),
            serde_json::to_value(preview).unwrap()
        );
        let a = studio::export(&doc.image, &s).unwrap();
        let b = studio::export(&restored.image, &restored.settings).unwrap();
        assert_eq!(&a[..8], &b[..8]);
        assert_eq!(&a[22..], &b[22..]); // Ignore only the UTC timestamp.
    }
}

#[test]
fn documented_blue_garden_counts_and_legacy_zones_are_stable() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("android/assets/Blue-Garden.loom");
    let mut doc = Document::open(&path).unwrap();
    assert!(!doc.settings.adaptive_trace);
    let (a, _) = studio::slice(&doc.image, &doc.settings).unwrap();
    assert_eq!((a.blocks.len(), sewn(&a)), (6, 6069));
    let mut petals = 0;
    for zone in &mut doc.settings.zones {
        if zone.source == 1 && zone.pattern == "wave" {
            petals += 1;
            zone.pattern = "zigzag".into();
        }
    }
    assert_eq!(petals, 8);
    let (b, _) = studio::slice(&doc.image, &doc.settings).unwrap();
    assert_eq!((b.blocks.len(), sewn(&b)), (6, 5708));
}

#[test]
fn scale_changes_the_motif_while_preserving_colors_masks_and_stitch_limits() {
    let img = RgbaImage::from_pixel(120, 110, RED);
    for pattern in [
        "grain",
        "herringbone",
        "steps",
        "wave",
        "zigzag",
        "scallop",
        "honeycomb",
    ] {
        let mut routes = vec![];
        for scale in [60, 100, 180] {
            let s = Settings {
                width: 32.,
                scale,
                pattern: pattern.into(),
                angle: 37.,
                length: 1.8,
                ..settings()
            };
            let (plan, ids, shapes) = studio::preview(&img, &s).unwrap();
            assert_eq!(ids, [10]);
            assert_eq!(shapes.len(), 1);
            assert_eq!(shapes[0].sewn, sewn(&plan));
            let steps = &plan.blocks[0].stitches;
            assert!(steps.len() > 200);
            for edge in steps.windows(2) {
                let (a, b) = (edge[0], edge[1]);
                if !b.jump {
                    let distance = f64::from(a.x - b.x).hypot(f64::from(a.y - b.y));
                    assert!(
                        distance > 0. && distance <= s.length * 10. + 2.0_f64.sqrt(),
                        "{pattern} scale {scale} invalid step {edge:?}"
                    );
                }
            }
            assert!(
                !routes.contains(steps),
                "{pattern} scale {scale} ineffective"
            );
            routes.push(steps.clone());
            jef::validate(&plan, s.hoop).unwrap();
        }
    }
}

#[test]
fn all_new_styles_respond_to_density_and_angle_without_requiring_extra_spools() {
    let img = RgbaImage::from_pixel(100, 100, RED);
    for pattern in &FILL_PATTERNS[8..] {
        let mut s = Settings {
            width: 42.,
            pattern: (*pattern).into(),
            spacing: 0.36,
            ..settings()
        };
        let (dense, _) = studio::slice(&img, &s).unwrap();
        s.spacing = 1.2;
        let (loose, _) = studio::slice(&img, &s).unwrap();
        assert!(
            sewn(&dense) > sewn(&loose),
            "{pattern} did not change density"
        );
        s.angle = 40.;
        let (rotated, _) = studio::slice(&img, &s).unwrap();
        assert_ne!(rotated.blocks[0].stitches, loose.blocks[0].stitches);
        for plan in [dense, loose, rotated] {
            assert_eq!(plan.blocks.len(), 1);
            assert_eq!(plan.blocks[0].thread, 10);
            jef::validate(&plan, s.hoop).unwrap();
        }
    }
}

#[test]
fn zone_scale_can_follow_the_profile_or_hold_a_local_value() {
    use lagnome::model::{StyleField, Zone};
    let img = RgbaImage::from_pixel(100, 100, RED);
    let zone:Zone = serde_json::from_str(r#"{"source":0,"region":0,"mode":"fill","pattern":"herringbone","angle":0,"length":3,"spacing":0.45,"underlay":false}"#).unwrap();
    assert_eq!(zone.scale, 100);
    let mut s = Settings {
        width: 26.,
        scale: 140,
        zones: vec![zone],
        ..settings()
    };
    let route = |s: &Settings| {
        let (mut plan, _) = studio::slice(&img, s).unwrap();
        plan.blocks.remove(0).stitches
    };
    let original = route(&s);
    s.zones[0].overrides = Some(vec![StyleField::Pattern]);
    let linked = route(&s);
    assert_ne!(original, linked);
    s.zones[0].overrides = Some(vec![StyleField::Scale, StyleField::Pattern]);
    assert_eq!(original, route(&s));
    s.zones[0].scale = 140;
    assert_eq!(linked, route(&s));
    for scale in [0, 59, 181, u16::MAX] {
        s.zones[0].scale = scale;
        assert!(studio::check_settings(&s).is_err());
        assert!(
            studio::check_settings(&Settings {
                scale,
                ..settings()
            })
            .is_err()
        );
    }
}

#[test]
fn rotated_square_does_not_add_spurious_edge_jumps_due_to_roundoff() {
    let img = RgbaImage::from_pixel(200, 200, RED);
    for angle in [31., 48., 77., 121., 151.] {
        let s = Settings {
            angle,
            width: 40.,
            smoothing: 65,
            ..settings()
        };
        let (plan, _) = studio::slice(&img, &s).unwrap();
        let jumps = plan.blocks[0].stitches.iter().filter(|s| s.jump).count();
        assert_eq!(jumps, 1, "{angle} degrees generated {jumps} jumps");
    }
}

#[test]
fn removing_a_matte_resolves_both_sides_of_the_antialiased_edge() {
    for eye in [false, true] {
        let img = RgbaImage::from_fn(80, 80, |x, y| {
            if !(12..68).contains(&x)
                || !(12..68).contains(&y)
                || (eye && (30..40).contains(&x) && (30..40).contains(&y))
            {
                return Rgba([255; 4]);
            }
            match x {
                12 => Rgba([255, 190, 190, 255]),
                13 => Rgba([255, 65, 65, 255]),
                _ => RED,
            }
        });
        let colors = 1 + usize::from(eye);
        assert_eq!(suggested_colors(&img, true), colors);
        let s = Settings {
            width: 80.,
            background: true,
            colors: 5,
            ..settings()
        };
        let (plan, _, shapes) = studio::preview(&img, &s).unwrap();
        assert_eq!(plan.blocks.len(), colors);
        assert_eq!(shapes.len(), colors + 1);
        assert!(shapes.iter().any(|a| a.background && a.excluded));
        assert_eq!(
            shapes.iter().any(|a| !a.background && a.rgb == [255; 3]),
            eye
        );
        assert!(shapes.iter().any(|a| !a.excluded && a.rgb == [255, 0, 0]));
    }
}

#[test]
fn integer_angle_sweep_protects_holes_and_limits_in_new_fills() {
    let img = RgbaImage::from_fn(100, 100, |x, y| {
        if (42..58).contains(&x) && (42..58).contains(&y) {
            CLEAR
        } else {
            RED
        }
    });
    for pattern in ["grain", "herringbone", "steps", "lattice", "ripple"] {
        for angle in 0..=180 {
            // Alternate the extremes of the controls as the axes sweep.
            let (length, scale, spacing) = if angle % 2 == 0 {
                (1., 60, 0.3)
            } else {
                (5., 180, 1.5)
            };
            let s = Settings {
                angle: f64::from(angle),
                pattern: pattern.into(),
                length,
                scale,
                spacing,
                ..settings()
            };
            let (plan, _) = studio::slice(&img, &s).unwrap();
            jef::validate(&plan, s.hoop).unwrap();
            for pair in plan.blocks[0].stitches.windows(2) {
                let (a, b) = (pair[0], pair[1]);
                if b.jump {
                    continue;
                }
                let distance = f64::from(a.x - b.x).hypot(f64::from(a.y - b.y));
                assert!(
                    distance > 0. && distance <= 10. * length + 2.0_f64.sqrt(),
                    "bad stitch in {pattern} at {angle} degrees: {pair:?}"
                );
                for k in 0..=12 {
                    let x = a.x * k + b.x * (12 - k);
                    let y = a.y * k + b.y * (12 - k);
                    assert!(
                        x.abs().max(y.abs()) >= 13 * 12,
                        "hole crossed in {pattern} at {angle} degrees: {pair:?}"
                    );
                }
            }
        }
    }
}

#[test]
fn adding_a_new_motif_to_a_legacy_mask_does_not_reindex_the_areas() {
    let image = artwork();
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("mask.loom");
    let doc = Document {
        name: "mask.png".into(),
        project: None,
        image,
        settings: Settings {
            adaptive_trace: false,
            ..settings()
        },
        demo: false,
    };
    let shapes = trace(&doc.image, &doc.settings).unwrap();
    assert_eq!(shapes.len(), 4);
    for (pattern, scale) in [("wave", 135), ("grain", 100)] {
        let s = Settings {
            pattern: pattern.into(),
            scale,
            ..doc.settings.clone()
        };
        doc.save_project(&s, &path).unwrap();
        let reopened = Document::open(&path).unwrap();
        assert!(!reopened.settings.adaptive_trace);
        assert_eq!(reopened.settings.scale, scale);
        assert_eq!(reopened.settings.pattern, pattern);
        assert_eq!(
            serde_json::to_value(trace(&reopened.image, &reopened.settings).unwrap()).unwrap(),
            serde_json::to_value(&shapes).unwrap()
        );
        let mut saved: serde_json::Value =
            serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        assert_eq!(saved["version"], 4);
        saved["version"] = 3.into();
        fs::write(&path, serde_json::to_vec(&saved).unwrap()).unwrap();
        assert!(Document::open(&path).is_err());
    }
}

#[test]
fn a_kept_area_too_narrow_for_fill_triggers_a_review_note() {
    let image = RgbaImage::from_fn(100, 100, |x, y| {
        if (10..90).contains(&y) && (x == 10 || (50..90).contains(&x)) {
            RED
        } else {
            CLEAR
        }
    });
    let mut s = settings();
    let (plan, _, shapes) = studio::preview(&image, &s).unwrap();
    assert_eq!(shapes.len(), 2);
    assert_eq!(shapes[0].sewn, 0);
    assert!(shapes[1].sewn > 0);
    assert!(
        plan.warnings
            .iter()
            .any(|message| message.contains("1 kept area"))
    );
    s.exclude.push([0, 0]);
    assert!(studio::slice(&image, &s).unwrap().0.warnings.is_empty());
}

#[test]
fn stored_pattern_size_does_not_change_legacy_fills_without_size_controls() {
    let img = RgbaImage::from_pixel(100, 100, RED);
    for pattern in ["tatami", "crosshatch", "diamond", "ripple"] {
        let mut s = Settings {
            pattern: pattern.into(),
            adaptive_trace: false,
            angle: 29.,
            ..settings()
        };
        let baseline = studio::slice(&img, &s).unwrap().0;
        s.scale = 180;
        let scaled = studio::slice(&img, &s).unwrap().0;
        assert_eq!(baseline.blocks[0].stitches, scaled.blocks[0].stitches);
    }
}
