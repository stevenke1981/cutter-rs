use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GridState {
    pub h_lines: Vec<u32>,
    pub v_lines: Vec<u32>,
}

impl GridState {
    pub fn rows(&self) -> usize {
        self.h_lines.len().saturating_sub(1)
    }

    pub fn cols(&self) -> usize {
        self.v_lines.len().saturating_sub(1)
    }

    pub fn panel_count(&self) -> usize {
        self.rows() * self.cols()
    }

    pub fn is_valid(&self) -> bool {
        self.rows() > 0 && self.cols() > 0
    }

    pub fn clear(&mut self) {
        self.h_lines.clear();
        self.v_lines.clear();
    }
}

pub fn apply_template(grid: &mut GridState, width: u32, height: u32, rows: u32, cols: u32) {
    grid.h_lines = (0..=rows)
        .map(|i| (height * i / rows) as u32)
        .collect();
    grid.v_lines = (0..=cols)
        .map(|i| (width * i / cols) as u32)
        .collect();
}

pub fn apply_ratio_template(
    grid: &mut GridState,
    width: u32,
    height: u32,
    rows: u32,
    w_part: u32,
    h_part: u32,
) {
    let panel_h = height as f32 / rows as f32;
    let ideal_pw = panel_h * (w_part as f32 / h_part as f32);
    let cols = ((width as f32 / ideal_pw).round() as u32).max(1);
    apply_template(grid, width, height, rows, cols);
}

pub fn apply_snap(pos: u32, dimension: u32, enabled: bool) -> u32 {
    if !enabled || dimension == 0 {
        return pos;
    }
    let threshold = (dimension / 20).max(5);
    let snap_points = [dimension / 3, dimension / 2, dimension * 2 / 3];
    for sp in snap_points {
        if pos.abs_diff(sp) < threshold {
            return sp;
        }
    }
    pos
}

pub fn mirror_line(pos: u32, dimension: u32) -> u32 {
    dimension.saturating_sub(1).saturating_sub(pos)
}

pub fn nearest_line(
    h_lines: &[u32],
    v_lines: &[u32],
    ix: u32,
    iy: u32,
    threshold: f32,
) -> Option<(char, usize)> {
    let mut best_d = threshold;
    let mut best: Option<(char, usize)> = None;

    for (i, &hy) in h_lines.iter().enumerate() {
        let d = (iy as f32 - hy as f32).abs();
        if d < best_d {
            best_d = d;
            best = Some(('h', i));
        }
    }
    for (i, &vx) in v_lines.iter().enumerate() {
        let d = (ix as f32 - vx as f32).abs();
        if d < best_d {
            best_d = d;
            best = Some(('v', i));
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snap_to_center() {
        assert_eq!(apply_snap(253, 500, true), 250);
    }

    #[test]
    fn snap_to_third() {
        assert_eq!(apply_snap(198, 600, true), 200);
    }

    #[test]
    fn snap_disabled() {
        assert_eq!(apply_snap(253, 500, false), 253);
    }

    #[test]
    fn mirror_h_line() {
        assert_eq!(mirror_line(100, 400), 299);
    }

    #[test]
    fn mirror_center_is_self() {
        let pos = 200;
        let dim = 401;
        assert_eq!(mirror_line(pos, dim), pos);
    }
}