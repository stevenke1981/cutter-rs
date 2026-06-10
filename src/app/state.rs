use std::collections::VecDeque;
use std::path::{Path, PathBuf};

use egui::TextureHandle;
use image::DynamicImage;

use crate::core::{
    add_recent, apply_ratio_template, apply_snap, apply_template, auto_trim, build_contact_sheet,
    cut_panels, default_output_dir, export_metadata, flip_horizontal, flip_vertical, mirror_line,
    nearest_line, rotate_cw, save_recent, GridDetector, GridState, ExportFormat, Lang, LineStyle,
    NamingMode, Theme, ThemeName, UNDO_LIMIT, MODE_ADD_H, MODE_ADD_V, MODE_NORMAL,
};

#[derive(Clone)]
pub struct LoadedImage {
    pub path: PathBuf,
    pub image: DynamicImage,
    pub texture: Option<TextureHandle>,
    pub color_image: egui::ColorImage,
}

pub struct CutterApp {
    pub lang: Lang,
    pub theme_name: ThemeName,
    pub theme: Theme,

    pub detector: GridDetector,
    pub grid: GridState,
    pub min_panel: u32,
    pub padding: u32,
    pub scale: f32,
    pub mode: &'static str,
    pub rotation_deg: u32,

    pub loaded: Option<LoadedImage>,
    pub file_paths: Vec<PathBuf>,
    pub selected_file: usize,
    pub recent: Vec<String>,

    pub undo_stack: VecDeque<GridState>,
    pub redo_stack: VecDeque<GridState>,

    pub grid_locked: bool,
    pub show_numbers: bool,
    pub show_panel_size: bool,
    pub grid_opacity: f32,
    pub line_style: LineStyle,
    pub line_width: f32,
    pub color_h: Option<egui::Color32>,
    pub color_v: Option<egui::Color32>,
    pub mirror_mode: bool,
    pub snap_enabled: bool,
    pub last_hit: Option<(char, usize)>,

    pub naming: NamingMode,
    pub export_format: ExportFormat,

    pub status: String,
    pub show_preview: bool,
    pub show_custom_grid: bool,
    pub custom_rows: String,
    pub custom_cols: String,
    /// Last chosen grid template i18n key (ComboBox display only).
    pub selected_grid_template: String,
    /// Last chosen ratio template i18n key (ComboBox display only).
    pub selected_ratio_template: String,
    pub batch_progress: Option<(usize, usize)>,
    pub toast: Option<String>,

    pub drag_info: Option<(char, usize)>,
    pub scroll_offset: egui::Vec2,
    pub fit_pending: bool,
    pub fonts_warmed_up: bool,

    pub pending_open: bool,
    pub pending_cut: bool,
    pub pending_rotate: bool,
    pub pending_theme: bool,
    pub pending_load: Option<PathBuf>,
    pub pending_nav: Option<usize>,
}

impl Default for CutterApp {
    fn default() -> Self {
        let theme_name = ThemeName::Dark;
        Self {
            lang: Lang::ZhTw,
            theme_name,
            theme: Theme::get(theme_name),
            detector: GridDetector,
            grid: GridState::default(),
            min_panel: 100,
            padding: 0,
            scale: 1.0,
            mode: MODE_NORMAL,
            rotation_deg: 0,
            loaded: None,
            file_paths: Vec::new(),
            selected_file: 0,
            recent: crate::core::load_recent(),
            undo_stack: VecDeque::with_capacity(UNDO_LIMIT),
            redo_stack: VecDeque::with_capacity(UNDO_LIMIT),
            grid_locked: false,
            show_numbers: true,
            show_panel_size: false,
            grid_opacity: 1.0,
            line_style: LineStyle::Dashed,
            line_width: 2.0,
            color_h: None,
            color_v: None,
            mirror_mode: false,
            snap_enabled: false,
            last_hit: None,
            naming: NamingMode::Sequential,
            export_format: ExportFormat::Png,
            status: String::new(),
            show_preview: false,
            show_custom_grid: false,
            custom_rows: "3".into(),
            custom_cols: "3".into(),
            selected_grid_template: String::new(),
            selected_ratio_template: String::new(),
            batch_progress: None,
            toast: None,
            drag_info: None,
            scroll_offset: egui::Vec2::ZERO,
            fit_pending: false,
            fonts_warmed_up: false,
            pending_open: false,
            pending_cut: false,
            pending_rotate: false,
            pending_theme: false,
            pending_load: None,
            pending_nav: None,
        }
    }
}

