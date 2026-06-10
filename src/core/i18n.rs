use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Lang {
    #[default]
    ZhTw,
    En,
}

impl Lang {
    pub fn toggle(self) -> Self {
        match self {
            Lang::ZhTw => Lang::En,
            Lang::En => Lang::ZhTw,
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Lang::ZhTw => "zh-TW",
            Lang::En => "en",
        }
    }
}

use std::cell::RefCell;

thread_local! {
    static CURRENT_LANG: RefCell<Lang> = const { RefCell::new(Lang::ZhTw) };
}

pub fn set_lang(lang: Lang) {
    CURRENT_LANG.with(|l| *l.borrow_mut() = lang);
}

pub fn current_lang() -> Lang {
    CURRENT_LANG.with(|l| *l.borrow())
}

fn strings() -> HashMap<&'static str, HashMap<Lang, &'static str>> {
    HashMap::from([
        ("title", HashMap::from([(Lang::ZhTw, "GridCutter — 面板切割工具 v4"), (Lang::En, "GridCutter — Panel Splitter v4")])),
        ("open_image", HashMap::from([(Lang::ZhTw, "📂 開啟圖片"), (Lang::En, "📂 Open Image")])),
        ("open_folder", HashMap::from([(Lang::ZhTw, "📁 開啟資料夾"), (Lang::En, "📁 Open Folder")])),
        ("auto_detect", HashMap::from([(Lang::ZhTw, "🔍 自動偵測"), (Lang::En, "🔍 Auto-Detect")])),
        ("clear_grid", HashMap::from([(Lang::ZhTw, "✕ 清除格線"), (Lang::En, "✕ Clear Grid")])),
        ("add_h_line", HashMap::from([(Lang::ZhTw, "＋ 水平線"), (Lang::En, "＋ H-Line")])),
        ("add_v_line", HashMap::from([(Lang::ZhTw, "＋ 垂直線"), (Lang::En, "＋ V-Line")])),
        ("cut_save", HashMap::from([(Lang::ZhTw, "✂ 切割儲存"), (Lang::En, "✂ Cut & Save")])),
        ("batch_cut", HashMap::from([(Lang::ZhTw, "⚡ 批次切割"), (Lang::En, "⚡ Batch Cut")])),
        ("settings", HashMap::from([(Lang::ZhTw, "設定"), (Lang::En, "SETTINGS")])),
        ("min_panel", HashMap::from([(Lang::ZhTw, "最小面板 (px)"), (Lang::En, "Min Panel Size (px)")])),
        ("zoom", HashMap::from([(Lang::ZhTw, "縮放"), (Lang::En, "Zoom")])),
        ("output", HashMap::from([(Lang::ZhTw, "輸出"), (Lang::En, "OUTPUT")])),
        ("naming_fmt", HashMap::from([(Lang::ZhTw, "命名格式"), (Lang::En, "Naming Format")])),
        ("sequential", HashMap::from([(Lang::ZhTw, "循序  001, 002 …"), (Lang::En, "Sequential  001, 002 …")])),
        ("rowcol", HashMap::from([(Lang::ZhTw, "行列  r01_c01"), (Lang::En, "Row_Col  r01_c01")])),
        ("grid_info", HashMap::from([(Lang::ZhTw, "格線資訊"), (Lang::En, "GRID INFO")])),
        ("no_grid", HashMap::from([(Lang::ZhTw, "尚未偵測到格線"), (Lang::En, "No grid detected")])),
        ("files", HashMap::from([(Lang::ZhTw, "檔案"), (Lang::En, "FILES")])),
        ("mode_normal", HashMap::from([(Lang::ZhTw, "一般"), (Lang::En, "Normal")])),
        ("mode_add_h", HashMap::from([(Lang::ZhTw, "新增水平線"), (Lang::En, "Add H-Line")])),
        ("mode_add_v", HashMap::from([(Lang::ZhTw, "新增垂直線"), (Lang::En, "Add V-Line")])),
        ("no_image_warn", HashMap::from([(Lang::ZhTw, "請先開啟一張圖片。"), (Lang::En, "Open an image first.")])),
        ("no_grid_warn", HashMap::from([(Lang::ZhTw, "請先偵測或設定格線。"), (Lang::En, "Detect or set a grid before cutting.")])),
        ("no_files_warn", HashMap::from([(Lang::ZhTw, "請先開啟資料夾。"), (Lang::En, "Open a folder first.")])),
        ("no_grid_batch", HashMap::from([(Lang::ZhTw, "請先在一張圖片上偵測格線，\n再執行批次切割。"), (Lang::En, "Detect grid on one image first,\nthen run Batch Cut.")])),
        ("select_out_dir", HashMap::from([(Lang::ZhTw, "選擇輸出資料夾"), (Lang::En, "Select output directory")])),
        ("done_title", HashMap::from([(Lang::ZhTw, "完成"), (Lang::En, "Done")])),
        ("done_msg", HashMap::from([(Lang::ZhTw, "已儲存 {n} 個面板 → {dir}"), (Lang::En, "Saved {n} panels → {dir}")])),
        ("batch_done", HashMap::from([(Lang::ZhTw, "批次完成：共儲存 {n} 個面板"), (Lang::En, "Batch done: {n} panels saved")])),
        ("batch_skip", HashMap::from([(Lang::ZhTw, "（{n} 個檔案略過）"), (Lang::En, " ({n} files skipped)")])),
        ("grid_size", HashMap::from([(Lang::ZhTw, "格線：{r} 行 × {c} 欄\n→ {n} 個面板"), (Lang::En, "Grid: {r} rows × {c} cols\n→ {n} panels")])),
        ("init_hint", HashMap::from([(Lang::ZhTw, "開啟圖片開始使用"), (Lang::En, "Open an image to begin")])),
        ("undo", HashMap::from([(Lang::ZhTw, "↩ 復原"), (Lang::En, "↩ Undo")])),
        ("redo", HashMap::from([(Lang::ZhTw, "↪ 重做"), (Lang::En, "↪ Redo")])),
        ("rotate_cw", HashMap::from([(Lang::ZhTw, "🔄 旋轉 90°"), (Lang::En, "🔄 Rotate 90°")])),
        ("export_fmt", HashMap::from([(Lang::ZhTw, "輸出格式"), (Lang::En, "Export Format")])),
        ("preview", HashMap::from([(Lang::ZhTw, "👁 面板預覽"), (Lang::En, "👁 Preview")])),
        ("theme_toggle", HashMap::from([(Lang::ZhTw, "🌗 主題"), (Lang::En, "🌗 Theme")])),
        ("padding", HashMap::from([(Lang::ZhTw, "面板邊距 (px)"), (Lang::En, "Panel Padding (px)")])),
        ("recent_files", HashMap::from([(Lang::ZhTw, "最近開啟"), (Lang::En, "RECENT FILES")])),
        ("no_recent", HashMap::from([(Lang::ZhTw, "（無紀錄）"), (Lang::En, "(none)")])),
        ("grid_template", HashMap::from([(Lang::ZhTw, "格線模板"), (Lang::En, "Grid Template")])),
        ("template_1x1", HashMap::from([(Lang::ZhTw, "1×1（不切割）"), (Lang::En, "1×1 (no cut)")])),
        ("template_2x2", HashMap::from([(Lang::ZhTw, "2×2"), (Lang::En, "2×2")])),
        ("template_3x3", HashMap::from([(Lang::ZhTw, "3×3"), (Lang::En, "3×3")])),
        ("template_4x4", HashMap::from([(Lang::ZhTw, "4×4"), (Lang::En, "4×4")])),
        ("template_5x5", HashMap::from([(Lang::ZhTw, "5×5"), (Lang::En, "5×5")])),
        ("template_6x6", HashMap::from([(Lang::ZhTw, "6×6"), (Lang::En, "6×6")])),
        ("custom_grid", HashMap::from([(Lang::ZhTw, "自訂 N×M …"), (Lang::En, "Custom N×M …")])),
        ("custom_rows", HashMap::from([(Lang::ZhTw, "列數 (rows)"), (Lang::En, "Rows")])),
        ("custom_cols", HashMap::from([(Lang::ZhTw, "欄數 (cols)"), (Lang::En, "Cols")])),
        ("flip_h", HashMap::from([(Lang::ZhTw, "↔ 水平翻轉"), (Lang::En, "↔ Flip H")])),
        ("flip_v", HashMap::from([(Lang::ZhTw, "↕ 垂直翻轉"), (Lang::En, "↕ Flip V")])),
        ("grid_lock", HashMap::from([(Lang::ZhTw, "🔒 鎖定格線"), (Lang::En, "🔒 Lock Grid")])),
        ("grid_unlock", HashMap::from([(Lang::ZhTw, "🔓 解鎖格線"), (Lang::En, "🔓 Unlock Grid")])),
        ("locked_warn", HashMap::from([(Lang::ZhTw, "格線已鎖定，請先解鎖。"), (Lang::En, "Grid is locked. Unlock first.")])),
        ("show_numbers", HashMap::from([(Lang::ZhTw, "顯示編號"), (Lang::En, "Show Numbers")])),
        ("hide_numbers", HashMap::from([(Lang::ZhTw, "隱藏編號"), (Lang::En, "Hide Numbers")])),
        ("contact_sheet", HashMap::from([(Lang::ZhTw, "📋 合併總覽"), (Lang::En, "📋 Contact Sheet")])),
        ("grid_opacity", HashMap::from([(Lang::ZhTw, "格線透明度"), (Lang::En, "Grid Opacity")])),
        ("show_panel_size", HashMap::from([(Lang::ZhTw, "顯示面板尺寸"), (Lang::En, "Show Panel Size")])),
        ("auto_trim", HashMap::from([(Lang::ZhTw, "✂ 自動裁邊"), (Lang::En, "✂ Auto-Trim")])),
        ("ratio_template", HashMap::from([(Lang::ZhTw, "比例模板"), (Lang::En, "Ratio Template")])),
        ("ratio_16_9", HashMap::from([(Lang::ZhTw, "16:9 (3行)"), (Lang::En, "16:9 (3 rows)")])),
        ("ratio_4_3", HashMap::from([(Lang::ZhTw, "4:3 (3行)"), (Lang::En, "4:3 (3 rows)")])),
        ("ratio_3_2", HashMap::from([(Lang::ZhTw, "3:2 (3行)"), (Lang::En, "3:2 (3 rows)")])),
        ("line_style", HashMap::from([(Lang::ZhTw, "格線樣式"), (Lang::En, "Line Style")])),
        ("style_solid", HashMap::from([(Lang::ZhTw, "實線"), (Lang::En, "Solid")])),
        ("style_dashed", HashMap::from([(Lang::ZhTw, "虛線"), (Lang::En, "Dashed")])),
        ("style_dotted", HashMap::from([(Lang::ZhTw, "點線"), (Lang::En, "Dotted")])),
        ("style_dashdot", HashMap::from([(Lang::ZhTw, "點劃線"), (Lang::En, "Dash-Dot")])),
        ("line_width", HashMap::from([(Lang::ZhTw, "格線寬度"), (Lang::En, "Line Width")])),
        ("line_color_h", HashMap::from([(Lang::ZhTw, "水平線顏色"), (Lang::En, "H-Line Color")])),
        ("line_color_v", HashMap::from([(Lang::ZhTw, "垂直線顏色"), (Lang::En, "V-Line Color")])),
        ("image_info", HashMap::from([(Lang::ZhTw, "圖片資訊"), (Lang::En, "Image Info")])),
        ("mirror_on", HashMap::from([(Lang::ZhTw, "🪞 鏡像 ON"), (Lang::En, "🪞 Mirror ON")])),
        ("mirror_off", HashMap::from([(Lang::ZhTw, "🪞 鏡像 OFF"), (Lang::En, "🪞 Mirror OFF")])),
        ("snap_on", HashMap::from([(Lang::ZhTw, "📐 吸附 ON"), (Lang::En, "📐 Snap ON")])),
        ("snap_off", HashMap::from([(Lang::ZhTw, "📐 吸附 OFF"), (Lang::En, "📐 Snap OFF")])),
        ("nav_first", HashMap::from([(Lang::ZhTw, "⏮ 首張"), (Lang::En, "⏮ First")])),
        ("nav_prev", HashMap::from([(Lang::ZhTw, "◀ 上一張"), (Lang::En, "◀ Prev")])),
        ("nav_next", HashMap::from([(Lang::ZhTw, "▶ 下一張"), (Lang::En, "▶ Next")])),
        ("nav_last", HashMap::from([(Lang::ZhTw, "⏭ 末張"), (Lang::En, "⏭ Last")])),
        ("preview_title", HashMap::from([(Lang::ZhTw, "面板預覽"), (Lang::En, "Panel Preview")])),
        ("batch_progress", HashMap::from([(Lang::ZhTw, "批次進度"), (Lang::En, "Batch Progress")])),
        ("shortcuts_hint", HashMap::from([(Lang::ZhTw, "快捷鍵：Ctrl+O 開圖 · Ctrl+Z 復原 · Ctrl+Y 重做\nCtrl+D 偵測 · R 旋轉 · Ctrl+S 切割儲存"), (Lang::En, "Shortcuts: Ctrl+O open · Ctrl+Z undo · Ctrl+Y redo\nCtrl+D detect · R rotate · Ctrl+S cut")])),
        ("drag_drop_hint", HashMap::from([(Lang::ZhTw, "拖曳圖片到視窗即可開啟"), (Lang::En, "Drag-and-drop image here to open")])),
        ("language", HashMap::from([(Lang::ZhTw, "語言"), (Lang::En, "Language")])),
    ])
}

pub fn t(key: &str) -> String {
    let lang = current_lang();
    let all = strings();
    all.get(key)
        .and_then(|m| m.get(&lang).or(m.get(&Lang::En)).copied())
        .unwrap_or(key)
        .to_string()
}

pub fn tf(key: &str, replacements: &[(&str, &str)]) -> String {
    let mut text = t(key);
    for (k, v) in replacements {
        text = text.replace(&format!("{{{k}}}"), v);
    }
    text
}