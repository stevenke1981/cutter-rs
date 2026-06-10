use std::collections::HashMap;

pub const DARK_CUTOFF: u8 = 80;
pub const COVERAGE: f32 = 0.95;
pub const UNDO_LIMIT: usize = 50;
pub const TRIM_THRESHOLD: u8 = 245;

pub const IMAGE_EXTENSIONS: &[&str] = &[".png", ".jpg", ".jpeg", ".bmp", ".tiff", ".tif", ".webp"];

pub const MODE_NORMAL: &str = "normal";
pub const MODE_ADD_H: &str = "add_h";
pub const MODE_ADD_V: &str = "add_v";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineStyle {
    Solid,
    Dashed,
    Dotted,
    DashDot,
}

impl LineStyle {
    pub const ALL: [LineStyle; 4] = [
        LineStyle::Solid,
        LineStyle::Dashed,
        LineStyle::Dotted,
        LineStyle::DashDot,
    ];

    pub fn key(self) -> &'static str {
        match self {
            LineStyle::Solid => "style_solid",
            LineStyle::Dashed => "style_dashed",
            LineStyle::Dotted => "style_dotted",
            LineStyle::DashDot => "style_dashdot",
        }
    }

    pub fn dash_pattern(self) -> Option<(f32, f32)> {
        match self {
            LineStyle::Solid => None,
            LineStyle::Dashed => Some((8.0, 3.0)),
            LineStyle::Dotted => Some((2.0, 3.0)),
            LineStyle::DashDot => Some((8.0, 3.0)),
        }
    }
}

/// Stable insertion order for UI (do not iterate `HashMap` for layout).
pub const GRID_TEMPLATES: &[(&'static str, u32, u32)] = &[
    ("template_1x1", 1, 1),
    ("template_2x2", 2, 2),
    ("template_3x3", 3, 3),
    ("template_4x4", 4, 4),
    ("template_5x5", 5, 5),
    ("template_6x6", 6, 6),
];

pub const RATIO_TEMPLATES: &[(&'static str, u32, u32, u32)] = &[
    ("ratio_16_9", 3, 16, 9),
    ("ratio_4_3", 3, 4, 3),
    ("ratio_3_2", 3, 3, 2),
];

pub fn grid_templates() -> HashMap<&'static str, (u32, u32)> {
    GRID_TEMPLATES
        .iter()
        .map(|(k, r, c)| (*k, (*r, *c)))
        .collect()
}

pub fn ratio_templates() -> HashMap<&'static str, (u32, u32, u32)> {
    RATIO_TEMPLATES
        .iter()
        .map(|(k, r, wp, hp)| (*k, (*r, *wp, *hp)))
        .collect()
}

pub fn is_image_path(path: &str) -> bool {
    let lower = path.to_lowercase();
    IMAGE_EXTENSIONS.iter().any(|ext| lower.ends_with(ext))
}