impl CutterApp {
    pub fn new() -> Self {
        let mut app = Self::default();
        crate::core::set_lang(app.lang);
        app.status = crate::core::t("init_hint").to_string();
        app
    }

    pub fn push_undo(&mut self) {
        if self.undo_stack.len() >= UNDO_LIMIT {
            self.undo_stack.pop_front();
        }
        self.undo_stack.push_back(self.grid.clone());
        self.redo_stack.clear();
    }

    pub fn undo(&mut self) {
        if let Some(state) = self.undo_stack.pop_back() {
            self.redo_stack.push_back(self.grid.clone());
            self.grid = state;
        }
    }

    pub fn redo(&mut self) {
        if let Some(state) = self.redo_stack.pop_back() {
            self.undo_stack.push_back(self.grid.clone());
            self.grid = state;
        }
    }

    pub fn grid_info_text(&self) -> String {
        if !self.grid.is_valid() {
            return crate::core::t("no_grid");
        }
        crate::core::tf(
            "grid_size",
            &[
                ("r", &self.grid.rows().to_string()),
                ("c", &self.grid.cols().to_string()),
                ("n", &self.grid.panel_count().to_string()),
            ],
        )
    }

    pub fn image_info_text(&self) -> String {
        let Some(loaded) = &self.loaded else {
            return "—".into();
        };
        let (w, h) = (loaded.image.width(), loaded.image.height());
        let depth = "RGBA";
        let size_str = std::fs::metadata(&loaded.path)
            .map(|m| {
                let s = m.len();
                if s >= 1_048_576 {
                    format!("{:.1} MB", s as f64 / 1_048_576.0)
                } else {
                    format!("{} KB", s / 1024)
                }
            })
            .unwrap_or_else(|_| "?".into());
        format!("{w}×{h} px · {depth} · {size_str}")
    }

    pub fn load_image_from_path(&mut self, path: PathBuf, ctx: &egui::Context) {
        match image::open(&path) {
            Ok(img) => {
                let color_image = crate::core::dynamic_to_color_image(&img);
                let texture = ctx.load_texture(
                    path.display().to_string(),
                    color_image.clone(),
                    egui::TextureOptions::LINEAR,
                );
                self.loaded = Some(LoadedImage {
                    path: path.clone(),
                    image: img,
                    texture: Some(texture),
                    color_image,
                });
                self.current_reset_grid();
                self.selected_file = self
                    .file_paths
                    .iter()
                    .position(|p| p == &path)
                    .unwrap_or(0);
                self.recent = add_recent(&path.display().to_string(), &self.recent);
                save_recent(&self.recent);
                self.status = format!(
                    "{}  ·  {} × {} px",
                    path.file_name().unwrap_or_default().to_string_lossy(),
                    self.loaded.as_ref().unwrap().image.width(),
                    self.loaded.as_ref().unwrap().image.height()
                );
                self.fit_pending = true;
            }
            Err(e) => {
                self.toast = Some(format!("{}: {e}", crate::core::t("load_error")));
            }
        }
    }

    fn current_reset_grid(&mut self) {
        self.grid.clear();
        self.rotation_deg = 0;
        self.undo_stack.clear();
        self.redo_stack.clear();
        self.mode = MODE_NORMAL;
    }

    pub fn detect_grid(&mut self) {
        if self.grid_locked {
            self.toast = Some(crate::core::t("locked_warn").into());
            return;
        }
        let Some(loaded) = self.loaded.as_ref() else {
            self.toast = Some(crate::core::t("no_image_warn").into());
            return;
        };
        let rgba = loaded.image.to_rgba8();
        let (w, h) = rgba.dimensions();
        let (hl, vl) = self.detector.detect(rgba.as_raw(), w, h, 50, self.min_panel);
        self.push_undo();
        self.grid.h_lines = hl;
        self.grid.v_lines = vl;
        self.mode = MODE_NORMAL;
    }

    pub fn clear_grid(&mut self) {
        if self.grid_locked {
            self.toast = Some(crate::core::t("locked_warn").into());
            return;
        }
        self.push_undo();
        self.grid.clear();
    }

