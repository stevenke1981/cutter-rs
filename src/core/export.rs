use std::fs;
use std::path::{Path, PathBuf};

use image::{DynamicImage, ImageFormat, RgbaImage};
use serde::Serialize;

use crate::core::grid::GridState;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ExportFormat {
    #[default]
    Png,
    Jpeg,
    WebP,
}

impl ExportFormat {
    pub fn extension(self) -> &'static str {
        match self {
            ExportFormat::Png => ".png",
            ExportFormat::Jpeg => ".jpg",
            ExportFormat::WebP => ".webp",
        }
    }

    pub fn image_format(self) -> ImageFormat {
        match self {
            ExportFormat::Png => ImageFormat::Png,
            ExportFormat::Jpeg => ImageFormat::Jpeg,
            ExportFormat::WebP => ImageFormat::WebP,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum NamingMode {
    #[default]
    Sequential,
    RowCol,
}

#[derive(Debug, Serialize)]
struct PanelMeta {
    index: usize,
    row: usize,
    col: usize,
    x1: u32,
    y1: u32,
    x2: u32,
    y2: u32,
    width: u32,
    height: u32,
}

#[derive(Debug, Serialize)]
struct MetadataManifest {
    source: String,
    grid: GridDims,
    padding: u32,
    panels: Vec<PanelMeta>,
}

#[derive(Debug, Serialize)]
struct GridDims {
    rows: usize,
    cols: usize,
}

pub fn panel_rects(grid: &GridState, padding: u32, width: u32, height: u32) -> Vec<(u32, u32, u32, u32)> {
    let rows = grid.rows();
    let cols = grid.cols();
    let mut rects = Vec::new();
    for r in 0..rows {
        for c in 0..cols {
            let y1 = grid.h_lines[r].saturating_add(padding).min(height);
            let y2 = grid.h_lines[r + 1]
                .saturating_sub(padding)
                .max(y1.saturating_add(1))
                .min(height);
            let x1 = grid.v_lines[c].saturating_add(padding).min(width);
            let x2 = grid.v_lines[c + 1]
                .saturating_sub(padding)
                .max(x1.saturating_add(1))
                .min(width);
            if x2 > x1 && y2 > y1 {
                rects.push((x1, y1, x2, y2));
            }
        }
    }
    rects
}

pub fn cut_panels(
    img: &DynamicImage,
    grid: &GridState,
    stem: &str,
    out_dir: &Path,
    naming: NamingMode,
    format: ExportFormat,
    padding: u32,
) -> std::io::Result<usize> {
    fs::create_dir_all(out_dir)?;
    let rgba = img.to_rgba8();
    let (w, h) = rgba.dimensions();
    let rows = grid.rows();
    let cols = grid.cols();
    let mut saved = 0usize;

    for r in 0..rows {
        for c in 0..cols {
            let y1 = grid.h_lines[r].saturating_add(padding).min(h);
            let y2 = grid.h_lines[r + 1]
                .saturating_sub(padding)
                .max(y1.saturating_add(1))
                .min(h);
            let x1 = grid.v_lines[c].saturating_add(padding).min(w);
            let x2 = grid.v_lines[c + 1]
                .saturating_sub(padding)
                .max(x1.saturating_add(1))
                .min(w);
            if x2 <= x1 || y2 <= y1 {
                continue;
            }
            let panel: RgbaImage = image::imageops::crop_imm(&rgba, x1, y1, x2 - x1, y2 - y1).to_image();
            let idx = r * cols + c + 1;
            let fname = match naming {
                NamingMode::Sequential => format!("{stem}_{idx:03}{}", format.extension()),
                NamingMode::RowCol => format!("{stem}_r{:02}_c{:02}{}", r + 1, c + 1, format.extension()),
            };
            let path = out_dir.join(fname);
            let dyn_img = DynamicImage::ImageRgba8(panel);
            let mut buf = Vec::new();
            let mut cursor = std::io::Cursor::new(&mut buf);
            dyn_img
                .write_to(&mut cursor, format.image_format())
                .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
            fs::write(path, buf)?;
            saved += 1;
        }
    }
    Ok(saved)
}

pub fn export_metadata(
    source: &str,
    grid: &GridState,
    stem: &str,
    out_dir: &Path,
    padding: u32,
) -> std::io::Result<PathBuf> {
    let rows = grid.rows();
    let cols = grid.cols();
    let mut panels = Vec::new();
    for r in 0..rows {
        for c in 0..cols {
            let y1 = grid.h_lines[r].saturating_add(padding);
            let y2 = grid.h_lines[r + 1].saturating_sub(padding);
            let x1 = grid.v_lines[c].saturating_add(padding);
            let x2 = grid.v_lines[c + 1].saturating_sub(padding);
            let idx = r * cols + c + 1;
            panels.push(PanelMeta {
                index: idx,
                row: r + 1,
                col: c + 1,
                x1,
                y1,
                x2,
                y2,
                width: x2.saturating_sub(x1),
                height: y2.saturating_sub(y1),
            });
        }
    }
    let manifest = MetadataManifest {
        source: source.to_string(),
        grid: GridDims { rows, cols },
        padding,
        panels,
    };
    let path = out_dir.join(format!("{stem}_metadata.json"));
    let json = serde_json::to_string_pretty(&manifest)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
    fs::write(&path, json)?;
    Ok(path)
}

pub fn build_contact_sheet(
    img: &DynamicImage,
    grid: &GridState,
    padding: u32,
    thumb: u32,
    margin: u32,
) -> Option<DynamicImage> {
    let rows = grid.rows();
    let cols = grid.cols();
    if rows == 0 || cols == 0 {
        return None;
    }

    let rgba = img.to_rgba8();
    let (iw, ih) = rgba.dimensions();
    let cell_w = thumb + margin * 2;
    let cell_h = thumb + margin * 2;
    let sheet_w = cols as u32 * cell_w + margin;
    let sheet_h = rows as u32 * cell_h + margin;
    let mut sheet = RgbaImage::from_pixel(sheet_w, sheet_h, image::Rgba([30, 30, 46, 255]));

    for r in 0..rows {
        for c in 0..cols {
            let y1 = grid.h_lines[r].saturating_add(padding).min(ih);
            let y2 = grid.h_lines[r + 1]
                .saturating_sub(padding)
                .max(y1.saturating_add(1))
                .min(ih);
            let x1 = grid.v_lines[c].saturating_add(padding).min(iw);
            let x2 = grid.v_lines[c + 1]
                .saturating_sub(padding)
                .max(x1.saturating_add(1))
                .min(iw);
            if x2 <= x1 || y2 <= y1 {
                continue;
            }
            let panel = image::imageops::crop_imm(&rgba, x1, y1, x2 - x1, y2 - y1).to_image();
            let mut thumb_img = DynamicImage::ImageRgba8(panel);
            thumb_img = thumb_img.thumbnail(thumb, thumb);
            let tw = thumb_img.width();
            let th = thumb_img.height();
            let dest_x = margin + c as u32 * cell_w + (cell_w - tw) / 2;
            let dest_y = margin + r as u32 * cell_h + (cell_h - th) / 2;
            image::imageops::overlay(
                &mut sheet,
                &thumb_img.to_rgba8(),
                dest_x as i64,
                dest_y as i64,
            );
        }
    }
    Some(DynamicImage::ImageRgba8(sheet))
}

pub fn default_output_dir(current_path: Option<&Path>) -> Option<PathBuf> {
    current_path.map(|p| {
        let out = p.parent().unwrap_or(Path::new(".")).join("output");
        let _ = fs::create_dir_all(&out);
        out
    })
}

#[cfg(test)]
mod tests {

    #[test]
    fn contact_sheet_dimensions() {
        let rows = 3u32;
        let cols = 4u32;
        let thumb = 200u32;
        let margin = 6u32;
        let cell_w = thumb + margin * 2;
        let cell_h = thumb + margin * 2;
        let sheet_w = cols * cell_w + margin;
        let sheet_h = rows * cell_h + margin;
        assert!(sheet_w > cols * thumb);
        assert!(sheet_h > rows * thumb);
    }
}