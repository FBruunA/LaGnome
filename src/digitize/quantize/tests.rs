use super::*;
use image::{Rgb as Pixel, RgbImage, Rgba, codecs::jpeg::JpegEncoder};

const WHITE: Rgba<u8> = Rgba([255, 255, 255, 255]);
const PALE: Rgba<u8> = Rgba([251, 250, 253, 255]);
const CLEAR: Rgba<u8> = Rgba([255, 0, 0, 0]);

fn settings(background: bool, colors: usize) -> Settings {
    Settings {
        precise_trace: true,
        background,
        colors,
        ..Settings::default()
    }
}

#[test]
fn same_bin_same_spool_keeps_separate_source_fields() {
    let image = RgbaImage::from_fn(80, 48, |x, _| {
        Rgba([if x < 42 { 255 } else { 249 }, 0, 0, 255])
    });
    let count = suggested_colors(&image, false);
    assert_eq!(count, 2);
    let s = settings(false, count);
    let result = analyze(&image, &s).unwrap();
    assert_eq!(result.palette, [10, 10]);
    assert_eq!(result.colors_rgb, [[255, 0, 0], [249, 0, 0]]);
    assert_ne!(result.pixels[41], result.pixels[42]);
    assert_eq!(result.background_source, None);
    let single = analyze(&image, &settings(false, 1)).unwrap();
    assert_eq!(single.palette.len(), 1);
    let legacy = analyze(
        &image,
        &Settings {
            precise_trace: false,
            ..s
        },
    )
    .unwrap();
    assert_eq!(legacy.palette, [10]);
    assert_eq!(legacy.colors_rgb, [[255, 0, 0]]);
}

#[test]
fn pale_ring_blocks_fill_and_keeps_enclosed_white() {
    let image = RgbaImage::from_fn(80, 80, |x, y| {
        if (10..70).contains(&x)
            && (10..70).contains(&y)
            && !((18..62).contains(&x) && (18..62).contains(&y))
        {
            PALE
        } else {
            WHITE
        }
    });
    assert!(recommend_background(&image));
    assert_eq!(suggested_colors(&image, true), 2);
    let indexed = analyze(&image, &settings(true, 2)).unwrap();
    assert_eq!(indexed.background_source, Some(2));
    assert_eq!(indexed.pixels[0], 2);
    assert_eq!(indexed.colors_rgb[2], [255; 3]);
    let center = indexed.pixels[40 * 80 + 40];
    let ring = indexed.pixels[40 * 80 + 14];
    assert!(center < 2 && ring < 2 && ring != center);
    assert_eq!(indexed.colors_rgb[center as usize], [255; 3]);
    assert_eq!(indexed.colors_rgb[ring as usize], [251, 250, 253]);
}

#[test]
fn background_recovers_opaque_pixels_only() {
    let mut image = RgbaImage::from_pixel(120, 120, WHITE);
    image.put_pixel(0, 0, CLEAR);
    let indexed = analyze(&image, &settings(true, 1)).unwrap();
    assert!(!recommend_background(&image));
    assert_eq!(indexed.background_source, Some(0));
    assert_eq!(indexed.pixels[0], EMPTY);
    assert!(indexed.pixels[1..].iter().all(|&p| p == 0));
    assert!(analyze(&RgbaImage::from_pixel(50, 50, CLEAR), &settings(true, 1)).is_err());
    let partial = RgbaImage::from_fn(120, 120, |x, y| if x < 40 && y < 90 { PALE } else { CLEAR });
    let indexed = analyze(&partial, &settings(true, 3)).unwrap();
    assert_eq!(indexed.background_source, None);
    assert_eq!(indexed.pixels[0], 0);
    assert_eq!(indexed.pixels[119], EMPTY);
    assert_eq!(suggested_colors(&partial, false), 1);
}