    pub fn apply_grid_template(&mut self, rows: u32, cols: u32) {
        if self.grid_locked {
            self.toast = Some(crate::core::t("locked_warn").into());
            return;
        }
        let (w, h) = match self.loaded.as_ref() {
            Some(loaded) => (loaded.image.width(), loaded.image.height()),
            None => {
                self.toast = Some(crate::core::t("no_image_warn").into());
                return;
            }
        };
        self.push_undo();
        apply_template(&mut self.grid, w, h, rows, cols);
    }

    pub fn apply_ratio(&mut self, rows: u32, w_part: u32, h_part: u32) {
        if self.grid_locked {
            self.toast = Some(crate::core::t("locked_warn").into());
            return;
        }
        let (w, h) = match self.loaded.as_ref() {
            Some(loaded) => (loaded.image.width(), loaded.image.height()),
            None => return,
        };
        self.push_undo();
        apply_ratio_template(&mut self.grid, w, h, rows, w_part, h_part);
    }

    pub fn rotate(&mut self, ctx: &egui::Context) {
        let Some(loaded) = self.loaded.take() else {
            self.toast = Some(crate::core::t("no_image_warn").into());
            return;
        };
        self.push_undo();
        self.rotation_deg = (self.rotation_deg + 90) % 360;
        let rotated = rotate_cw(&loaded.image, &mut self.grid);
        let color_image = crate::core::dynamic_to_color_image(&rotated);
        let texture = ctx.load_texture(
            format!("rotated_{}", loaded.path.display()),
            color_image.clone(),
            egui::TextureOptions::LINEAR,
        );
        self.loaded = Some(LoadedImage {
            path: loaded.path,
            image: rotated,
            texture: Some(texture),
            color_image,
        });
        self.fit_pending = true;
    }

    pub fn flip_h(&mut self, ctx: &egui::Context) {
        let Some(loaded) = self.loaded.take() else {
            self.toast = Some(crate::core::t("no_image_warn").into());
            return;
        };
        self.push_undo();
        let flipped = flip_horizontal(&loaded.image, &mut self.grid);
        self.reload_texture(ctx, loaded.path, flipped);
    }

    pub fn flip_v(&mut self, ctx: &egui::Context) {
        let Some(loaded) = self.loaded.take() else {
            self.toast = Some(crate::core::t("no_image_warn").into());
            return;
        };
        self.push_undo();
        let flipped = flip_vertical(&loaded.image, &mut self.grid);
        self.reload_texture(ctx, loaded.path, flipped);
    }

    pub fn auto_trim_image(&mut self, ctx: &egui::Context) {
        let Some(loaded) = self.loaded.take() else {
            self.toast = Some(crate::core::t("no_image_warn").into());
            return;
        };
        if let Some((trimmed, _)) = auto_trim(&loaded.image, &mut self.grid) {
            self.push_undo();
            self.reload_texture(ctx, loaded.path, trimmed);
            self.fit_pending = true;
        }
    }

    fn reload_texture(&mut self, ctx: &egui::Context, path: PathBuf, image: DynamicImage) {
        let color_image = crate::core::dynamic_to_color_image(&image);
        let texture = ctx.load_texture(
            format!("img_{}", path.display()),
            color_image.clone(),
            egui::TextureOptions::LINEAR,
        );
        self.loaded = Some(LoadedImage {
            path,
            image,
            texture: Some(texture),
            color_image,
        });
    }

    pub fn cut_and_save(&mut self) {
        if self.loaded.is_none() {
            self.toast = Some(crate::core::t("no_image_warn").into());
            return;
        }
        if !self.grid.is_valid() {
            self.toast = Some(crate::core::t("no_grid_warn").into());
            return;
        }
        let default = self
            .loaded
            .as_ref()
            .map(|l| default_output_dir(Some(&l.path)))
            .flatten();
        if let Some(dir) = rfd::FileDialog::new()
            .set_title(crate::core::t("select_out_dir"))
            .set_directory(default.unwrap_or_else(|| PathBuf::from(".")))
            .pick_folder()
        {
            self.save_panels_to(&dir, false);
        }
    }

