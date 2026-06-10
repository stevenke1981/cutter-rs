# GridCutter RS (cutter-rs)

Rust + egui 重寫版 **GridCutter v4**，完整複刻 Python 原版功能並優化效能。

## 特色（相對 Python 版優化）

| 優化項 | 說明 |
|--------|------|
| 原生二進位 | 無 Python / OpenCV 依賴，啟動與執行更快 |
| 模組化架構 | `core/` 業務邏輯與 `app/` GUI 分離，易於測試與維護 |
| 記憶體安全 | Rust 保證，批次處理大量圖片更穩定 |
| 跨平台 GUI | egui + wgpu，Windows / macOS / Linux |
| 單元測試 | 核心演算法（偵測、吸附、鏡像、匯出）內建測試 |

## 需求

- Rust 1.75+（建議 stable）
- Windows: Visual Studio Build Tools（MSVC）

## 建置與執行

```bash
cd cutter-rs
cargo build --release
cargo run --release
```

## 專案結構

```
cutter-rs/
├── Cargo.toml
├── README.md
├── src/
│   ├── main.rs           # 程式進入點
│   ├── lib.rs
│   ├── core/             # 可測試的核心邏輯
│   │   ├── detector.rs   # 格線自動偵測
│   │   ├── grid.rs       # 格線狀態、模板、吸附
│   │   ├── export.rs     # 切割、中繼資料、聯絡表
│   │   ├── image_ops.rs  # 旋轉、翻轉、裁邊
│   │   ├── i18n.rs       # 繁中 / 英文
│   │   ├── recent.rs     # 最近檔案
│   │   └── theme.rs      # Catppuccin 深/淺色主題
│   └── app/              # egui GUI
│       ├── state.rs      # 應用狀態
│       └── ui.rs         # 介面渲染與互動
└── tests/
```

## 功能對照（v4 完整複刻）

- F1–F5：圖片載入、自動偵測、互動編輯、切割儲存、批次處理
- F6–F15：Undo/Redo、旋轉、格式選擇、預覽、快捷鍵、主題、自動輸出、拖放、邊距、最近檔案
- F16–F25：格線模板、自訂 N×M、翻轉、鎖定、編號、聯絡表、透明度、尺寸顯示、自動裁邊、比例模板
- F26–F35：游標回饋、線條樣式/顏色、方向鍵微調、批次進度、圖片資訊、鏡像、吸附、JSON 中繼資料、檔案導航

## 快捷鍵

| 按鍵 | 功能 |
|------|------|
| Ctrl+O | 開啟圖片 |
| Ctrl+Z / Ctrl+Y | 復原 / 重做 |
| Ctrl+D | 自動偵測 |
| Ctrl+S | 切割儲存 |
| Ctrl+T | 切換主題 |
| Ctrl+L | 鎖定/解鎖格線 |
| Ctrl+N | 顯示/隱藏編號 |
| R | 旋轉 90° |
| M / G | 鏡像 / 吸附 |
| ↑↓←→ | 微調格線 ±1px |
| Esc | 回到一般模式 |

## 測試

```bash
cargo test
```

## 授權

MIT