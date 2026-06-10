use crate::core::types::{COVERAGE, DARK_CUTOFF};

/// Robust grid line detection for comic panels and storyboards.
#[derive(Debug, Clone, Default)]
pub struct GridDetector;

impl GridDetector {
    pub fn detect(
        &self,
        rgba: &[u8],
        width: u32,
        height: u32,
        min_gap: u32,
        min_panel: u32,
    ) -> (Vec<u32>, Vec<u32>) {
        let w = width as usize;
        let h = height as usize;
        if w == 0 || h == 0 {
            return (vec![0], vec![0]);
        }

        let gray = to_grayscale(rgba, w, h);
        let dark = gray.iter().map(|&g| g < DARK_CUTOFF).collect::<Vec<_>>();

        let row_profile: Vec<f32> = (0..h)
            .map(|y| {
                let start = y * w;
                let count = dark[start..start + w].iter().filter(|&&d| d).count();
                count as f32 / w as f32
            })
            .collect();

        let col_profile: Vec<f32> = (0..w)
            .map(|x| {
                let count = (0..h)
                    .map(|y| dark[y * w + x])
                    .filter(|&d| d)
                    .count();
                count as f32 / h as f32
            })
            .collect();

        let mut h_raw: Vec<u32> = {
            let mut lines: Vec<u32> = vec![0];
            lines.extend(self.find_centers(&row_profile, min_gap));
            lines.push(height.saturating_sub(1));
            lines.sort_unstable();
            lines.dedup();
            lines
        };

        let mut v_raw: Vec<u32> = {
            let mut lines: Vec<u32> = vec![0];
            lines.extend(self.find_centers(&col_profile, min_gap));
            lines.push(width.saturating_sub(1));
            lines.sort_unstable();
            lines.dedup();
            lines
        };

        h_raw = Self::remove_tiny(h_raw, min_panel);
        v_raw = Self::remove_tiny(v_raw, min_panel);
        (h_raw, v_raw)
    }

    fn find_centers(&self, profile: &[f32], min_gap: u32) -> Vec<u32> {
        let mut centers = Vec::new();
        let mut in_band = false;
        let mut start = 0usize;

        for (i, &flag) in profile.iter().enumerate() {
            let above = flag >= COVERAGE;
            if above && !in_band {
                in_band = true;
                start = i;
            } else if !above && in_band {
                in_band = false;
                centers.push(((start + i) / 2) as u32);
            }
        }
        if in_band {
            centers.push(((start + profile.len()) / 2) as u32);
        }

        let mut merged = Vec::new();
        for c in centers {
            if let Some(last) = merged.last_mut() {
                if c.saturating_sub(*last) < min_gap {
                    *last = (*last + c) / 2;
                } else {
                    merged.push(c);
                }
            } else {
                merged.push(c);
            }
        }
        merged
    }

    pub fn remove_tiny(lines: Vec<u32>, min_size: u32) -> Vec<u32> {
        let mut result = lines;
        while result.len() > 2 {
            let sizes: Vec<u32> = result
                .windows(2)
                .map(|w| w[1].saturating_sub(w[0]))
                .collect();
            let mi = sizes
                .iter()
                .enumerate()
                .min_by_key(|(_, s)| *s)
                .map(|(i, _)| i)
                .unwrap_or(0);
            if sizes[mi] >= min_size {
                break;
            }
            if mi == 0 {
                result.remove(1);
            } else if mi == sizes.len() - 1 {
                let idx = result.len().saturating_sub(2);
                result.remove(idx);
            } else {
                let left = sizes[mi - 1];
                let right = sizes[mi + 1];
                let remove_idx = if left <= right { mi } else { mi + 1 };
                result.remove(remove_idx);
            }
        }
        result
    }
}

fn to_grayscale(rgba: &[u8], w: usize, h: usize) -> Vec<u8> {
    let mut gray = vec![0u8; w * h];
    for y in 0..h {
        for x in 0..w {
            let i = (y * w + x) * 4;
            if i + 2 < rgba.len() {
                let r = rgba[i] as f32;
                let g = rgba[i + 1] as f32;
                let b = rgba[i + 2] as f32;
                gray[y * w + x] = (0.299 * r + 0.587 * g + 0.114 * b) as u8;
            }
        }
    }
    gray
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_grid_image(
        h: u32,
        w: u32,
        h_lines: &[u32],
        v_lines: &[u32],
        bg: u8,
        line_val: u8,
        line_thick: u32,
    ) -> (Vec<u8>, u32, u32) {
        let mut rgba = vec![bg, bg, bg, 255];
        rgba.resize((w * h * 4) as usize, 0);
        rgba.fill(bg);
        for i in (0..rgba.len()).step_by(4) {
            rgba[i + 3] = 255;
        }

        for &hy in h_lines {
            let y0 = hy.saturating_sub(line_thick / 2);
            let y1 = (hy + line_thick / 2).min(h);
            for y in y0..y1 {
                for x in 0..w {
                    let i = ((y * w + x) * 4) as usize;
                    rgba[i..i + 3].fill(line_val);
                }
            }
        }
        for &vx in v_lines {
            let x0 = vx.saturating_sub(line_thick / 2);
            let x1 = (vx + line_thick / 2).min(w);
            for y in 0..h {
                for x in x0..x1 {
                    let i = ((y * w + x) * 4) as usize;
                    rgba[i..i + 3].fill(line_val);
                }
            }
        }
        (rgba, w, h)
    }

    #[test]
    fn detect_empty_image() {
        let w = 300u32;
        let h = 200u32;
        let rgba = vec![255u8; (w * h * 4) as usize];
        let det = GridDetector;
        let (hl, vl) = det.detect(&rgba, w, h, 20, 30);
        assert_eq!(hl, vec![0, h - 1]);
        assert_eq!(vl, vec![0, w - 1]);
    }

    #[test]
    fn detect_2x2() {
        let (rgba, w, h) = make_grid_image(400, 600, &[200], &[300], 255, 0, 6);
        let det = GridDetector;
        let (hl, vl) = det.detect(&rgba, w, h, 20, 50);
        assert!(hl.len() >= 3);
        assert!(vl.len() >= 3);
    }

    #[test]
    fn remove_tiny_keeps_big() {
        let result = GridDetector::remove_tiny(vec![0, 100, 300, 500], 50);
        assert_eq!(result, vec![0, 100, 300, 500]);
    }

    #[test]
    fn remove_tiny_removes_small() {
        let result = GridDetector::remove_tiny(vec![0, 5, 200, 400], 50);
        assert!(result.len() < 4);
        assert_eq!(result[0], 0);
        assert_eq!(*result.last().unwrap(), 400);
    }
}