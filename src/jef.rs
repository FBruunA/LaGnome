//! Janome Memory Craft 350E JEF export. See MACHINE.md for format references.
//! All numbers in the stitch stream are in tenths of a millimeter.

mod palette;
use crate::model::{Hoop, Plan, Thread};
use palette::THREADS;
use std::time::{SystemTime, UNIX_EPOCH};

pub(crate) const MAX_SECTIONS: usize = 12;
pub(crate) const MAX_POINTS: usize = 64_000;
const HEADER: usize = 0x74;
const CHANGE: [u8; 4] = [0x80, 0x01, 0, 0];
const JUMP: [u8; 2] = [0x80, 0x02];
const END: [u8; 2] = [0x80, 0x10];

/// Entry zero in this vector has file ID 1. JEF ID 0 is reserved for pauses.
pub fn chart() -> Vec<Thread> {
    THREADS
        .iter()
        .enumerate()
        .map(|(index, &(color, name))| {
            let [_, r, g, b] = color.to_be_bytes();
            Thread {
                id: (index + 1) as u8,
                name: name.into(),
                rgb: [r, g, b],
            }
        })
        .collect()
}

fn hoop_code(hoop: Hoop) -> u32 {
    match hoop {
        Hoop::A => 3,
        Hoop::B => 2,
        Hoop::C => 1,
    }
}

/// Construct the stream first. This makes the byte count in the final header
/// exact even for a run of split jumps or several pauses on the same thread.
#[derive(Default)]
struct Stream {
    palette: Vec<u8>,
    bytes: Vec<u8>,
    // Distances from origin, including travel and the initial hoop center.
    // Keep asymmetric extents so translated artwork retains its placement.
    edges: [i32; 4],
}

impl Stream {
    fn build(plan: &Plan, hoop: Hoop) -> Result<Self, String> {
        if plan.blocks.is_empty() {
            return Err("No stitches to export. Enable a color or reduce cleanup.".into());
        }
        if plan.blocks.len() > MAX_SECTIONS {
            return Err(format!(
                "{} sections exceed LaGnome’s limit of {MAX_SECTIONS}. Use fewer colors or remove pauses.",
                plan.blocks.len()
            ));
        }
        let (width, height) = hoop.size();
        let half_x = (width * 5.) as i32;
        let half_y = (height * 5.) as i32;
        let mut stream = Self::default();
        let (mut x, mut y) = (0, 0);
        for (i, block) in plan.blocks.iter().enumerate() {
            let section = i + 1;
            if !(1..=THREADS.len()).contains(&usize::from(block.thread)) {
                return Err(format!(
                    "Choose a valid Janome thread for section {section}."
                ));
            }
            if !block.stitches.first().is_some_and(|s| s.jump) {
                return Err(format!(
                    "Section {section} needs a starting jump. Slice the design again."
                ));
            }
            if i != 0 {
                stream.bytes.extend_from_slice(&CHANGE);
            }
            // Repeated identical palette IDs may be collapsed by a machine.
            // Alternate the actual ID with the dummy ID on each forced pause,
            // as in the pyembroidery JEF stop convention.
            let repeat = stream.palette.last() == Some(&block.thread);
            stream.palette.push(if repeat { 0 } else { block.thread });
            let mut sewn = false;
            for s in &block.stitches {
                // Check before taking differences or negating untrusted i32s.
                if !(-half_x..=half_x).contains(&s.x) || !(-half_y..=half_y).contains(&s.y) {
                    return Err(format!(
                        "Section {section} leaves hoop {hoop:?} ({width} × {height} mm). Recenter or reduce the design."
                    ));
                }
                let edges = [-s.x, -s.y, s.x, s.y];
                for (extent, distance) in stream.edges.iter_mut().zip(edges) {
                    *extent = (*extent).max(distance);
                }
                // Coordinates in the UI increase downwards. JEF Y increases upwards.
                stream.motion(s.x - x, y - s.y, s.jump);
                (x, y) = (s.x, s.y);
                sewn |= !s.jump;
                // The header counts 16-bit words, including jumps (two),
                // section changes (two), and a final end record (one).
                if stream.bytes.len() + END.len() > 2 * MAX_POINTS {
                    return Err("Over 64,000 JEF points including jumps and stops. Reduce size, increase row spacing or simplify details.".into());
                }
            }
            if !sewn {
                return Err(format!(
                    "Section {section} has no stitches. Remove a pause or disable that layer."
                ));
            }
        }
        stream.bytes.extend_from_slice(&END);
        Ok(stream)
    }

