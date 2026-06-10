use image::{DynamicImage, RgbaImage};

use crate::core::grid::GridState;
use crate::core::types::TRIM_THRESHOLD;

pub fn rotate_cw(img: &DynamicImage, grid: &mut GridState) -> DynamicImage {
    let rotated = img.rotate90();
    let new_h = rotated.height();
    let old_h = grid.h_lines.clone();
    let old_v = grid.v_lines.clone();
    grid.v_lines = old_h;
    grid.h_lines = old_v.iter().map(|&x| new_h.saturating_sub(1).saturating_sub(x)).collect();
    grid.h_lines.sort_unstable();
    grid.v_lines.sort_unstable();
    rotated
}

pub fn flip_horizontal(img: &DynamicImage, grid: &mut GridState) -> DynamicImage {
    let flipped = img.fliph();
    let iw = flipped.width();
    grid.v_lines = grid
        .v_lines
        .iter()
        .map(|&x| iw.saturating_sub(x))
        .collect();
    grid.v_lines.sort_unstable();
    flipped
}

pub fn flip_vertical(img: &DynamicImage, grid: &mut GridState) -> DynamicImage {
    let flipped = img.flipv();
    let ih = flipped.height();
    grid.h_lines = grid
        .h_lines
        .iter()
        .map(|&y| ih.saturating_sub(y))
        .collect();
    grid.h_lines.sort_unstable();
    flipped
}

#[derive(Debug, Clone, Copy, Default)]
pub struct TrimResult {
    pub top: u32,
    pub bottom: u32,
    pub left: u32,
    pub right: u32,
}

pub fn auto_trim(img: &DynamicImage, grid: &mut GridState) -> Option<(DynamicImage, TrimResult)> {
    let rgba = img.to_rgba8();
    let (w, h) = rgba.dimensions();
    if w < 10 || h < 10 {
        return None;
    }

    let mut min_x = w;
    let mut min_y = h;
    let mut max_x = 0u32;
    let mut max_y = 0u32;
    let mut found = false;

    for y in 0..h {
        for x in 0..w {
            let p = rgba.get_pixel(x, y);
            let gray = (0.299 * p[0] as f32 + 0.587 * p[1] as f32 + 0.114 * p[2] as f32) as u8;
            if gray < TRIM_THRESHOLD {
                found = true;
                min_x = min_x.min(x);
                min_y = min_y.min(y);
                max_x = max_x.max(x);
                max_y = max_y.max(y);
            }
        }
    }

    if !found {
        return None;
    }

    let crop_w = max_x - min_x + 1;
    let crop_h = max_y - min_y + 1;
    if crop_w < 10 || crop_h < 10 {
        return None;
    }

    let trimmed: RgbaImage = image::imageops::crop_imm(&rgba, min_x, min_y, crop_w, crop_h).to_image();
    let trimmed_img = DynamicImage::ImageRgba8(trimmed);

    grid.h_lines = grid
        .h_lines
        .iter()
        .filter_map(|&hy| {
            if hy > min_y && hy < min_y + crop_h {
                Some(hy - min_y)
            } else {
                None
            }
        })
        .collect();
    grid.v_lines = grid
        .v_lines
        .iter()
        .filter_map(|&vx| {
            if vx > min_x && vx < min_x + crop_w {
                Some(vx - min_x)
            } else {
                None
            }
        })
        .collect();

    let result = TrimResult {
        top: min_y,
        bottom: h.saturating_sub(max_y + 1),
        left: min_x,
        right: w.saturating_sub(max_x + 1),
    };
    Some((trimmed_img, result))
}

pub fn dynamic_to_color_image(img: &DynamicImage) -> egui::ColorImage {
    let rgba = img.to_rgba8();
    let size = [rgba.width() as usize, rgba.height() as usize];
    let pixels: Vec<egui::Color32> = rgba
        .pixels()
        .map(|p| egui::Color32::from_rgba_unmultiplied(p[0], p[1], p[2], p[3]))
        .collect();
    egui::ColorImage { size, pixels }
}