    pub fn batch_cut(&mut self) {
        if self.file_paths.is_empty() {
            self.toast = Some(crate::core::t("no_files_warn").into());
            return;
        }
        if !self.grid.is_valid() {
            self.toast = Some(crate::core::t("no_grid_batch").into());
            return;
        }
        let default = self
            .loaded
            .as_ref()
            .map(|l| default_output_dir(Some(&l.path)))
            .flatten();
        if let Some(dir) = rfd::FileDialog::new()
            .set_title(crate::core::t("select_out_dir"))
            .set_directory(default.unwrap_or_else(|| PathBuf::from(".")))
            .pick_folder()
        {
            self.save_panels_to(&dir, true);
        }
    }

    fn save_panels_to(&mut self, out_dir: &Path, batch: bool) {
        let grid = self.grid.clone();
        let padding = self.padding;
        let naming = self.naming;
        let format = self.export_format;
        let paths: Vec<PathBuf> = if batch {
            self.file_paths.clone()
        } else if let Some(l) = &self.loaded {
            vec![l.path.clone()]
        } else {
            return;
        };

        let total = paths.len();
        let mut saved_total = 0usize;
        let mut errors = 0usize;

        for (i, fpath) in paths.iter().enumerate() {
            self.batch_progress = Some((i + 1, total));
            match image::open(fpath) {
                Ok(img) => {
                    let stem = fpath
                        .file_stem()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .to_string();
                    if let Ok(n) = cut_panels(&img, &grid, &stem, out_dir, naming, format, padding) {
                        saved_total += n;
                    }
                    if batch {
                        let _ = export_metadata(
                            &fpath.display().to_string(),
                            &grid,
                            &stem,
                            out_dir,
                            padding,
                        );
                    }
                }
                Err(_) => errors += 1,
            }
        }
        self.batch_progress = None;
        let mut msg = crate::core::tf("batch_done", &[("n", &saved_total.to_string())]);
        if !batch {
            msg = crate::core::tf(
                "done_msg",
                &[("n", &saved_total.to_string()), ("dir", &out_dir.display().to_string())],
            );
        } else if errors > 0 {
            msg.push_str(&crate::core::tf("batch_skip", &[("n", &errors.to_string())]));
        }
        self.toast = Some(msg);
        self.status = format!("Saved {saved_total} panels");
    }

    pub fn export_contact_sheet(&mut self) {
        let Some(loaded) = &self.loaded else {
            self.toast = Some(crate::core::t("no_image_warn").into());
            return;
        };
        if !self.grid.is_valid() {
            self.toast = Some(crate::core::t("no_grid_warn").into());
            return;
        }
        let sheet = build_contact_sheet(&loaded.image, &self.grid, self.padding, 200, 6);
        if let Some(sheet) = sheet {
            if let Some(path) = rfd::FileDialog::new()
                .set_title(crate::core::t("contact_sheet"))
                .add_filter("PNG", &["png"])
                .add_filter("JPEG", &["jpg", "jpeg"])
                .set_file_name("contact_sheet.png")
                .save_file()
            {
                let _ = sheet.save(path);
                self.toast = Some(format!("Contact sheet saved"));
            }
        }
    }