    fn motion(&mut self, dx: i32, dy: i32, jump: bool) {
        let squared = dx * dx + dy * dy;
        // Reserve headroom for rounding both axes on long diagonal moves.
        // Interpolate from the original point to avoid cumulative drift.
        let steps = if squared <= 127 * 127 {
            1
        } else {
            (f64::from(squared).sqrt() / 125.).ceil() as i32
        };
        let (mut last_x, mut last_y) = (0, 0);
        for i in 1..=steps {
            let (x, y) = (dx * i / steps, dy * i / steps);
            let (a, b) = (x - last_x, y - last_y);
            debug_assert!(a * a + b * b <= 127 * 127);
            if jump {
                self.bytes.extend_from_slice(&JUMP);
            }
            self.bytes.extend_from_slice(&[a as u8, b as u8]);
            (last_x, last_y) = (x, y);
        }
    }

    /// The JEF header has a fixed sequence of legacy hoop clearances.
    /// A hoop that cannot contain the job is marked by four -1 values.
    fn clearance(&self, x: i32, y: i32) -> [i32; 4] {
        let [left, top, right, bottom] = self.edges;
        let margins = [x - left, y - top, x - right, y - bottom];
        if margins.iter().any(|&v| v < 0) {
            [-1; 4]
        } else {
            margins
        }
    }
}

/// Same preflight as export, including split moves and header point limits.
pub fn validate(plan: &Plan, hoop: Hoop) -> Result<(), String> {
    point_count(plan, hoop).map(|_| ())
}

/// Two-byte points in the complete machine stream, including its end record.
pub(crate) fn point_count(plan: &Plan, hoop: Hoop) -> Result<usize, String> {
    Stream::build(plan, hoop).map(|stream| stream.bytes.len() / 2)
}

/// Encode a complete JEF file with one palette entry per sewn section.
pub fn encode(plan: &Plan, hoop: Hoop) -> Result<Vec<u8>, String> {
    let stream = Stream::build(plan, hoop)?;
    let offset = HEADER + 8 * stream.palette.len();
    let mut out = Vec::with_capacity(offset + stream.bytes.len());
    out.extend_from_slice(&(offset as u32).to_le_bytes());
    out.extend_from_slice(&0x14_u32.to_le_bytes());
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    out.extend_from_slice(timestamp(now.as_secs()).as_bytes());
    out.extend_from_slice(&[0, 0]);
    out.extend_from_slice(&(stream.palette.len() as u32).to_le_bytes());
    out.extend_from_slice(&((stream.bytes.len() / 2) as u32).to_le_bytes());
    out.extend_from_slice(&hoop_code(hoop).to_le_bytes());
    for extent in stream.edges {
        out.extend_from_slice(&extent.to_le_bytes());
    }
    // Legacy 110×110, 50×50, 140×200 and custom (use machine maximum).
    for (x, y) in [(550, 550), (250, 250), (700, 1000), (700, 1000)] {
        for margin in stream.clearance(x, y) {
            out.extend_from_slice(&margin.to_le_bytes());
        }
    }
    for &id in &stream.palette {
        out.extend_from_slice(&u32::from(id).to_le_bytes());
    }
    for _ in &stream.palette {
        out.extend_from_slice(&13_u32.to_le_bytes());
    }
    debug_assert_eq!(out.len(), offset);
    out.extend_from_slice(&stream.bytes);
    Ok(out)
}

// JEF timestamps are fourteen unseparated ASCII digits. Use UTC so the
// exporter is independent of platform time-zone settings and locale.
fn timestamp(seconds: u64) -> String {
    let seconds = seconds.min(253_402_300_799); // 9999-12-31 23:59:59 UTC
    let mut days = seconds / 86_400;
    let mut year = 1970;
    let mut months = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    loop {
        months[1] = if year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) {
            29
        } else {
            28
        };
        let length: u64 = months.iter().sum();
        if days < length {
            break;
        }
        year += 1;
        days -= length;
    }
    let mut month = 1;
    for length in months {
        if days < length {
            break;
        }
        days -= length;
        month += 1;
    }
    format!(
        "{year:04}{month:02}{:02}{:02}{:02}{:02}",
        days + 1,
        seconds / 3600 % 24,
        seconds / 60 % 60,
        seconds % 60
    )
}

#[cfg(test)]
mod tests;
