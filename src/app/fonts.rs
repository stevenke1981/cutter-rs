use std::sync::Arc;

use egui::{Color32, Context, FontData, FontDefinitions, FontFamily, FontId};

const CJK_FONT_ID: &str = "cjk";

/// Load a system CJK font so Chinese UI strings render correctly.
pub fn setup_fonts(ctx: &Context) {
    let Some(bytes) = load_cjk_font_bytes() else {
        eprintln!("cutter-rs: no CJK font found; Chinese text may not render correctly");
        return;
    };

    let mut fonts = FontDefinitions::default();
    fonts.font_data.insert(
        CJK_FONT_ID.to_owned(),
        Arc::new(FontData::from_owned(bytes)),
    );

    for family in [FontFamily::Proportional, FontFamily::Monospace] {
        fonts
            .families
            .entry(family)
            .or_default()
            .insert(0, CJK_FONT_ID.to_owned());
    }

    ctx.set_fonts(fonts);

    let mut style = (*ctx.style()).clone();
    style.text_styles.insert(
        egui::TextStyle::Body,
        egui::FontId::new(14.0, FontFamily::Proportional),
    );
    style.text_styles.insert(
        egui::TextStyle::Button,
        egui::FontId::new(14.0, FontFamily::Proportional),
    );
    style.text_styles.insert(
        egui::TextStyle::Heading,
        egui::FontId::new(18.0, FontFamily::Proportional),
    );
    ctx.set_style(style);
}

/// Pre-layout sidebar strings so the CJK font atlas stops resizing after startup.
/// Must run during the first `App::update` frame (fonts are unavailable earlier).
pub fn warmup_sidebar_glyphs(ctx: &Context) {
    let keys = [
        "settings",
        "min_panel",
        "zoom",
        "padding",
        "grid_template",
        "template_1x1",
        "template_2x2",
        "template_3x3",
        "template_4x4",
        "template_5x5",
        "template_6x6",
        "custom_grid",
        "ratio_template",
        "ratio_16_9",
        "ratio_4_3",
        "ratio_3_2",
        "grid_opacity",
        "show_panel_size",
        "line_style",
        "style_solid",
        "style_dashed",
        "style_dotted",
        "style_dashdot",
        "line_width",
        "line_color_h",
        "line_color_v",
        "output",
        "naming_fmt",
        "sequential",
        "rowcol",
        "export_fmt",
        "grid_info",
        "image_info",
        "shortcuts_hint",
        "drag_drop_hint",
        "recent_files",
        "no_recent",
        "files",
        "nav_first",
        "nav_prev",
        "nav_next",
        "nav_last",
        "init_hint",
    ];
    let font_id = FontId::new(14.0, FontFamily::Proportional);
    for key in keys {
        let text = crate::core::t(key);
        let _ = ctx.fonts(|fonts| fonts.layout_no_wrap(text, font_id.clone(), Color32::WHITE));
    }
}

fn load_cjk_font_bytes() -> Option<Vec<u8>> {
    for path in cjk_font_candidates() {
        if let Ok(bytes) = std::fs::read(path) {
            if !bytes.is_empty() {
                return Some(bytes);
            }
        }
    }
    None
}

fn cjk_font_candidates() -> &'static [&'static str] {
    #[cfg(windows)]
    {
        &[
            r"C:\Windows\Fonts\msyh.ttc",
            r"C:\Windows\Fonts\msyhbd.ttc",
            r"C:\Windows\Fonts\msyhl.ttc",
            r"C:\Windows\Fonts\simhei.ttf",
            r"C:\Windows\Fonts\simsun.ttc",
            r"C:\Windows\Fonts\mingliu.ttc",
        ]
    }
    #[cfg(target_os = "macos")]
    {
        &[
            "/System/Library/Fonts/PingFang.ttc",
            "/System/Library/Fonts/STHeiti Light.ttc",
            "/System/Library/Fonts/Supplemental/Arial Unicode.ttf",
            "/Library/Fonts/Arial Unicode.ttf",
        ]
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        &[
            "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
            "/usr/share/fonts/truetype/noto/NotoSansCJK-Regular.ttc",
            "/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc",
            "/usr/share/fonts/truetype/wqy/wqy-microhei.ttc",
            "/usr/share/fonts/truetype/arphic/uming.ttc",
        ]
    }
    #[cfg(not(any(windows, target_os = "macos", all(unix, not(target_os = "macos")))))]
    {
        &[]
    }
}

#[cfg(test)]
mod tests {
    use super::load_cjk_font_bytes;

    #[test]
    fn cjk_font_loads_on_this_platform() {
        #[cfg(windows)]
        assert!(
            load_cjk_font_bytes().is_some(),
            "expected a Windows system CJK font under C:\\Windows\\Fonts"
        );
    }
}