    pub fn open_image_dialog(&mut self, ctx: &egui::Context) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("Images", &["png", "jpg", "jpeg", "bmp", "tiff", "webp"])
            .pick_file()
        {
            self.file_paths = vec![path.clone()];
            self.selected_file = 0;
            self.load_image_from_path(path, ctx);
        }
    }

    pub fn open_folder_dialog(&mut self, ctx: &egui::Context) {
        if let Some(folder) = rfd::FileDialog::new().pick_folder() {
            let mut paths: Vec<PathBuf> = std::fs::read_dir(&folder)
                .into_iter()
                .flatten()
                .filter_map(|e| e.ok())
                .map(|e| e.path())
                .filter(|p| {
                    p.extension()
                        .and_then(|s| s.to_str())
                        .map(|ext| crate::core::is_image_path(&format!(".{ext}")))
                        .unwrap_or(false)
                })
                .collect();
            paths.sort();
            if let Some(first) = paths.first().cloned() {
                self.file_paths = paths;
                self.selected_file = 0;
                self.load_image_from_path(first, ctx);
            }
        }
    }

    pub fn handle_canvas_click(
        &mut self,
        img_pos: (u32, u32),
        button: egui::PointerButton,
        shift: bool,
    ) {
        if self.grid_locked || self.loaded.is_none() {
            return;
        }
        let (ix, iy) = img_pos;
        let Some(loaded) = &self.loaded else { return };
        let iw = loaded.image.width();
        let ih = loaded.image.height();

        if button == egui::PointerButton::Secondary {
            if let Some((axis, idx)) =
                nearest_line(&self.grid.h_lines, &self.grid.v_lines, ix, iy, 16.0)
            {
                self.push_undo();
                if axis == 'h' {
                    self.grid.h_lines.remove(idx);
                } else {
                    self.grid.v_lines.remove(idx);
                }
            }
            return;
        }

        if button != egui::PointerButton::Primary {
            return;
        }

        match self.mode {
            MODE_ADD_H => {
                self.push_undo();
                let pos = iy.min(ih.saturating_sub(1));
                self.grid.h_lines.push(pos);
                if self.mirror_mode {
                    let mp = mirror_line(pos, ih);
                    if !self.grid.h_lines.contains(&mp) {
                        self.grid.h_lines.push(mp);
                    }
                }
                self.grid.h_lines.sort_unstable();
            }
            MODE_ADD_V => {
                self.push_undo();
                let pos = ix.min(iw.saturating_sub(1));
                self.grid.v_lines.push(pos);
                if self.mirror_mode {
                    let mp = mirror_line(pos, iw);
                    if !self.grid.v_lines.contains(&mp) {
                        self.grid.v_lines.push(mp);
                    }
                }
                self.grid.v_lines.sort_unstable();
            }
            _ => {
                if let Some(hit) =
                    nearest_line(&self.grid.h_lines, &self.grid.v_lines, ix, iy, 12.0)
                {
                    self.push_undo();
                    self.drag_info = Some(hit);
                    self.last_hit = Some(hit);
                }
            }
        }
        let _ = shift;
    }

    pub fn handle_canvas_drag(&mut self, img_pos: (u32, u32)) {
        let Some((axis, idx)) = self.drag_info else { return };
        let Some(loaded) = &self.loaded else { return };
        let (ix, iy) = img_pos;
        let iw = loaded.image.width();
        let ih = loaded.image.height();

        if axis == 'h' {
            let pos = apply_snap(iy.min(ih.saturating_sub(1)), ih, self.snap_enabled);
            if idx < self.grid.h_lines.len() {
                self.grid.h_lines[idx] = pos;
                self.grid.h_lines.sort_unstable();
            }
        } else if idx < self.grid.v_lines.len() {
            let pos = apply_snap(ix.min(iw.saturating_sub(1)), iw, self.snap_enabled);
            self.grid.v_lines[idx] = pos;
            self.grid.v_lines.sort_unstable();
        }
    }

    pub fn nudge_line(&mut self, delta: i32) {
        if self.grid_locked {
            return;
        }
        let Some((axis, idx)) = self.last_hit else { return };
        let (iw, ih) = match self.loaded.as_ref() {
            Some(loaded) => (loaded.image.width() as i32, loaded.image.height() as i32),
            None => return,
        };
        self.push_undo();
        if axis == 'h' && idx < self.grid.h_lines.len() {
            let v = (self.grid.h_lines[idx] as i32 + delta).clamp(0, ih - 1) as u32;
            self.grid.h_lines[idx] = v;
            self.grid.h_lines.sort_unstable();
        } else if axis == 'v' && idx < self.grid.v_lines.len() {
            let v = (self.grid.v_lines[idx] as i32 + delta).clamp(0, iw - 1) as u32;
            self.grid.v_lines[idx] = v;
            self.grid.v_lines.sort_unstable();
        }
    }

    pub fn nav_to(&mut self, index: usize, ctx: &egui::Context) {
        if index < self.file_paths.len() {
            self.selected_file = index;
            let path = self.file_paths[index].clone();
            self.load_image_from_path(path, ctx);
        }
    }

    pub fn toggle_theme(&mut self, ctx: &egui::Context) {
        self.theme_name = self.theme_name.toggle();
        self.theme = Theme::get(self.theme_name);
        self.theme.apply_to_egui(ctx);
    }

    pub fn toggle_lang(&mut self) {
        self.lang = self.lang.toggle();
        crate::core::set_lang(self.lang);
    }
}