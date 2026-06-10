use egui::Color32;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ThemeName {
    #[default]
    Dark,
    Light,
}

impl ThemeName {
    pub fn toggle(self) -> Self {
        match self {
            ThemeName::Dark => ThemeName::Light,
            ThemeName::Light => ThemeName::Dark,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Theme {
    pub bg: Color32,
    pub sidebar: Color32,
    pub surface: Color32,
    pub text: Color32,
    pub sub: Color32,
    pub blue: Color32,
    pub red: Color32,
    pub cyan: Color32,
    pub green: Color32,
    pub yellow: Color32,
    pub border: Color32,
    pub canvas: Color32,
}

impl Theme {
    pub fn get(name: ThemeName) -> Self {
        match name {
            ThemeName::Dark => Self {
                bg: Color32::from_rgb(30, 30, 46),
                sidebar: Color32::from_rgb(24, 24, 37),
                surface: Color32::from_rgb(49, 50, 68),
                text: Color32::from_rgb(205, 214, 244),
                sub: Color32::from_rgb(108, 112, 134),
                blue: Color32::from_rgb(137, 180, 250),
                red: Color32::from_rgb(243, 139, 168),
                cyan: Color32::from_rgb(137, 220, 235),
                green: Color32::from_rgb(166, 227, 161),
                yellow: Color32::from_rgb(249, 226, 175),
                border: Color32::from_rgb(69, 71, 90),
                canvas: Color32::from_rgb(17, 17, 27),
            },
            ThemeName::Light => Self {
                bg: Color32::from_rgb(239, 241, 245),
                sidebar: Color32::from_rgb(230, 233, 239),
                surface: Color32::from_rgb(204, 208, 218),
                text: Color32::from_rgb(76, 79, 105),
                sub: Color32::from_rgb(108, 111, 133),
                blue: Color32::from_rgb(30, 102, 245),
                red: Color32::from_rgb(210, 15, 57),
                cyan: Color32::from_rgb(23, 146, 153),
                green: Color32::from_rgb(64, 160, 43),
                yellow: Color32::from_rgb(223, 142, 29),
                border: Color32::from_rgb(156, 160, 176),
                canvas: Color32::from_rgb(220, 224, 232),
            },
        }
    }

    pub fn apply_to_egui(&self, ctx: &egui::Context) {
        let mut visuals = egui::Visuals::dark();
        if self.bg.r() > 128 {
            visuals = egui::Visuals::light();
        }
        visuals.panel_fill = self.bg;
        visuals.window_fill = self.surface;
        visuals.extreme_bg_color = self.canvas;
        visuals.faint_bg_color = self.sidebar;
        visuals.widgets.noninteractive.bg_fill = self.surface;
        visuals.widgets.inactive.bg_fill = self.surface;
        visuals.widgets.hovered.bg_fill = self.border;
        visuals.widgets.active.bg_fill = self.blue;
        visuals.selection.bg_fill = self.blue.gamma_multiply(0.4);
        visuals.override_text_color = Some(self.text);
        ctx.set_visuals(visuals);
    }
}