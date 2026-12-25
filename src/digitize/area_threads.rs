use super::*;
use crate::{bridge, document::Document, jef, studio};
use image::Rgba;

// Three red islands, one black strip and one green strip in decreasing area order.
fn artwork() -> RgbaImage {
    RgbaImage::from_fn(80, 20, |x, _| match x {
        0..=11 | 16..=27 | 32..=43 => Rgba([255, 0, 0, 255]),
        48..=61 => Rgba([0, 0, 0, 255]),
        66..=74 => Rgba([0, 255, 0, 255]),
        _ => Rgba([0, 0, 0, 0]),
    })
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

fn red(region: usize, thread: u8) -> AreaThread {
    AreaThread {
        source: 0,
        region,
        thread,
    }
}

fn settings() -> Settings {
    Settings {
        width: 40.,
        colors: 3,
        order: vec![layer(0, 10), layer(1, 1), layer(2, 5)],
        ..Settings::default()
    }
}

fn threads(plan: &Plan) -> Vec<u8> {
    plan.blocks.iter().map(|b| b.thread).collect()
}

fn jef_palette(data: &[u8]) -> Vec<u8> {
    let count = u32::from_le_bytes(data[24..28].try_into().unwrap()) as usize;
    (0..count).map(|i| data[0x74 + i * 4]).collect()
}

#[test]
fn areas_keep_source_geometry_but_sew_with_the_first_matching_spool() {
    let image = artwork();
    let mut s = settings();
    let original = trace(&image, &s).unwrap();
    s.order.swap(1, 2);
    s.order[1].thread = 1;
    s.order[2].pause = true;
    s.order[0].stops = 1;
    s.area_threads = vec![red(1, 1)];
    let (plan, palette, shapes) = studio::preview(&image, &s).unwrap();
    assert_eq!(threads(&plan), [10, 10, 1, 1]);
    assert_eq!(
        jef_palette(&studio::export(&image, &s).unwrap()),
        [10, 0, 1, 0]
    );
    assert_eq!(shapes.len(), 5);
    assert_eq!(palette.len(), 3);
    let target = &shapes[1];
    assert_eq!(
        (target.source, target.region, target.thread, target.layer),
        (0, 1, 1, Some(2))
    );
    assert_eq!(target.paths, original[1].paths);
    assert_eq!(target.rgb, original[1].rgb);
    let moved = plan.blocks[2]
        .stitches
        .iter()
        .filter(|p| !p.jump && p.x < 0)
        .count();
    assert_eq!(moved, target.sewn);
    assert!(moved > 0);
    assert!(plan.blocks[3].stitches.iter().all(|p| p.x > 0));
    let [r, g, b] = jef::chart()[0].rgb;
    let svg = bridge::svg(&trace(&image, &s).unwrap()).unwrap();
    assert!(svg.contains(&format!(
        "id=\"color-1-region-2\" fill=\"#{r:02x}{g:02x}{b:02x}\""
    )));
}

#[test]
fn extra_spools_coalesce_move_with_the_design_and_match_machine_output() {
    let image = artwork();
    let mut s = settings();
    s.area_threads = vec![red(0, 40), red(1, 40), red(2, 65)];
    s.order[0].stops = 3;
    let (plan, _, shapes) = studio::preview(&image, &s).unwrap();
    assert_eq!(threads(&plan), [1, 5, 40, 65]);
    assert!(plan.warnings.is_empty());
    assert!(shapes[..3].iter().all(|t| t.layer.is_none()));
    let (base, _) = studio::slice(&image, &s).unwrap();
    assert_eq!(threads(&base), threads(&plan));
    for (a, b) in base.blocks.iter().zip(&plan.blocks) {
        assert_eq!(a.stitches, b.stitches);
    }
    s.x = 8.5;
    s.y = -2.2;
    let (translated, _, moved) = studio::preview(&image, &s).unwrap();
    assert_eq!(
        jef_palette(&studio::export(&image, &s).unwrap()),
        threads(&translated)
    );
    for (a, b) in plan.blocks.iter().zip(&translated.blocks) {
        assert_eq!(a.stitches.len(), b.stitches.len());
        for (u, v) in a.stitches.iter().zip(&b.stitches) {
            assert_eq!((v.x - u.x, v.y - u.y, v.jump), (85, -22, u.jump));
        }
    }
    for (a, b) in shapes.iter().zip(&moved) {
        let [x, y, z, t] = a.bounds.unwrap();
        assert_eq!(b.bounds, Some([x + 85, y - 22, z + 85, t - 22]));
    }
}

#[test]
fn overrides_obey_source_visibility_and_single_thread_mode() {
    let mut s = settings();
    let image = artwork();
    s.area_threads = vec![red(0, 1), red(1, 26)];
    s.order[1].enabled = false;
    assert_eq!(
        threads(&studio::slice(&image, &s).unwrap().0),
        [10, 5, 1, 26]
    );
    s.order[0].enabled = false;
    let (plan, _, shapes) = studio::preview(&image, &s).unwrap();
    assert_eq!(threads(&plan), [5]);
    assert_eq!(shapes.len(), 1);
    s.order[0].enabled = true;
    s.multicolor = Some(Box::new(ThreadBackup {
        order: s.order.clone(),
        marks: vec![],
    }));
    for l in &mut s.order {
        l.thread = 7;
    }
    let (plan, _, shapes) = studio::preview(&image, &s).unwrap();
    assert_eq!(threads(&plan), [7]);
    assert!(shapes.iter().all(|t| t.thread == 7));
    s.order = s.multicolor.take().unwrap().order;
    s.exclude.push([0, 1]);
    assert_eq!(threads(&studio::slice(&image, &s).unwrap().0), [10, 5, 1]);
}

#[test]
fn invalid_areas_and_duplicate_assignments_fail_closed() {
    for values in [
        vec![red(0, 0)],
        vec![red(0, 79)],
        vec![red(0, 9), red(0, 12)],
        vec![red(3, 10)],
        vec![AreaThread {
            source: 4,
            region: 0,
            thread: 2,
        }],
    ] {
        let s = Settings {
            area_threads: values,
            ..settings()
        };
        assert!(trace(&artwork(), &s).is_err());
        assert!(studio::export(&artwork(), &s).is_err());
    }
}

#[test]
fn completely_skipped_designs_keep_the_palette_and_original_areas() {
    let mut s = settings();
    let image = artwork();
    let original = trace(&image, &s).unwrap();
    s.exclude = original.iter().map(|t| [t.source, t.region]).collect();
    let doc = Document {
        name: "test.png".into(),
        project: None,
        image,
        settings: s.clone(),
        demo: false,
    };
    let msg: serde_json::Value = serde_json::from_str(&bridge::preview(&doc, 13, &s)).unwrap();
    assert_eq!(msg["type"], "error");
    assert_eq!(msg["palette"].as_array().unwrap().len(), 3);
    let skipped = msg["shapes"].as_array().unwrap();
    assert_eq!(skipped.len(), original.len());
    assert!(skipped.iter().all(|shape| shape["excluded"] == true));
    s.exclude.pop();
    assert_eq!(threads(&studio::slice(&doc.image, &s).unwrap().0), [5]);
}

#[test]
fn precise_background_can_be_restored_rethreaded_and_skipped_again() {
    let image = RgbaImage::from_fn(48, 48, |x, y| {
        if (10..38).contains(&x) && (10..38).contains(&y) {
            Rgba([255, 0, 0, 255])
        } else {
            Rgba([255, 255, 255, 255])
        }
    });
    let mut s = Settings {
        precise_trace: true,
        background: true,
        colors: 1,
        width: 16.,
        ..Settings::default()
    };
    let (plan, palette, traced) = studio::preview(&image, &s).unwrap();
    assert_eq!(palette.len(), 2);
    assert!(plan.warnings.is_empty());
    assert_eq!(plan.blocks.len(), 1);
    let bg = traced.iter().find(|t| t.background).unwrap();
    assert!(bg.excluded && bg.sewn == 0);
    assert_eq!(bg.rgb, [255, 255, 255]);
    s.keep_background.push(bg.region);
    s.area_threads.push(AreaThread {
        source: bg.source,
        region: bg.region,
        thread: 42,
    });
    let (plan, _, restored) = studio::preview(&image, &s).unwrap();
    assert_eq!(threads(&plan), [palette[0], 42]);
    assert!(
        restored
            .iter()
            .any(|t| t.background && t.thread == 42 && t.sewn > 0 && !t.excluded)
    );
    s.exclude.push([bg.source, bg.region]);
    assert_eq!(threads(&studio::slice(&image, &s).unwrap().0), [palette[0]]);
    s.keep_background.push(47);
    assert!(studio::slice(&image, &s).is_err());
}

#[test]
fn twelve_inks_plus_a_recoverable_background_preserve_the_section_limit() {
    let chart = jef::chart();
    let image = RgbaImage::from_fn(140, 50, |x, y| {
        if (10..130).contains(&x) && (10..40).contains(&y) {
            let [r, g, b] = chart[2 + (x as usize - 10) / 10].rgb;
            Rgba([r, g, b, 255])
        } else {
            Rgba([255, 255, 255, 255])
        }
    });
    let mut s = Settings {
        precise_trace: true,
        background: true,
        colors: 12,
        width: 42.,
        ..Settings::default()
    };
    let (plan, palette, shapes) = studio::preview(&image, &s).unwrap();
    assert_eq!(palette.len(), 13);
    assert_eq!(plan.blocks.len(), 12);
    assert!(
        shapes
            .iter()
            .any(|a| a.background && a.source == 12 && a.excluded)
    );
    assert!(studio::export(&image, &s).is_ok());
    s.order = palette
        .iter()
        .enumerate()
        .map(|(i, &t)| layer(i, t))
        .collect();
    s.keep_background.push(0);
    assert_eq!(studio::preview(&image, &s).unwrap().0.blocks.len(), 13);
    assert!(
        studio::export(&image, &s)
            .unwrap_err()
            .contains("13 sections")
    );
    s.area_threads.push(AreaThread {
        source: 12,
        region: 0,
        thread: palette[0],
    });
    let (plan, _, shapes) = studio::preview(&image, &s).unwrap();
    assert_eq!(plan.blocks.len(), 12);
    assert!(
        shapes
            .iter()
            .any(|a| a.background && a.layer == Some(0) && a.sewn > 0)
    );
    assert!(studio::export(&image, &s).is_ok());
    s.precise_trace = false;
    assert!(studio::check_settings(&s).is_err());
}

#[test]
fn fully_removed_opaque_artwork_can_be_recovered_from_the_error_preview() {
    let mut s = Settings {
        precise_trace: true,
        background: true,
        colors: 1,
        width: 20.,
        ..Settings::default()
    };
    let doc = Document {
        name: "paper.png".into(),
        project: None,
        image: RgbaImage::from_pixel(42, 42, Rgba([255; 4])),
        settings: s.clone(),
        demo: false,
    };
    let reply: serde_json::Value = serde_json::from_str(&bridge::preview(&doc, 6, &s)).unwrap();
    assert_eq!(reply["type"], "error");
    assert_eq!(reply["palette"], serde_json::json!([2]));
    assert_eq!(reply["shapes"][0]["background"], true);
    assert_eq!(reply["shapes"][0]["excluded"], true);
    s.keep_background.push(0);
    let read = studio::preview(&doc.image, &s).unwrap();
    assert_eq!(threads(&read.0), [2]);
    assert!(read.2[0].sewn > 0);
}

#[test]
fn cleanup_inspection_removes_small_islands_without_mutating_the_source() {
    let image = RgbaImage::from_fn(100, 40, |x, y| {
        if (x < 42 && y < 35) || ((62..70).contains(&x) && (12..20).contains(&y)) {
            Rgba([40, 100, 230, 255])
        } else {
            Rgba([0; 4])
        }
    });
    let settings = Settings {
        width: 50.,
        colors: 1,
        precise_trace: true,
        ..Settings::default()
    };
    let doc = Document {
        name: "small.png".into(),
        project: None,
        image,
        settings,
        demo: false,
    };
    let read = |n, s: &Settings| -> serde_json::Value {
        serde_json::from_str(&bridge::inspect(&doc, n, s)).unwrap()
    };
    let old = read(7, &doc.settings);
    assert_eq!(old["shapes"].as_array().unwrap().len(), 2);
    let mut candidate = doc.settings.clone();
    candidate.cleanup = 6.;
    let simpler = read(9, &candidate);
    assert_eq!(simpler["type"], "inspection");
    assert_eq!(simpler["id"], 9);
    assert_eq!(simpler["palette"], old["palette"]);
    assert_eq!(simpler["shapes"].as_array().unwrap().len(), 1);
    assert!(simpler.get("plan").is_none());
    assert_eq!(simpler["shapes"][0]["sewn"], 0);
    candidate.exclude.push([0, 0]);
    let none = read(10, &candidate);
    assert_eq!(none["type"], "inspection");
    assert_eq!(none["shapes"][0]["excluded"], true);
    assert!(studio::slice(&doc.image, &candidate).is_err());
    candidate.cleanup = 6.01;
    let err = read(11, &candidate);
    assert_eq!(err["type"], "error");
    assert_eq!(err["id"], 11);
    assert_eq!(old, read(7, &doc.settings));
}

#[test]
fn black_union_traces_exposed_holes_once_omits_internal_seams_and_exports() {
    // A red and green rectangle share a long seam and a square through-hole.
    let image = RgbaImage::from_fn(40, 20, |x, y| {
        if (16..24).contains(&x) && (6..14).contains(&y) {
            Rgba([0, 0, 0, 0])
        } else if x < 20 {
            Rgba([255, 0, 0, 255])
        } else {
            Rgba([0, 255, 0, 255])
        }
    });
    let mut s = Settings {
        black_outline: true,
        width: 40.,
        colors: 2,
        order: vec![layer(0, 10), layer(1, 5)],
        ..Settings::default()
    };
    let (plan, palette, shapes) = studio::preview(&image, &s).unwrap();
    assert_eq!(threads(&plan), [10, 5, 1]);
    assert_eq!((palette.len(), shapes.len()), (2, 2));
    let black = &plan.blocks[2].stitches;
    assert_eq!(black.iter().filter(|p| p.jump).count(), 2);
    assert!(
        black
            .iter()
            .all(|p| p.x.abs() > 180 || p.y.abs() > 90 || (p.x.abs() < 50 && p.y.abs() < 50))
    );
    let (vector, rings) = trace_for_svg(&image, &s).unwrap();
    assert_eq!(rings.len(), 2);
    let svg = bridge::svg_artwork(&vector, &rings).unwrap();
    assert!(svg.contains("id=\"black-outline\" fill=\"none\" stroke=\"#000000\""));
    assert_eq!(
        jef_palette(&studio::export(&image, &s).unwrap()),
        [10, 5, 1]
    );
    s.x = 5.;
    s.y = -4.;
    let (shifted, _) = studio::slice(&image, &s).unwrap();
    for (a, b) in black.iter().zip(&shifted.blocks[2].stitches) {
        assert_eq!((a.x + 50, a.y - 40, a.jump), (b.x, b.y, b.jump));
    }
    s.marks = vec![shapes.iter().map(|shape| shape.sewn).sum::<usize>() + 7];
    assert_eq!(
        jef_palette(&studio::export(&image, &s).unwrap()),
        [10, 5, 1, 0]
    );
}

#[test]
fn selected_black_outline_obeys_skip_visibility_and_merges_final_black() {
    let image = artwork();
    let mut s = settings();
    s.outline_areas = vec![[0, 1], [0, 2], [2, 0]];
    s.exclude.push([0, 2]);
    s.order[2].enabled = false;
    let (plan, _, shapes) = studio::preview(&image, &s).unwrap();
    assert_eq!(threads(&plan), [10, 1]);
    let sewn = plan
        .blocks
        .iter()
        .flat_map(|b| &b.stitches)
        .filter(|p| !p.jump)
        .count();
    assert!(sewn > shapes.iter().map(|s| s.sewn).sum());
    let (_, rings) = trace_for_svg(&image, &s).unwrap();
    assert_eq!(rings.len(), 1);
    assert!(rings[0].iter().all(|p| (-13.0..-5.0).contains(&p[0])));
    s.outline_areas.remove(0);
    assert!(trace_for_svg(&image, &s).unwrap().1.is_empty());
    s.outline_areas.push([0, 2]);
    assert!(studio::slice(&image, &s).is_err());
    s.outline_areas = vec![[0, 3]];
    assert!(studio::slice(&image, &s).is_err());
    s.outline_areas = vec![[3, 0]];
    assert!(studio::slice(&image, &s).is_err());
}

#[test]
fn isolated_fill_uses_one_border_while_outline_and_bean_keep_their_recipe() {
    let image = RgbaImage::from_pixel(32, 32, Rgba([255, 0, 0, 255]));
    let mut s = Settings {
        width: 30.,
        order: vec![layer(0, 10)],
        mode: "fill".into(),
        ..Settings::default()
    };
    let (base, _) = studio::slice(&image, &s).unwrap();
    s.mode = "both".into();
    s.black_outline = true;
    let (joined, _) = studio::slice(&image, &s).unwrap();
    assert_eq!(threads(&joined), [10, 1]);
    assert_eq!(base.blocks[0].stitches, joined.blocks[0].stitches);
    for mode in ["outline", "bean"] {
        s.mode = mode.into();
        s.black_outline = false;
        let (original, _) = studio::slice(&image, &s).unwrap();
        s.black_outline = true;
        let (joined, _) = studio::slice(&image, &s).unwrap();
        assert_eq!(threads(&joined), [10, 1]);
        assert_eq!(original.blocks[0].stitches, joined.blocks[0].stitches);
    }
}
