//! Single entry point used for preview, project edits and machine output.
use crate::{
    digitize, jef,
    model::{Block, Plan, Settings, Stitch},
};
use image::RgbaImage;

pub fn check_settings(s: &Settings) -> Result<(), String> {
    if s.adaptive_trace && !s.precise_trace {
        return Err("The trace settings conflict. Retrace the image to continue.".into());
    }
    let has_background = s.precise_trace && s.background;
    let sources = s.colors.saturating_add(usize::from(has_background));
    let mut kept = std::collections::HashSet::new();
    if (!has_background && !s.keep_background.is_empty())
        || s.keep_background.len() > 24_000
        || s.keep_background
            .iter()
            .any(|&id| id >= 24_000 || !kept.insert(id))
    {
        return Err(
            "Invalid or duplicate restored background area. Reset background edits.".into(),
        );
    }
    let valid_style = |mode: &str, pattern: &str| {
        matches!(mode, "fill" | "outline" | "both" | "bean")
            && crate::model::FILL_PATTERNS.contains(&pattern)
    };
    if s.zones.len() > 24_000
        || s.zones.iter().any(|z| {
            z.overrides.as_ref().is_some_and(|keys| {
                keys.len() > 7 || keys.iter().enumerate().any(|(i, k)| keys[..i].contains(k))
            }) || z.source >= sources
                || !(60..=180).contains(&z.scale)
                || !valid_style(&z.mode, &z.pattern)
                || !(0.3..=1.5).contains(&z.spacing)
                || !(1.0..=5.).contains(&z.length)
                || !(0.0..=180.).contains(&z.angle)
        })
    {
        return Err("Invalid local stitch settings. Reset the zone and try again.".into());
    }
    if !valid_style(&s.mode, &s.pattern)
        || !(60..=180).contains(&s.scale)
        || !matches!(s.rotation, 0 | 90 | 180 | 270)
        || !(1..=12).contains(&s.colors)
        || !(0.3..=1.5).contains(&s.spacing)
        || !(1.0..=5.).contains(&s.length)
        || !(0.0..=180.).contains(&s.angle)
        || !(0.0..=6.).contains(&s.cleanup)
        || s.smoothing > 100
        || !(1.0..=200.).contains(&s.width)
        || !(-100.0..=100.0).contains(&s.x)
        || !(-100.0..=100.0).contains(&s.y)
    {
        return Err("Size, position or stitch setting is outside the available range.".into());
    }
    let mut assigned = std::collections::HashSet::new();
    if s.area_threads.len() > 24_000
        || s.area_threads.iter().any(|a| {
            a.source >= sources
                || a.region >= 24_000
                || !(1..=78).contains(&a.thread)
                || !assigned.insert((a.source, a.region))
        })
    {
        return Err("Invalid or duplicate area thread. Reset area colors and try again.".into());
    }
    let mut outlined = std::collections::HashSet::new();
    if s.outline_areas.len() > 24_000
        || s.outline_areas.iter().any(|&[source, region]| {
            source >= sources || region >= 24_000 || !outlined.insert([source, region])
        })
    {
        return Err("Invalid or duplicate outline area. Reset the outline and try again.".into());
    }
    if s.order.len() > sources
        || s.order
            .iter()
            .any(|l| l.source >= sources || !(1..=78).contains(&l.thread) || l.stops > 3)
    {
        return Err("Invalid thread settings. Reset the thread list to continue.".into());
    }
    if let Some(backup) = &s.multicolor
        && (backup.marks.len() > 64
            || backup.order.len() > sources
            || backup.order.iter().enumerate().any(|(i, l)| {
                l.source >= sources
                    || !(1..=78).contains(&l.thread)
                    || l.stops > 3
                    || backup.order[..i].iter().any(|o| o.source == l.source)
            }))
    {
        return Err("The saved multicolor palette is invalid.".into());
    }
    if s.exclude.len() > 50000 {
        return Err("Too many excluded regions. Reset the trace.".into());
    }
    if s.marks.len() > 64 {
        return Err("Remove pauses before adding another.".into());
    }
    Ok(())
}

