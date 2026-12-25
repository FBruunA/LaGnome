use super::*;
use crate::model::{Block, Stitch};

fn job(ids: &[u8]) -> Plan {
    let blocks = ids
        .iter()
        .map(|&thread| Block {
            thread,
            stitches: vec![
                Stitch {
                    x: -40,
                    y: 25,
                    jump: true,
                },
                Stitch {
                    x: 20,
                    y: -15,
                    jump: false,
                },
            ],
        })
        .collect();
    Plan {
        blocks,
        warnings: vec![],
    }
}

fn word(bytes: &[u8], start: usize) -> i32 {
    i32::from_le_bytes(bytes[start..start + 4].try_into().unwrap())
}

fn quad(bytes: &[u8], start: usize) -> [i32; 4] {
    std::array::from_fn(|i| word(bytes, start + 4 * i))
}

#[test]
fn explicit_hoop_wins_even_for_small_images() {
    for (hoop, code) in [(Hoop::A, 3), (Hoop::B, 2), (Hoop::C, 1)] {
        let bytes = encode(&job(&[78]), hoop).unwrap();
        assert_eq!(word(&bytes, 0), 124);
        assert!(bytes[8..22].iter().all(u8::is_ascii_digit));
        assert_eq!(&bytes[22..24], &[0, 0]);
        assert_eq!(word(&bytes, 24), 1);
        assert_eq!(word(&bytes, 28), 4);
        assert_eq!(word(&bytes, 32), code);
        assert_eq!(quad(&bytes, 36), [40, 15, 20, 25]);
        assert_eq!(quad(&bytes, 52), [510, 535, 530, 525]);
        assert_eq!(quad(&bytes, 68), [210, 235, 230, 225]);
        assert_eq!(quad(&bytes, 84), [660, 985, 680, 975]);
        assert_eq!(quad(&bytes, 100), [660, 985, 680, 975]);
        assert_eq!(word(&bytes, 116), 78);
        assert_eq!(word(&bytes, 120), 13);
        assert_eq!(&bytes[124..], &[0x80, 2, 216, 231, 60, 40, 0x80, 16]);
    }
}

#[test]
fn change_and_stop_records_match_the_palette_and_keep_position() {
    let bytes = encode(&job(&[10, 10, 10, 10, 3, 3, 10]), Hoop::A).unwrap();
    let expected = [10, 0, 10, 0, 3, 0, 10];
    let start = 116 + 8 * expected.len();
    assert_eq!(word(&bytes, 0) as usize, start);
    assert_eq!(word(&bytes, 24) as usize, expected.len());
    assert_eq!(word(&bytes, 28) as usize * 2, bytes.len() - start);
    let mut offset = start;
    for (i, id) in expected.iter().enumerate() {
        assert_eq!(word(&bytes, 116 + i * 4), *id);
        assert_eq!(word(&bytes, 116 + (i + expected.len()) * 4), 13);
        let move_bytes = if i == 0 {
            [216, 231]
        } else {
            assert_eq!(bytes[offset..offset + 4], [128, 1, 0, 0]);
            offset += 4;
            [196, 216]
        };
        assert_eq!(bytes[offset..offset + 2], [128, 2]);
        assert_eq!(bytes[offset + 2..offset + 4], move_bytes);
        assert_eq!(bytes[offset + 4..offset + 6], [60, 40]);
        offset += 6;
    }
    assert_eq!(&bytes[offset..], &[128, 16]);
}

#[test]
fn long_jumps_and_stitches_split_without_drift_or_reserved_deltas() {
    let mut plan = job(&[1]);
    let points = &mut plan.blocks[0].stitches;
    points[0].x = -699;
    points[0].y = 1000;
    points[1].x = 700;
    points[1].y = -997;
    let bytes = encode(&plan, Hoop::B).unwrap();
    assert_eq!(quad(&bytes, 52), [-1; 4]);
    assert_eq!(quad(&bytes, 68), [-1; 4]);
    assert_eq!(quad(&bytes, 84), [1, 3, 0, 0]);
    let offset = word(&bytes, 0) as usize;
    let mut data = &bytes[offset..];
    let (mut x, mut y, mut sewing) = (0, 0, false);
    while !data.starts_with(&[128, 16]) {
        if data.starts_with(&[128, 2]) {
            assert!(!sewing);
            data = &data[2..];
        } else if !sewing {
            assert_eq!((x, y), (-699, 1000));
            sewing = true;
        }
        let dx = data[0] as i8 as i32;
        let dy = data[1] as i8 as i32;
        assert!(dx * dx + dy * dy <= 127 * 127);
        x += dx;
        y -= dy;
        data = &data[2..];
    }
    assert_eq!(data.len(), 2);
    assert_eq!((x, y), (700, -997));
}

