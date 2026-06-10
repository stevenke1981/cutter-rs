use egui::{self, Color32, Pos2, Rect, Sense, Stroke, Vec2};

use crate::core::{
    t, LineStyle, GRID_TEMPLATES, MODE_ADD_H, MODE_ADD_V, MODE_NORMAL, RATIO_TEMPLATES,
};
use crate::app::fonts::warmup_sidebar_glyphs;
use crate::CutterApp;

impl eframe::App for CutterApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if !self.fonts_warmed_up {
            warmup_sidebar_glyphs(ctx);
            self.fonts_warmed_up = true;
        }

        self.handle_shortcuts(ctx);
        self.handle_dropped_files(ctx);
        self.process_deferred(ctx);

        if self.fit_pending {
            self.scale = 1.0;
            self.fit_pending = false;
        }

        egui::TopBottomPanel::top("toolbar").show(ctx, |ui| {
            self.render_toolbar(ui, ctx);
        });

        egui::TopBottomPanel::bottom("statusbar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(&self.status);
                if let Some((cur, total)) = self.batch_progress {
                    ui.separator();
                    ui.add(egui::ProgressBar::new(cur as f32 / total as f32).text(format!(
                        "{} {cur}/{total}",
                        t("batch_progress")
                    )));
                }
            });
        });

        egui::SidePanel::left("sidebar")
            .resizable(true)
            .default_width(240.0)
            .min_width(180.0)
            .show(ctx, |ui| {
                self.render_sidebar(ui);
            });

        egui::CentralPanel::default().show(ctx, |ui| {
            self.render_canvas(ui);
        });

        if self.show_preview {
            self.render_preview_window(ctx);
        }

        if self.show_custom_grid {
            self.render_custom_grid_dialog(ctx);
        }

        if self.toast.is_some() {
            let msg = self.toast.clone().unwrap_or_default();
            let mut show = true;
            let mut dismiss = false;
            egui::Window::new(t("done_title"))
                .open(&mut show)
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
                .show(ctx, |ui| {
                    ui.label(&msg);
                    if ui.button("OK").clicked() {
                        dismiss = true;
                    }
                });
            if !show || dismiss {
                self.toast = None;
            }
        }
    }
}

impl CutterApp {
    fn handle_shortcuts(&mut self, ctx: &egui::Context) {
        let mods = ctx.input(|i| i.modifiers);
        ctx.input(|i| {
            if mods.ctrl && i.key_pressed(egui::Key::O) {
                self.pending_open = true;
            }
            if mods.ctrl && i.key_pressed(egui::Key::Z) {
                self.undo();
            }
            if mods.ctrl && i.key_pressed(egui::Key::Y) {
                self.redo();
            }
            if mods.ctrl && i.key_pressed(egui::Key::D) {
                self.detect_grid();
            }
            if mods.ctrl && i.key_pressed(egui::Key::S) {
                self.pending_cut = true;
            }
            if mods.ctrl && i.key_pressed(egui::Key::T) {
                self.pending_theme = true;
            }
            if mods.ctrl && i.key_pressed(egui::Key::L) {
                self.grid_locked = !self.grid_locked;
            }
            if mods.ctrl && i.key_pressed(egui::Key::N) {
                self.show_numbers = !self.show_numbers;
            }
            if i.key_pressed(egui::Key::R) {
                self.pending_rotate = true;
            }
            if i.key_pressed(egui::Key::M) {
                self.mirror_mode = !self.mirror_mode;
            }
            if i.key_pressed(egui::Key::G) {
                self.snap_enabled = !self.snap_enabled;
            }
            if i.key_pressed(egui::Key::Escape) {
                self.mode = MODE_NORMAL;
            }
            if i.key_pressed(egui::Key::ArrowLeft) {
                self.nudge_line(-1);
            }
            if i.key_pressed(egui::Key::ArrowRight) {
                self.nudge_line(1);
            }
            if i.key_pressed(egui::Key::ArrowUp) {
                self.nudge_line(-1);
            }
            if i.key_pressed(egui::Key::ArrowDown) {
                self.nudge_line(1);
            }
        });

        if self.pending_open {
            self.pending_open = false;
            self.open_image_dialog(ctx);
        }
        if self.pending_cut {
            self.pending_cut = false;
            self.cut_and_save();
        }
        if self.pending_rotate {
            self.pending_rotate = false;
            self.rotate(ctx);
        }
        if self.pending_theme {
            self.pending_theme = false;
            self.toggle_theme(ctx);
        }
    }