#[test]
fn background_has_its_own_slot_outside_the_ink_budget() {
    let image = RgbaImage::from_fn(130, 72, |x, y| {
        if (5..125).contains(&x) && (10..62).contains(&y) {
            Rgba([((x - 5) / 10 * 19) as u8, 0, 42, 255])
        } else {
            WHITE
        }
    });
    assert_eq!(suggested_colors(&image, true), 12);
    let indexed = analyze(&image, &settings(true, 12)).unwrap();
    assert_eq!(indexed.palette.len(), 13);
    assert_eq!(indexed.background_source, Some(12));
    for label in 0..=12 {
        assert!(indexed.pixels.contains(&label));
    }
}

#[test]
fn compressed_logo_suggests_only_two_inks_and_preserves_a_small_detail() {
    let logo = RgbImage::from_fn(240, 150, |x, y| {
        if (40..158).contains(&x) && (25..110).contains(&y) {
            Pixel([245u8, 12, 23])
        } else if (180..211).contains(&x) && (55..86).contains(&y) {
            Pixel([20, 50, 220])
        } else {
            Pixel([249, 249, 249])
        }
    });
    let mut compressed = vec![];
    JpegEncoder::new_with_quality(&mut compressed, 75)
        .encode_image(&logo)
        .unwrap();
    let image = image::load_from_memory(&compressed).unwrap().to_rgba8();
    assert!(recommend_background(&image));
    assert_eq!(suggested_colors(&image, true), 2);
    let indexed = analyze(&image, &settings(true, 2)).unwrap();
    assert_eq!(indexed.pixels[0], 2);
    assert_eq!(indexed.pixels[70 * 240 + 80], 0);
    assert_eq!(indexed.pixels[70 * 240 + 195], 1);
}

#[test]
fn shared_spool_sources_do_not_add_a_return_stop() {
    let image = RgbaImage::from_fn(100, 50, |x, _| {
        if x < 45 {
            Rgba([255, 0, 0, 255])
        } else if x < 80 {
            Rgba([0, 0, 0, 255])
        } else {
            Rgba([249, 0, 0, 255])
        }
    });
    let s = settings(false, suggested_colors(&image, false));
    let (plan, palette, shapes) = digitize_with_trace(&image, &s).unwrap();
    assert_eq!(palette, [10, 10, 1]);
    assert_eq!(shapes.len(), 3);
    assert_eq!(plan.blocks.len(), 2);
}

#[test]
fn flat_logo_rejects_blended_edge_but_preserves_fine_contrasting_stroke() {
    let image = RgbaImage::from_fn(100, 50, |x, _| match x {
        0..=45 => Rgba([255, 0, 0, 255]),
        46 => Rgba([128, 0, 127, 255]),
        75 => Rgba([0, 0, 0, 255]),
        _ => Rgba([0, 0, 255, 255]),
    });
    let count = suggested_colors(&image, false);
    assert_eq!(count, 3);
    let indexed = analyze(&image, &settings(false, count)).unwrap();
    assert_eq!(indexed.pixels[46], indexed.pixels[45]);
    assert_ne!(indexed.pixels[75], indexed.pixels[76]);
}

#[test]
fn edge_blends_join_the_paper_without_removing_inside_white() {
    let image = RgbaImage::from_fn(80, 80, |x, y| {
        if (12..68).contains(&y) && (12..68).contains(&x) {
            if x == 12 {
                Rgba([255, 190, 190, 255])
            } else if x == 13 {
                Rgba([255, 65, 65, 255])
            } else if (30..40).contains(&x) && (30..40).contains(&y) {
                WHITE
            } else {
                Rgba([255, 0, 0, 255])
            }
        } else {
            WHITE
        }
    });
    let result = analyze(&image, &settings(true, 3)).unwrap();
    let row = &result.pixels[35 * 80..];
    assert_eq!(row[12], row[0]);
    assert_eq!(row[13], row[14]);
    assert_ne!(row[35], row[0]);
    assert_ne!(row[35], row[14]);
}