#[test]
fn enforce_machine_bounds_for_travel_and_needle_on_every_side() {
    for (hoop, x, y) in [
        (Hoop::A, 630, 550),
        (Hoop::B, 700, 1000),
        (Hoop::C, 250, 250),
    ] {
        for point in 0..=1 {
            for sign in [1, -1] {
                let mut valid = job(&[12]);
                valid.blocks[0].stitches[point].x = sign * x;
                valid.blocks[0].stitches[point].y = sign * y;
                assert!(validate(&valid, hoop).is_ok());
                let mut invalid = valid.clone();
                invalid.blocks[0].stitches[point].x += sign;
                assert!(validate(&invalid, hoop).is_err());
                invalid = valid;
                invalid.blocks[0].stitches[point].y += sign;
                assert!(encode(&invalid, hoop).is_err());
            }
        }
    }
    let mut invalid = job(&[1]);
    invalid.blocks[0].stitches[0].x = i32::MIN;
    assert!(encode(&invalid, Hoop::B).is_err());
}

#[test]
fn reject_empty_jobs_empty_sections_and_invalid_threads() {
    for ids in [&[][..], &[0], &[79], &[1, 255]] {
        assert!(validate(&job(ids), Hoop::B).is_err());
        assert!(encode(&job(ids), Hoop::B).is_err());
    }
    let mut invalid = job(&[1]);
    invalid.blocks[0].stitches.remove(0);
    assert!(encode(&invalid, Hoop::C).is_err());
    let mut invalid = job(&[1, 2]);
    invalid.blocks[1].stitches.truncate(1);
    assert!(validate(&invalid, Hoop::C).is_err());
    invalid.blocks[1].stitches.clear();
    assert!(validate(&invalid, Hoop::C).is_err());
}

#[test]
fn stop_and_point_budgets_include_control_records() {
    assert!(validate(&job(&[1; 12]), Hoop::A).is_ok());
    assert!(validate(&job(&[1; 13]), Hoop::A).is_err());
    let mut plan = job(&[1]);
    plan.blocks[0].stitches.extend((0..63_996).map(|i| Stitch {
        x: i % 2 * 20,
        y: 0,
        jump: false,
    }));
    assert_eq!(word(&encode(&plan, Hoop::C).unwrap(), 28), 64_000);
    plan.blocks[0].stitches.push(Stitch {
        x: 0,
        y: 0,
        jump: false,
    });
    assert!(validate(&plan, Hoop::C).unwrap_err().contains("64,000"));
    assert!(encode(&plan, Hoop::C).is_err());
}

#[test]
fn thread_ids_and_retail_numbers_are_distinct() {
    let chart = chart();
    assert_eq!(chart.len(), 78);
    assert_eq!(chart[0].name, "Black 002");
    assert_eq!(chart[9].rgb, [255, 0, 0]);
    assert_eq!(chart[77].name, "Bamboo 224");
    for (i, thread) in chart.iter().enumerate() {
        assert_eq!(thread.id as usize, i + 1);
        assert_eq!(
            word(&encode(&job(&[thread.id]), Hoop::C).unwrap(), 116),
            i as i32 + 1
        );
    }
}

#[test]
fn timestamps_have_fixed_width_across_leap_days_and_bad_clocks() {
    assert_eq!(timestamp(0), "19700101000000");
    assert_eq!(timestamp(951_782_400), "20000229000000");
    assert_eq!(timestamp(951_868_799), "20000229235959");
    assert_eq!(timestamp(951_868_800), "20000301000000");
    assert_eq!(timestamp(u64::MAX), "99991231235959");
}
