use cutter_rs::core::{
    apply_ratio_template, apply_snap, apply_template, build_contact_sheet, cut_panels,
    export_metadata, grid_templates, ratio_templates, GridDetector, GridState, ExportFormat,
    Lang, LineStyle, NamingMode, Theme, ThemeName, MAX_RECENT,
};
use image::{DynamicImage, ImageBuffer, Rgba};
use tempfile::tempdir;

#[test]
fn grid_templates_cover_1x1_to_6x6() {
    let tpl = grid_templates();
    for n in 1..=6 {
        let key = format!("template_{n}x{n}");
        assert!(tpl.contains_key(key.as_str()));
    }
}

#[test]
fn ratio_templates_present() {
    let ratios = ratio_templates();
    assert!(ratios.contains_key("ratio_16_9"));
    assert!(ratios.contains_key("ratio_4_3"));
    assert!(ratios.contains_key("ratio_3_2"));
}

#[test]
fn line_styles_count() {
    assert_eq!(LineStyle::ALL.len(), 4);
}

#[test]
fn themes_have_distinct_bg() {
    let dark = Theme::get(ThemeName::Dark);
    let light = Theme::get(ThemeName::Light);
    assert_ne!(dark.bg, light.bg);
}

#[test]
fn cut_and_export_metadata_roundtrip() {
    let img = make_test_image(400, 600);
    let mut grid = GridState::default();
    apply_template(&mut grid, 600, 400, 2, 2);

    let dir = tempdir().unwrap();
    let n = cut_panels(
        &img,
        &grid,
        "test",
        dir.path(),
        NamingMode::Sequential,
        ExportFormat::Png,
        0,
    )
    .unwrap();
    assert_eq!(n, 4);

    let meta = export_metadata("test.png", &grid, "test", dir.path(), 0).unwrap();
    assert!(meta.exists());
    let json: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(meta).unwrap()).unwrap();
    assert_eq!(json["grid"]["rows"], 2);
    assert_eq!(json["panels"].as_array().unwrap().len(), 4);
}

#[test]
fn contact_sheet_builds() {
    let img = make_test_image(400, 600);
    let mut grid = GridState::default();
    apply_template(&mut grid, 600, 400, 2, 2);
    let sheet = build_contact_sheet(&img, &grid, 0, 100, 4);
    assert!(sheet.is_some());
}

#[test]
fn detector_finds_interior_lines() {
    let img = make_grid_image(400, 600, &[200], &[300]);
    let det = GridDetector;
    let rgba = img.to_rgba8();
    let (w, h) = rgba.dimensions();
    let (hl, vl) = det.detect(rgba.as_raw(), w, h, 20, 50);
    assert!(hl.len() >= 3);
    assert!(vl.len() >= 3);
}

#[test]
fn ratio_template_produces_grid() {
    let mut grid = GridState::default();
    apply_ratio_template(&mut grid, 1920, 1080, 3, 16, 9);
    assert!(grid.is_valid());
}

#[test]
fn snap_and_recent_constants() {
    assert_eq!(apply_snap(253, 500, true), 250);
    assert!(MAX_RECENT > 0);
    let _ = Lang::ZhTw;
}

fn make_test_image(h: u32, w: u32) -> DynamicImage {
    let buf = ImageBuffer::from_fn(w, h, |x, y| {
        Rgba([(x % 255) as u8, (y % 255) as u8, 128, 255])
    });
    DynamicImage::ImageRgba8(buf)
}

fn make_grid_image(h: u32, w: u32, h_lines: &[u32], v_lines: &[u32]) -> DynamicImage {
    let mut buf = ImageBuffer::from_pixel(w, h, Rgba([255, 255, 255, 255]));
    for &hy in h_lines {
        for x in 0..w {
            if hy < h {
                buf.put_pixel(x, hy, Rgba([0, 0, 0, 255]));
            }
        }
    }
    for &vx in v_lines {
        for y in 0..h {
            if vx < w {
                buf.put_pixel(vx, y, Rgba([0, 0, 0, 255]));
            }
        }
    }
    DynamicImage::ImageRgba8(buf)
}