    fn handle_dropped_files(&mut self, ctx: &egui::Context) {
        let dropped: Vec<String> = ctx.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .filter_map(|f| f.path.as_ref().map(|p| p.display().to_string()))
                .collect()
        });
        for path in dropped {
            if crate::core::is_image_path(&path.to_lowercase()) {
                let pb = std::path::PathBuf::from(&path);
                self.file_paths = vec![pb.clone()];
                self.load_image_from_path(pb, ctx);
                break;
            }
        }
    }

    fn render_toolbar(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        ui.horizontal_wrapped(|ui| {
            if ui.button(t("open_image")).clicked() {
                self.open_image_dialog(ctx);
            }
            if ui.button(t("open_folder")).clicked() {
                self.open_folder_dialog(ctx);
            }
            ui.separator();
            if ui.button(t("auto_detect")).clicked() {
                self.detect_grid();
            }
            if ui.button(t("clear_grid")).clicked() {
                self.clear_grid();
            }
            ui.separator();
            let h_active = self.mode == MODE_ADD_H;
            let v_active = self.mode == MODE_ADD_V;
            if ui.selectable_label(h_active, t("add_h_line")).clicked() {
                self.mode = if h_active { MODE_NORMAL } else { MODE_ADD_H };
            }
            if ui.selectable_label(v_active, t("add_v_line")).clicked() {
                self.mode = if v_active { MODE_NORMAL } else { MODE_ADD_V };
            }
            ui.separator();
            if ui.button(t("undo")).clicked() {
                self.undo();
            }
            if ui.button(t("redo")).clicked() {
                self.redo();
            }
            ui.separator();
            if ui.button(t("rotate_cw")).clicked() {
                self.rotate(ctx);
            }
            if ui.button(t("preview")).clicked() {
                self.show_preview = true;
            }
            ui.separator();
            if ui.button(t("cut_save")).clicked() {
                self.cut_and_save();
            }
            if ui.button(t("batch_cut")).clicked() {
                self.batch_cut();
            }
            ui.separator();
            if ui.button(t("flip_h")).clicked() {
                self.flip_h(ctx);
            }
            if ui.button(t("flip_v")).clicked() {
                self.flip_v(ctx);
            }
            ui.separator();
            let lock_label = if self.grid_locked {
                t("grid_unlock")
            } else {
                t("grid_lock")
            };
            if ui.button(lock_label).clicked() {
                self.grid_locked = !self.grid_locked;
            }
            let num_label = if self.show_numbers {
                t("hide_numbers")
            } else {
                t("show_numbers")
            };
            if ui.button(num_label).clicked() {
                self.show_numbers = !self.show_numbers;
            }
            ui.separator();
            if ui.button(t("contact_sheet")).clicked() {
                self.export_contact_sheet();
            }
            if ui.button(t("auto_trim")).clicked() {
                self.auto_trim_image(ctx);
            }
            ui.separator();
            let mirror_label = if self.mirror_mode {
                t("mirror_on")
            } else {
                t("mirror_off")
            };
            if ui.button(mirror_label).clicked() {
                self.mirror_mode = !self.mirror_mode;
            }
            let snap_label = if self.snap_enabled {
                t("snap_on")
            } else {
                t("snap_off")
            };
            if ui.button(snap_label).clicked() {
                self.snap_enabled = !self.snap_enabled;
            }
            ui.separator();
            if ui.button(t("theme_toggle")).clicked() {
                self.toggle_theme(ctx);
            }
            if ui.button(t("language")).clicked() {
                self.toggle_lang();
            }

            ui.separator();
            let mode_label = match self.mode {
                MODE_ADD_H => t("mode_add_h"),
                MODE_ADD_V => t("mode_add_v"),
                _ => t("mode_normal"),
            };
            ui.colored_label(self.theme.yellow, format!("● {mode_label}"));
        });
    }

    fn render_sidebar(&mut self, ui: &mut egui::Ui) {
        egui::ScrollArea::vertical()
            .id_salt("sidebar_scroll")
            .show(ui, |ui| {
            ui.heading(t("settings"));
            ui.add(egui::Slider::new(&mut self.min_panel, 10..=400).text(t("min_panel")));
            ui.label(format!("{} {:.0}%", t("zoom"), self.scale * 100.0));
            ui.add(egui::Slider::new(&mut self.scale, 0.1..=3.0));
            ui.add(egui::Slider::new(&mut self.padding, 0..=50).text(t("padding")));

            ui.separator();
            ui.heading(t("grid_template"));
            let grid_label = if self.selected_grid_template.is_empty() {
                t("grid_template")
            } else {
                t(&self.selected_grid_template)
            };
            egui::ComboBox::from_id_salt("grid_template_combo")
                .width(ui.available_width())
                .selected_text(grid_label)
                .show_ui(ui, |ui| {
                    for (key, rows, cols) in GRID_TEMPLATES {
                        let label = t(key);
                        if ui
                            .selectable_label(self.selected_grid_template == *key, &label)
                            .clicked()
                        {
                            self.selected_grid_template = (*key).to_string();
                            self.apply_grid_template(*rows, *cols);
                        }
                    }
                });
            if ui.button(t("custom_grid")).clicked() {
                self.show_custom_grid = true;
            }

            ui.separator();
            ui.heading(t("ratio_template"));
            let ratio_label = if self.selected_ratio_template.is_empty() {
                t("ratio_template")
            } else {
                t(&self.selected_ratio_template)
            };
            egui::ComboBox::from_id_salt("ratio_template_combo")
                .width(ui.available_width())
                .selected_text(ratio_label)
                .show_ui(ui, |ui| {
                    for (key, rows, wp, hp) in RATIO_TEMPLATES {
                        let label = t(key);
                        if ui
                            .selectable_label(self.selected_ratio_template == *key, &label)
                            .clicked()
                        {
                            self.selected_ratio_template = (*key).to_string();
                            self.apply_ratio(*rows, *wp, *hp);
                        }
                    }
                });

            ui.separator();
            ui.label(format!("{} {:.0}%", t("grid_opacity"), self.grid_opacity * 100.0));
            ui.add(egui::Slider::new(&mut self.grid_opacity, 0.1..=1.0));
            ui.checkbox(&mut self.show_panel_size, t("show_panel_size"));

            ui.separator();
            ui.heading(t("line_style"));
            egui::ComboBox::from_label("")
                .selected_text(t(self.line_style.key()))
                .show_ui(ui, |ui| {
                    for style in LineStyle::ALL {
                        ui.selectable_value(&mut self.line_style, style, t(style.key()));
                    }
                });
            ui.add(egui::Slider::new(&mut self.line_width, 1.0..=10.0).text(t("line_width")));

            let mut h_color = self.color_h.unwrap_or(self.theme.red);
            let mut v_color = self.color_v.unwrap_or(self.theme.cyan);
            ui.horizontal(|ui| {
                ui.color_edit_button_srgba(&mut h_color);
                ui.label(t("line_color_h"));
            });
            ui.horizontal(|ui| {
                ui.color_edit_button_srgba(&mut v_color);
                ui.label(t("line_color_v"));
            });
            self.color_h = Some(h_color);
            self.color_v = Some(v_color);

            ui.separator();
            ui.heading(t("output"));
            ui.label(t("naming_fmt"));
            ui.radio_value(&mut self.naming, crate::core::NamingMode::Sequential, t("sequential"));
            ui.radio_value(&mut self.naming, crate::core::NamingMode::RowCol, t("rowcol"));
            ui.label(t("export_fmt"));
            ui.radio_value(&mut self.export_format, crate::core::ExportFormat::Png, "PNG");
            ui.radio_value(&mut self.export_format, crate::core::ExportFormat::Jpeg, "JPEG");
            ui.radio_value(&mut self.export_format, crate::core::ExportFormat::WebP, "WebP");

            ui.separator();
            ui.heading(t("grid_info"));
            ui.label(self.grid_info_text());

            ui.separator();
            ui.heading(t("image_info"));
            ui.label(self.image_info_text());

            ui.separator();
            ui.label(t("shortcuts_hint"));
            ui.label(t("drag_drop_hint"));

            ui.separator();
            ui.heading(t("recent_files"));
            if self.recent.is_empty() {
                ui.label(t("no_recent"));
            } else {
                let recent = self.recent.clone();
                for path in recent {
                    let name = std::path::Path::new(&path)
                        .file_name()
                        .map(|n| n.to_string_lossy().to_string())
                        .unwrap_or(path.clone());
                    if ui.link(format!("· {name}")).clicked() {
                        if std::path::Path::new(&path).exists() {
                            let pb = std::path::PathBuf::from(&path);
                            self.file_paths = vec![pb.clone()];
                            // ctx not available here — defer via pending path
                            self.pending_load = Some(pb);
                        } else {
                            self.recent.retain(|p| p != &path);
                            crate::core::save_recent(&self.recent);
                        }
                    }
                }
            }

            ui.separator();
            ui.heading(t("files"));
            ui.horizontal(|ui| {
                if ui.small_button(t("nav_first")).clicked() {
                    self.pending_nav = Some(0);
                }
                if ui.small_button(t("nav_prev")).clicked() {
                    let idx = self.selected_file.saturating_sub(1);
                    self.pending_nav = Some(idx);
                }
                if ui.small_button(t("nav_next")).clicked() {
                    let idx = (self.selected_file + 1).min(self.file_paths.len().saturating_sub(1));
                    self.pending_nav = Some(idx);
                }
                if ui.small_button(t("nav_last")).clicked() {
                    self.pending_nav = Some(self.file_paths.len().saturating_sub(1));
                }
            });

            let selected = self.selected_file;
            egui::ScrollArea::vertical()
                .max_height(200.0)
                .show(ui, |ui| {
                    for (i, path) in self.file_paths.iter().enumerate() {
                        let name = path.file_name().unwrap_or_default().to_string_lossy();
                        if ui.selectable_label(i == selected, name).clicked() {
                            self.pending_nav = Some(i);
                        }
                    }
                });
        });
    }

    fn render_canvas(&mut self, ui: &mut egui::Ui) {
        let Some(loaded) = &self.loaded else {
            ui.centered_and_justified(|ui| {
                ui.label(t("init_hint"));
            });
            return;
        };

        let tex = loaded.texture.clone();
        let iw = loaded.image.width() as f32;
        let ih = loaded.image.height() as f32;
        let disp_w = iw * self.scale;
        let disp_h = ih * self.scale;

        egui::ScrollArea::both()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let (rect, response) = ui.allocate_exact_size(
                    Vec2::new(disp_w, disp_h),
                    Sense::click_and_drag(),
                );

                if let Some(tex) = &tex {
                    ui.painter().image(
                        tex.id(),
                        rect,
                        Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                        Color32::WHITE,
                    );
                }

                self.draw_grid_overlay(ui, rect, iw, ih);

                if self.grid_locked {
                    ui.painter().text(
                        rect.right_top() + Vec2::new(-8.0, 8.0),
                        egui::Align2::RIGHT_TOP,
                        "🔒",
                        egui::FontId::proportional(16.0),
                        self.theme.yellow,
                    );
                }

                if response.hovered() {
                    let pointer = ui.input(|i| i.pointer.hover_pos());
                    if let Some(pos) = pointer {
                        if rect.contains(pos) {
                            let rel = pos - rect.min;
                            let ix = (rel.x / self.scale) as u32;
                            let iy = (rel.y / self.scale) as u32;
                            if !self.grid_locked && self.mode == MODE_NORMAL {
                                if crate::core::nearest_line(
                                    &self.grid.h_lines,
                                    &self.grid.v_lines,
                                    ix,
                                    iy,
                                    12.0,
                                )
                                .is_some()
                                {
                                    ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
                                }
                            }
                        }
                    }
                }

                if response.drag_started() {
                    if let Some(pos) = response.interact_pointer_pos() {
                        let rel = pos - rect.min;
                        let ix = (rel.x / self.scale) as u32;
                        let iy = (rel.y / self.scale) as u32;
                        self.handle_canvas_click((ix, iy), egui::PointerButton::Primary, false);
                    }
                }
                if response.dragged() {
                    if let Some(pos) = response.interact_pointer_pos() {
                        let rel = pos - rect.min;
                        let ix = (rel.x / self.scale).clamp(0.0, iw - 1.0) as u32;
                        let iy = (rel.y / self.scale).clamp(0.0, ih - 1.0) as u32;
                        self.handle_canvas_drag((ix, iy));
                    }
                }
                if response.drag_stopped() {
                    self.drag_info = None;
                }

                if response.secondary_clicked() {
                    if let Some(pos) = response.interact_pointer_pos() {
                        let rel = pos - rect.min;
                        let ix = (rel.x / self.scale) as u32;
                        let iy = (rel.y / self.scale) as u32;
                        self.handle_canvas_click((ix, iy), egui::PointerButton::Secondary, false);
                    }
                }

                if response.clicked() && self.mode != MODE_NORMAL {
                    if let Some(pos) = response.interact_pointer_pos() {
                        let rel = pos - rect.min;
                        let ix = (rel.x / self.scale) as u32;
                        let iy = (rel.y / self.scale) as u32;
                        self.handle_canvas_click((ix, iy), egui::PointerButton::Primary, false);
                    }
                }

                let scroll = ui.input(|i| i.raw_scroll_delta.y);
                if response.hovered() && scroll != 0.0 {
                    self.scale = (self.scale + scroll * 0.001).clamp(0.1, 3.0);
                }
            });
    }

    fn draw_grid_overlay(&self, ui: &mut egui::Ui, rect: Rect, iw: f32, ih: f32) {
        let painter = ui.painter().with_clip_rect(rect);
        let color_h = self.color_h.unwrap_or(self.theme.red);
        let color_v = self.color_v.unwrap_or(self.theme.cyan);
        let alpha = (self.grid_opacity * 255.0) as u8;
        let h_color = Color32::from_rgba_unmultiplied(color_h.r(), color_h.g(), color_h.b(), alpha);
        let v_color = Color32::from_rgba_unmultiplied(color_v.r(), color_v.g(), color_v.b(), alpha);

        let stroke = |color: Color32| {
            let style = self.line_style;
            match style {
                LineStyle::Solid => Stroke::new(self.line_width, color),
                LineStyle::Dashed => Stroke {
                    width: self.line_width,
                    color,
                    ..Stroke::new(self.line_width, color)
                },
                LineStyle::Dotted => Stroke::new(self.line_width * 0.5, color),
                LineStyle::DashDot => Stroke::new(self.line_width, color),
            }
        };

        for &hy in &self.grid.h_lines {
            let y = rect.min.y + hy as f32 * self.scale;
            painter.line_segment(
                [Pos2::new(rect.min.x, y), Pos2::new(rect.max.x, y)],
                stroke(h_color),
            );
        }
        for &vx in &self.grid.v_lines {
            let x = rect.min.x + vx as f32 * self.scale;
            painter.line_segment(
                [Pos2::new(x, rect.min.y), Pos2::new(x, rect.max.y)],
                stroke(v_color),
            );
        }

        let rows = self.grid.rows();
        let cols = self.grid.cols();
        if rows > 0 && cols > 0 {
            for r in 0..rows {
                for c in 0..cols {
                    let x1 = rect.min.x + self.grid.v_lines[c] as f32 * self.scale;
                    let x2 = rect.min.x + self.grid.v_lines[c + 1] as f32 * self.scale;
                    let y1 = rect.min.y + self.grid.h_lines[r] as f32 * self.scale;
                    let y2 = rect.min.y + self.grid.h_lines[r + 1] as f32 * self.scale;
                    let cx = (x1 + x2) / 2.0;
                    let cy = (y1 + y2) / 2.0;

                    if self.show_numbers {
                        let idx = r * cols + c + 1;
                        painter.text(
                            Pos2::new(cx, cy),
                            egui::Align2::CENTER_CENTER,
                            idx.to_string(),
                            egui::FontId::proportional(14.0 * self.scale),
                            self.theme.yellow,
                        );
                    }
                    if self.show_panel_size {
                        let pw = self.grid.v_lines[c + 1] - self.grid.v_lines[c];
                        let ph = self.grid.h_lines[r + 1] - self.grid.h_lines[r];
                        let offset = if self.show_numbers { 16.0 } else { 0.0 };
                        painter.text(
                            Pos2::new(cx, cy + offset),
                            egui::Align2::CENTER_CENTER,
                            format!("{pw}×{ph}"),
                            egui::FontId::proportional(10.0 * self.scale),
                            self.theme.green,
                        );
                    }
                }
            }
        }

        let _ = (iw, ih);
    }

    fn render_preview_window(&mut self, ctx: &egui::Context) {
        let mut open = self.show_preview;
        egui::Window::new(t("preview_title"))
            .open(&mut open)
            .resizable(true)
            .default_size([600.0, 500.0])
            .show(ctx, |ui| {
                if !self.grid.is_valid() {
                    ui.label(t("no_grid_warn"));
                    return;
                }
                let Some(loaded) = &self.loaded else {
                    ui.label(t("no_image_warn"));
                    return;
                };
                let rows = self.grid.rows();
                let cols = self.grid.cols();
                let rgba = loaded.image.to_rgba8();
                let (iw, ih) = rgba.dimensions();
                let thumb = 120.0;

                egui::Grid::new("preview_grid").show(ui, |ui| {
                    for r in 0..rows {
                        for c in 0..cols {
                            let y1 = self.grid.h_lines[r].saturating_add(self.padding).min(ih);
                            let y2 = self
                                .grid
                                .h_lines
                                .get(r + 1)
                                .map(|v| v.saturating_sub(self.padding).max(y1.saturating_add(1)).min(ih))
                                .unwrap_or(ih);
                            let x1 = self.grid.v_lines[c].saturating_add(self.padding).min(iw);
                            let x2 = self
                                .grid
                                .v_lines
                                .get(c + 1)
                                .map(|v| v.saturating_sub(self.padding).max(x1.saturating_add(1)).min(iw))
                                .unwrap_or(iw);
                            if x2 > x1 && y2 > y1 {
                                let panel = image::imageops::crop_imm(&rgba, x1, y1, x2 - x1, y2 - y1);
                                let mut dyn_img =
                                    image::DynamicImage::ImageRgba8(panel.to_image());
                                dyn_img = dyn_img.thumbnail(thumb as u32, thumb as u32);
                                let color = crate::core::dynamic_to_color_image(&dyn_img);
                                let tex = ui.ctx().load_texture(
                                    format!("prev_{r}_{c}"),
                                    color,
                                    egui::TextureOptions::LINEAR,
                                );
                                ui.vertical(|ui| {
                                    ui.image((tex.id(), Vec2::splat(thumb)));
                                    ui.label(format!("#{}", r * cols + c + 1));
                                });
                            }
                            ui.end_row();
                        }
                    }
                });
            });
        self.show_preview = open;
    }

    fn render_custom_grid_dialog(&mut self, ctx: &egui::Context) {
        let mut open = self.show_custom_grid;
        let mut apply = None;
        let mut cancel = false;
        egui::Window::new(t("custom_grid"))
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .show(ctx, |ui| {
                ui.label(t("custom_rows"));
                ui.text_edit_singleline(&mut self.custom_rows);
                ui.label(t("custom_cols"));
                ui.text_edit_singleline(&mut self.custom_cols);
                ui.horizontal(|ui| {
                    if ui.button("OK").clicked() {
                        if let (Ok(rows), Ok(cols)) = (
                            self.custom_rows.parse::<u32>(),
                            self.custom_cols.parse::<u32>(),
                        ) {
                            if (1..=20).contains(&rows) && (1..=20).contains(&cols) {
                                apply = Some((rows, cols));
                            }
                        }
                    }
                    if ui.button("Cancel").clicked() {
                        cancel = true;
                    }
                });
            });
        if let Some((rows, cols)) = apply {
            self.apply_grid_template(rows, cols);
            open = false;
        }
        if cancel {
            open = false;
        }
        self.show_custom_grid = open;
    }
}

// Extra fields for deferred actions (need ctx)
impl CutterApp {
    pub fn process_deferred(&mut self, ctx: &egui::Context) {
        if let Some(path) = self.pending_load.take() {
            self.load_image_from_path(path, ctx);
        }
        if let Some(idx) = self.pending_nav.take() {
            self.nav_to(idx, ctx);
        }
    }
}

