//! Offline, printable companion to a validated JEF stitch plan.
use crate::{
    document::Document,
    jef,
    model::{Plan, Settings},
    studio,
};
use base64::{Engine as _, engine::general_purpose::STANDARD as B64};
use std::fmt::Write as _;

pub(crate) fn render(doc: &Document, settings: &Settings) -> Result<String, String> {
    let (plan, _) = studio::slice(&doc.image, settings)?;
    run_sheet(doc, settings, &plan)
}

fn escape(text: &str) -> String {
    let mut result = String::new();
    for ch in text.chars() {
        match ch {
            '&' => result.push_str("&amp;"),
            '<' => result.push_str("&lt;"),
            '>' => result.push_str("&gt;"),
            '"' => result.push_str("&quot;"),
            '\'' => result.push_str("&#39;"),
            '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}' => {}
            c if c.is_control() => result.push(' '),
            c => result.push(c),
        }
    }
    result
}

fn count(value: usize) -> String {
    if value < 1000 {
        value.to_string()
    } else {
        format!("{},{:03}", value / 1000, value % 1000)
    }
}

fn run_sheet(doc: &Document, s: &Settings, plan: &Plan) -> Result<String, String> {
    // Use the writer's checks and point accounting before indexing the chart,
    // accumulating integer extents or constructing any output file.
    let points = jef::point_count(plan, s.hoop)?;
    let chart = jef::chart();
    let mut paths = String::new();
    let mut rows = String::new();
    let mut seen = std::collections::BTreeSet::new();
    let mut pale = 0;
    let mut pauses = 0usize;
    let mut total = 0usize;
    let mut jumps = 0usize;
    let mut length = 0.;
    let (mut x, mut y) = (0, 0);
    let mut left = i32::MAX;
    let mut top = i32::MAX;
    let mut right = i32::MIN;
    let mut bottom = i32::MIN;
    for (i, block) in plan.blocks.iter().enumerate() {
        let n = i + 1;
        let thread = &chart[usize::from(block.thread) - 1];
        let [r, g, b] = thread.rgb;
        let color = format!("#{r:02x}{g:02x}{b:02x}");
        let start = total;
        let mut section_len = 0.;
        let mut path = String::new();
        for p in &block.stitches {
            if p.jump {
                jumps += 1;
                write!(path, "M{} {}", p.x, p.y).unwrap();
            } else {
                total += 1;
                write!(path, "L{} {}", p.x, p.y).unwrap();
                section_len += f64::from(p.x - x).hypot(f64::from(p.y - y)) / 10_000.;
                left = left.min(p.x);
                top = top.min(p.y);
                right = right.max(p.x);
                bottom = bottom.max(p.y);
            }
            (x, y) = (p.x, p.y);
        }
        length += section_len;
        if seen.insert(block.thread)
            && 2126 * u32::from(r) + 7152 * u32::from(g) + 722 * u32::from(b) > 2_220_000
        {
            pale += 1;
        }
        let same = i > 0 && plan.blocks[i - 1].thread == block.thread;
        let action = if i == 0 {
            "Load first"
        } else if same {
            pauses += 1;
            if s.marks.contains(&start) {
                "Pinned · Keep spool"
            } else {
                "Pause · Keep spool"
            }
        } else {
            "Change thread"
        };
        let tone = if same { "hold" } else { "" };
        let name = escape(&thread.name);
        let first = count(start + 1);
        let last = count(total);
        let stitches = count(total - start);
        writeln!(
            paths,
            r#"<path data-section="{n}" stroke="{color}" d="{path}"/>"#
        )
        .unwrap();
        writeln!(rows,r##"<tr data-start="{start}" data-thread="{id}">
<th scope="row">{n:02}</th>
<td class="thread"><svg viewBox="0 0 24 24" aria-hidden="true"><rect x="3" y="2" width="18" height="20" rx="3" fill="{color}" stroke="#40574e" stroke-opacity=".44"/><path d="M3 9L21 5M3 13L21 9M3 17L21 13M3 21L21 17" stroke="white" opacity=".3"/></svg>{name}</td>
<td class="action {tone}">{action}</td>
<td class="range">{first}–{last}</td>
<td class="amount">{stitches}</td>
<td class="tick"><input type="checkbox" aria-label="Section {n} complete"></td>
</tr>"##, id=block.thread).unwrap();
    }
    let sections = plan.blocks.len();
    let stops = sections - 1;
    let changes = stops - pauses;
    let spools = seen.len();
    // Keep white thread visible on paper without drawing any artificial paths.
    let field = if pale == spools {
        "#637571"
    } else if pale > 0 {
        "#a6b0ad"
    } else {
        "#eeefe9"
    };
    let hoop = s.hoop;
    let (w, h) = hoop.size();
    let (half_w, half_h) = ((w * 5.) as i32, (h * 5.) as i32);
    let (width, height) = (half_w * 2, half_h * 2);
    let sewn_w = f64::from(right - left) / 10.;
    let sewn_h = f64::from(bottom - top) / 10.;
    let clearance = f64::from((half_w - right.max(-left)).min(half_h - bottom.max(-top))) / 10.;
    let mut notes = String::new();
    if pauses > 0 {
        notes.push_str("<li>Keep the current thread at same-spool pauses, even if a placeholder color appears.</li>");
    }
    for warning in &plan.warnings {
        writeln!(notes, "<li>{}</li>", escape(warning)).unwrap();
    }
    let display = doc.display_name();
    let mut name = display.chars().take(78).collect::<String>();
    if name.len() < display.len() {
        name.push('…');
    }
    let name = escape(&name);
    let suggested = escape(&doc.machine_name());
    let version = env!("CARGO_PKG_VERSION");
    let style = include_str!("../ui/sheet.css");
    let logo = B64.encode(include_bytes!("../ui/gnome.png"));
    let density = if sections > 8 { "compact" } else { "regular" };
    let max_sections = jef::MAX_SECTIONS;
    let limit = count(jef::MAX_POINTS);
    let points = count(points);
    let stitches = count(total);
    let describe = |n, noun: &str| format!("{} {noun}{}", count(n), if n == 1 { "" } else { "s" });
    let jumps = describe(jumps, "jump");
    let changes = describe(changes, "thread change");
    let pauses = describe(pauses, "same-thread pause");
    let gap_warning = if clearance < 2.0 { "near" } else { "" };
    Ok(format!(
        r##"<!doctype html>
<html lang="en"><head>
<meta charset="utf-8">
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; style-src 'unsafe-inline'; img-src data:; base-uri 'none'; form-action 'none'">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>LaGnome · Thread run sheet · {name}</title>
<style>{style}</style></head>
<body class="{density}"><main>
<header><img alt="" src="data:image/png;base64,{logo}"><div><strong>LaGnome</strong><small>Janome Memory Craft 350E</small></div>
<div class="type"><b>Thread run sheet</b><small>Hoop {hoop:?} · {w} × {h} mm</small></div></header>
<h1><bdi>{name}</bdi></h1>
<section class="design" aria-label="Stitch plan">
<figure>
<svg class="diagram" role="img" aria-label="Sewn paths in hoop {hoop:?}, shown from the front" viewBox="-{half_w} -{half_h} {width} {height}">
<rect x="-{half_w}" y="-{half_h}" width="{width}" height="{height}" rx="15" fill="{field}" stroke="#799589" stroke-width="6"/>
<path d="M-{half_w} 0H{half_w}M0 -{half_h}V{half_h}" fill="none" stroke="#98aaa0" stroke-dasharray="14 12" stroke-width="2"/>
<g fill="none" stroke-width="3.8" stroke-linecap="round" stroke-linejoin="round">{paths}</g></svg>
<figcaption>Hoop placement · Scale varies</figcaption></figure>
<div class="details">
<dl class="stats">
<div><dt>Stitches</dt><dd>{stitches}</dd></div>
<div><dt>Spools</dt><dd>{spools}</dd></div>
<div><dt>Stops</dt><dd>{stops}</dd></div>
</dl>
<dl class="setup">
<div><dt>Stitched size</dt><dd>{sewn_w:.1} × {sewn_h:.1} mm</dd></div>
<div class="{gap_warning}"><dt>Closest hoop edge</dt><dd>{clearance:.1} mm</dd></div>
<div><dt>Stitched path</dt><dd>{length:.1} m · {jumps}</dd></div>
<div><dt>JEF points</dt><dd>{points} / {limit}</dd></div>
<div><dt>Suggested JEF name</dt><dd>{suggested}</dd></div>
</dl></div></section>
<div class="section-title"><h2>Sewing order</h2><span>{sections} / {max_sections} sections · {changes} · {pauses}</span></div>
<table aria-label="Sections in sewing order">
<thead><tr><th>Step</th><th>Janome thread</th><th>At start</th><th class="range">Stitch range</th><th class="amount">Count</th><th class="tick">Done</th></tr></thead>
<tbody>{rows}</tbody></table>
<section class="checks"><h2>Before sewing</h2><ul>
<li>Match the Janome thread numbers to your spools. Printed colors are approximate.</li>
<li>Confirm hoop {hoop:?} and orientation on the machine. Run Trace to check clearance, then test on scrap.</li>
{notes}</ul></section>
<p class="fine">Jumps and stops count toward the JEF point limit. Path length excludes jumps, bobbin thread and waste.</p>
<footer><span>LaGnome {version} · 350E</span><span>JEF destination &nbsp; <b>Embf5 / MyDesign</b></span></footer>
</main><p class="print-tip">Use your browser’s Print command for A4 or US Letter. Check off each section as you sew.</p>
</body></html>"##
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        bridge::{self, Request},
        model::{Block, Hoop, Stitch},
    };

    fn section(thread: u8, x: i32) -> Block {
        Block {
            thread,
            stitches: vec![
                Stitch {
                    x,
                    y: 0,
                    jump: true,
                },
                Stitch {
                    x: x + 1,
                    y: 0,
                    jump: false,
                },
                Stitch {
                    x: x + 4,
                    y: 3,
                    jump: false,
                },
            ],
        }
    }

    #[test]
    fn exact_order_bounds_and_writer_limits() {
        let doc = Document::sample().unwrap();
        let s = Settings {
            marks: vec![2],
            ..Default::default()
        };
        let plan = Plan {
            blocks: vec![
                section(3, -200),
                section(3, 200),
                section(1, 100),
                section(3, 0),
            ],
            warnings: vec![],
        };
        let file = jef::encode(&plan, s.hoop).unwrap();
        let points = u32::from_le_bytes(file[28..32].try_into().unwrap());
        let html = run_sheet(&doc, &s, &plan).unwrap();
        assert!(html.contains(&format!(">{points} / 64,000<")));
        assert!(html.contains("40.3 × 0.3 mm"));
        assert!(html.contains("<dt>Spools</dt><dd>2</dd>"));
        assert!(html.contains("<dt>Stops</dt><dd>3</dd>"));
        assert!(html.contains(r#"<tr data-start="2" data-thread="3">"#));
        assert!(html.contains("Pinned · Keep spool"));
        assert_eq!(html.matches("Change thread").count(), 2);
        assert!(html.contains("M-200 0L-199 0L-196 3"));
        assert!(html.contains("7–8"));
    }

    #[test]
    fn white_thread_has_a_contrasting_hoop() {
        let doc = Document::sample().unwrap();
        let plan = Plan {
            blocks: vec![section(2, 0)],
            warnings: vec![],
        };
        let html = run_sheet(&doc, &doc.settings, &plan).unwrap();
        assert!(html.contains("fill=\"#637571\""));
        assert!(html.contains("stroke=\"#ffffff\""));
        assert!(html.contains("1 jump<"));
    }

    #[test]
    fn text_cannot_inject_active_content() {
        let mut doc = Document::sample().unwrap();
        doc.name = "</title><script>1</script><img src=x>&\"'\u{202e}.svg".into();
        let plan = Plan {
            blocks: vec![section(1, 0)],
            warnings: vec!["<iframe></iframe>".into()],
        };
        let html = run_sheet(&doc, &doc.settings, &plan).unwrap();
        for unsafe_tag in [
            "<script",
            "<iframe",
            "<img src=x",
            "\u{202e}",
            "http://",
            "https://",
        ] {
            assert!(!html.contains(unsafe_tag), "{unsafe_tag}");
        }
        assert!(html.contains("&lt;script&gt;"));
        assert!(html.contains("&lt;iframe&gt;"));
        assert!(html.contains("default-src 'none'"));
    }

    #[test]
    fn unsupported_machine_files_never_replace_a_sheet() {
        let doc = Document::sample().unwrap();
        for blocks in [
            vec![],
            vec![section(0, 0)],
            vec![section(1, 0); 13],
            vec![section(1, 300)],
        ] {
            let plan = Plan {
                blocks,
                warnings: vec![],
            };
            let s = Settings {
                hoop: Hoop::C,
                ..Default::default()
            };
            assert!(run_sheet(&doc, &s, &plan).is_err());
        }
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("sheet.html");
        std::fs::write(&path, "previous sheet").unwrap();
        let req = Request::Sheet {
            settings: Settings {
                width: 0.,
                ..Default::default()
            },
        };
        assert!(bridge::write(&doc, &req, &path).is_err());
        assert_eq!(std::fs::read_to_string(path).unwrap(), "previous sheet");
    }
}