pub fn slice(image: &RgbaImage, s: &Settings) -> Result<(Plan, Vec<u8>), String> {
    check_settings(s)?;
    let (mut plan, palette) = digitize::digitize(image, s)?;
    finish_plan(&mut plan, s)?;
    Ok((plan, palette))
}

pub fn preview(image: &RgbaImage, s: &Settings) -> Result<digitize::Digitized, String> {
    check_settings(s)?;
    let (mut plan, palette, shapes) = digitize::digitize_with_trace(image, s)?;
    finish_plan(&mut plan, s)?;
    Ok((plan, palette, shapes))
}

fn finish_plan(plan: &mut Plan, s: &Settings) -> Result<(), String> {
    place_marks(plan, &s.marks)?;
    if plan.blocks.windows(2).any(|p| p[0].thread == p[1].thread) {
        plan.warnings.push(
            "Same-thread pauses are experimental on the 350E. Test on scrap fabric first.".into(),
        );
    }
    Ok(())
}

fn place_marks(plan: &mut Plan, marks: &[usize]) -> Result<(), String> {
    if marks.is_empty() {
        return Ok(());
    }
    let mut positions = marks.to_vec();
    positions.sort_unstable();
    positions.dedup();
    let mut remaining = positions.into_iter().peekable();
    let mut count = 0;
    for block in std::mem::take(&mut plan.blocks) {
        let thread = block.thread;
        let mut current = Vec::new();
        let mut iter = block.stitches.into_iter().peekable();
        while let Some(stitch) = iter.next() {
            current.push(stitch);
            if stitch.jump {
                continue;
            }
            count += 1;
            if remaining.peek() == Some(&count) {
                remaining.next();
                if let Some(next) = iter.peek() {
                    plan.blocks.push(Block {
                        thread,
                        stitches: std::mem::take(&mut current),
                    });
                    if !next.jump {
                        current.push(Stitch {
                            jump: true,
                            ..stitch
                        });
                    }
                }
            }
        }
        plan.blocks.push(Block {
            thread,
            stitches: current,
        });
    }
    if remaining.next().is_some() {
        return Err(
            "A pause is outside the stitch path. Clear timeline pauses and slice again.".into(),
        );
    }
    Ok(())
}

pub fn export(image: &RgbaImage, s: &Settings) -> Result<Vec<u8>, String> {
    let (plan, _) = slice(image, s)?;
    jef::encode(&plan, s.hoop)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{document::Document, model::Hoop};

    #[test]
    fn exact_pauses_preserve_all_sewn_positions() {
        let doc = Document::sample().unwrap();
        let mut settings = doc.settings;
        let (original, _) = slice(&doc.image, &settings).unwrap();
        let sewn = |p: &Plan| {
            p.blocks
                .iter()
                .flat_map(|b| b.stitches.iter())
                .copied()
                .filter(|s| !s.jump)
                .collect::<Vec<_>>()
        };
        let points = sewn(&original);
        assert!(points.len() > 1000);
        settings.marks = vec![200, 30, 30];
        let (split, _) = slice(&doc.image, &settings).unwrap();
        assert_eq!(sewn(&split), points);
        assert_eq!(
            split.blocks[0].stitches.iter().filter(|s| !s.jump).count(),
            30
        );
        assert_eq!(split.blocks.len(), original.blocks.len() + 2);
        jef::validate(&split, settings.hoop).unwrap();
        settings.marks = vec![points.len() + 1];
        assert!(slice(&doc.image, &settings).is_err());
    }
    #[test]
    fn all_hoops_and_rotations_export() {
        let doc = Document::sample().unwrap();
        for (hoop, width) in [(Hoop::A, 100.), (Hoop::B, 133.), (Hoop::C, 46.)] {
            for rotation in [0, 90, 180, 270] {
                let s = Settings {
                    hoop,
                    width,
                    rotation,
                    mirror: rotation == 90,
                    ..Default::default()
                };
                let (plan, palette) = slice(&doc.image, &s).unwrap();
                assert_eq!(palette.len(), 5);
                assert_eq!(plan.blocks.len(), 5);
                jef::encode(&plan, s.hoop).unwrap();
            }
        }
    }
}
