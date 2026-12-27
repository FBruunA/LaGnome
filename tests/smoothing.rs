//! Exercise the same public preview and export entry points as the desktop.
use image::{Rgba, RgbaImage};
use lagnome::{
    jef,
    model::{Hoop, Plan, Settings, Stitch, Zone},
    studio,
};

fn fixture() -> (RgbaImage, Settings) {
    // At 0.5 mm per pixel, a ring of radii 2.5 and 7.5 mm is centered
    // 10 mm left of the origin. A smaller same-color disk is excluded.
    let image = RgbaImage::from_fn(80, 40, |x, y| {
        let u = 2 * x as i32 + 1;
        let v = 2 * y as i32 + 1 - 40;
        let r2 = (u - 40).pow(2) + v * v;
        let ink = (100..=900).contains(&r2) || (u - 120).pow(2) + v * v <= 400;
        Rgba([255, 0, 0, if ink { 255 } else { 0 }])
    });
    let settings = Settings {
        hoop: Hoop::C,
        width: 40.,
        mode: "outline".into(),
        cleanup: 0.,
        exclude: vec![[0, 1]],
        ..Settings::default()
    };
    (image, settings)
}

fn drops(plan: &Plan) -> Vec<Stitch> {
    plan.blocks
        .iter()
        .flat_map(|b| &b.stitches)
        .filter(|p| !p.jump)
        .copied()
        .collect()
}

fn radius(p: &Stitch) -> f64 {
    f64::from(p.x + 100).hypot(f64::from(p.y)) / 10.
}

#[test]
fn smoothing_shortens_the_stepped_outline_and_changes_the_export() {
    let (image, mut s) = fixture();
    assert_eq!(s.smoothing, 65);
    let mut samples = vec![];
    for level in [0, 1, 65, 100] {
        s.smoothing = level;
        let (plan, _, shapes) = studio::preview(&image, &s).unwrap();
        let ids: Vec<_> = shapes
            .iter()
            .map(|p| (p.source, p.region, p.excluded))
            .collect();
        assert_eq!(ids, [(0, 0, false), (0, 1, true)]);
        let paths = &shapes[0].paths;
        assert_eq!(paths.len(), 2);
        let perimeter: f64 = paths
            .iter()
            .flat_map(|path| path.windows(2))
            .map(|w| (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1]))
            .sum();
        jef::validate(&plan, s.hoop).unwrap();
        let preview = jef::encode(&plan, s.hoop).unwrap();
        let export = studio::export(&image, &s).unwrap();
        assert_eq!(preview[24..], export[24..]); // Ignore export time.
        samples.push((perimeter, drops(&plan)));
    }
    assert!(samples[3].0 < samples[0].0);
    assert_ne!(samples[0].1, samples[2].1);
    assert_ne!(samples[2].1, samples[3].1);
    s.smoothing = 101;
    assert!(studio::preview(&image, &s).is_err());
    assert!(studio::export(&image, &s).is_err());
}

#[test]
fn local_fills_preserve_the_hole_exclusion_and_exact_pause() {
    let (image, mut s) = fixture();
    for level in [0, 65, 100] {
        s.smoothing = level;
        for pattern in lagnome::model::FILL_PATTERNS {
            s.zones = vec![Zone {
                overrides: None,
                source: 0,
                region: 0,
                mode: "fill".into(),
                pattern: pattern.into(),
                scale: 100,
                angle: 37.,
                spacing: 0.55,
                length: 2.5,
                underlay: false,
            }];
            s.marks.clear();
            let (base, _) = studio::slice(&image, &s).unwrap();
            assert_eq!(base.blocks.len(), 1);
            let points = drops(&base);
            assert!(points.iter().all(|p| (1.5..=8.5).contains(&radius(p))));
            assert!(points.iter().any(|p| (4.0..=6.0).contains(&radius(p))));
            s.marks = vec![17];
            let (pinned, _, _) = studio::preview(&image, &s).unwrap();
            assert_eq!(pinned.blocks.len(), 2);
            assert_eq!(
                pinned.blocks[0].stitches.iter().filter(|p| !p.jump).count(),
                17
            );
            assert_eq!(points, drops(&pinned));
            let exported = studio::export(&image, &s).unwrap();
            assert_eq!(exported[24..], jef::encode(&pinned, s.hoop).unwrap()[24..]);
        }
    }
}
