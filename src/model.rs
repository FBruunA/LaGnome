use serde::{Deserialize, Serialize};

/// Registry order is also the reading order of the twelve-patch sampler.
pub const FILL_PATTERNS: [&str; 12] = [
    "tatami",
    "wave",
    "crosshatch",
    "zigzag",
    "scallop",
    "honeycomb",
    "diamond",
    "ripple",
    "grain",
    "herringbone",
    "lattice",
    "steps",
];

pub(crate) fn new_fill(pattern: &str) -> bool {
    FILL_PATTERNS[8..].contains(&pattern)
}

fn default_scale() -> u16 {
    100
}

fn original_scale(scale: &u16) -> bool {
    *scale == default_scale()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Hoop {
    A,
    B,
    C,
}
impl Hoop {
    pub fn size(self) -> (f64, f64) {
        match self {
            Self::A => (126., 110.),
            Self::B => (140., 200.),
            Self::C => (50., 50.),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Thread {
    pub id: u8,
    pub name: String,
    pub rgb: [u8; 3],
}

// Absolute coordinates in tenths of a millimeter from hoop center, +x right, +y down.
// Each block begins with a jump to the first point. Never store relative deltas here.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub struct Stitch {
    pub x: i32,
    pub y: i32,
    pub jump: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Block {
    pub thread: u8, // Janome chart id
    pub stitches: Vec<Stitch>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Plan {
    pub blocks: Vec<Block>,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub hoop: Hoop,
    pub width: f64,    // mm before rotation, preserve aspect
    pub rotation: i32, // clockwise, 0,90,180,270
    pub mirror: bool,  // horizontal before rotation
    pub x: f64,
    pub y: f64, // mm from center, +y down
    pub colors: usize,
    pub background: bool, // true removes edge background
    pub cleanup: f64,     // mm, remove details smaller than this
    pub smoothing: u8,    // 0 = original trace, 1..=100 = contour smoothing
    pub mode: String,     // fill, outline, both, bean
    pub pattern: String,
    /// Motif size as a percentage, independent of maximum stitch length.
    #[serde(skip_serializing_if = "original_scale")]
    pub scale: u16,
    pub zones: Vec<Zone>,
    /// Retain the original mask for projects saved before precise tracing.
    pub precise_trace: bool,
    /// Version 4 uses local ink evidence and checks fill travel against the
    /// fitted contours. Omit false to preserve existing catalogue identities.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub adaptive_trace: bool,
    /// Connected components of the automatically removed backdrop to stitch.
    pub keep_background: Vec<usize>,
    pub area_threads: Vec<AreaThread>,
    /// A final running stitch on the union of kept areas, or just the selection.
    pub black_outline: bool,
    pub outline_areas: Vec<[usize; 2]>,
    pub spacing: f64, // mm
    pub length: f64,  // mm
    pub angle: f64,   // degrees
    pub underlay: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub multicolor: Option<Box<ThreadBackup>>,
    pub order: Vec<Layer>, // empty means use automatic. otherwise order by source index
    pub marks: Vec<usize>, // 1-based sewn stitch indices for additional stop points
    pub exclude: Vec<[usize; 2]>, // [source index, connected region index] for skipped areas
}

/// A thread assignment follows its connected component, independent of
/// pattern edits, source-layer ordering and the chosen sewing route.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct AreaThread {
    pub source: usize,
    pub region: usize,
    pub thread: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Layer {
    pub source: usize, // index into automatic palette
    pub thread: u8,    // Janome ID
    pub enabled: bool,
    pub pause: bool, // force a stop before this layer even if adjacent thread identical
    pub stops: usize, // evenly spaced EXTRA pauses within this layer, 0..=3
}

/// Original palette and pins while previewing one spool.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThreadBackup {
    pub order: Vec<Layer>,
    pub marks: Vec<usize>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            hoop: Hoop::A,
            width: 90.,
            rotation: 0,
            mirror: false,
            x: 0.,
            y: 0.,
            colors: 5,
            background: false,
            cleanup: 0.6,
            smoothing: 65,
            mode: "both".into(),
            pattern: "tatami".into(),
            scale: default_scale(),
            zones: vec![],
            precise_trace: false,
            adaptive_trace: false,
            keep_background: vec![],
            area_threads: vec![],
            black_outline: false,
            outline_areas: vec![],
            spacing: 0.45,
            length: 3.0,
            angle: 0.,
            underlay: false,
            multicolor: None,
            order: vec![],
            marks: vec![],
            exclude: vec![],
        }
    }
}

impl Settings {
    /// A legacy mask can use new motifs without changing source IDs or
    /// forcing the user to retrace and reapply all area edits.
    pub(crate) fn needs_v4(&self) -> bool {
        self.adaptive_trace
            || new_fill(&self.pattern)
            || !original_scale(&self.scale)
            || self.zones.iter().any(|z| {
                new_fill(&z.pattern)
                    || !original_scale(&z.scale)
                    || z.overrides
                        .as_ref()
                        .is_some_and(|fields| fields.contains(&StyleField::Scale))
            })
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct Shape {
    pub source: usize,
    /// Source ID of the layer sewing this area. A new standalone spool has no source layer.
    pub layer: Option<usize>,
    pub background: bool,
    pub rgb: [u8; 3],
    pub region: usize,
    pub thread: u8,
    pub excluded: bool,
    pub paths: Vec<Vec<[f64; 2]>>,
    /// Exact non-jump extents in the same 0.1 mm hoop coordinates as Plan.
    pub bounds: Option<[i32; 4]>,
    pub sewn: usize,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum StyleField {
    Mode,
    Pattern,
    Scale,
    Spacing,
    Length,
    Angle,
    Underlay,
}

/// A local stitch recipe. Its region ID comes from the trace, before
/// the color order or the choice of travel route changes.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Zone {
    /// Missing for full recipes from older projects and the pattern sampler.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub overrides: Option<Vec<StyleField>>,
    pub source: usize,
    pub region: usize,
    pub mode: String,
    pub pattern: String,
    #[serde(default = "default_scale", skip_serializing_if = "original_scale")]
    pub scale: u16,
    pub spacing: f64,
    pub length: f64,
    pub angle: f64,
    pub underlay: bool,
}
