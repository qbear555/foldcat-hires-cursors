# 摺耳貓高解析度動態滑鼠游標（FoldCat HiRes Cursors）

一套以可愛摺耳貓表情製作的 **15 款 `256×256` Windows 最高標準解析度動態滑鼠游標（`.ani`）**，採用 **無損 RGBA PNG 壓縮** 與 **15–20 fps 正弦平滑動畫（每版共 160 幀）**，同時提供 **大頭重疊版** 與 **小頭錯開版** 兩種比例（兩者可並存安裝，隨時在 Windows「指標」設定中切換），並搭配 **Rust（零外部套件、純 Win32 API）**單檔圖形介面安裝器。

![雙版本並排動態對比](FoldCat_Compare.gif)

---

## 雙版本預覽

### 1. 大頭重疊版（`FoldCat_Cursors.exe` / `FoldCat_HiRes_Cursors/`）
箭頭與指示符號自然重疊於額頭／耳緣，貓咪頭像幾乎滿版（`Arrow.ani` 頭像寬度 `472 px` / `512 px`），小尺寸最醒目。

![大頭重疊版動態預覽](FoldCat_HiRes_Cursors/preview.gif)

### 2. 小頭錯開版（`FoldCat_Cursors_Small.exe` / `FoldCat_HiRes_Cursors_Small/`）
箭頭與貓頭稍微錯開（`Arrow.ani` 頭像寬度 `382 px` / `512 px`），保留更多完整箭頭輪廓。

![小頭錯開版動態預覽](FoldCat_HiRes_Cursors_Small/preview.gif)

---

## 快速下載與安裝

### 方式一：單檔圖形介面安裝器（推薦，免管理員權限）
1. 前往 [Releases 最新版本](https://github.com/qbear555/foldcat-hires-cursors/releases/latest) 下載：
   - 大頭重疊版：**`FoldCat_Cursors.exe`**（`18.03 MB`，安裝至 `%LOCALAPPDATA%\Cursors\FoldCatHiRes\`，配置名稱：`摺耳貓 (高解析度)`）
   - 小頭錯開版：**`FoldCat_Cursors_Small.exe`**（`13.85 MB`，安裝至 `%LOCALAPPDATA%\Cursors\FoldCatHiRes_Small\`，配置名稱：`摺耳貓 小頭版 (高解析度)`）
2. 雙擊執行，視窗內會即時播放 **12 幀流暢 `Arrow.ani` 動畫** 並顯示全部 15 款游標預覽。
3. 點擊 **「安裝並套用游標」**，立即生效；兩版本可同時安裝，隨時在「控制台 → 滑鼠 → 指標」切換。
4. 想復原時點擊 **「還原 Windows 預設」**，或點擊 **「解除安裝並刪除已複製的游標檔」** 完整清除該版本。

> 執行檔也支援命令列參數：`--install`、`--restore`、`--extract <資料夾>`。

### 方式二：PowerShell 腳本（免管理員權限）
1. 取得或解壓本倉庫，進入 `FoldCat_HiRes_Cursors/` 或 `FoldCat_HiRes_Cursors_Small/`。
2. 右鍵點擊 **`安裝游標.ps1`** →「使用 PowerShell 執行」。
3. 還原時執行 **`還原預設游標.ps1`**。

### 方式三：傳統 INF 安裝（需系統管理員權限）
1. 在對應資料夾的 `Setup.inf` 上按右鍵 →「安裝」。
2. 前往「控制台 → 滑鼠 → 指標」，選擇「摺耳貓 (高解析度)」或「摺耳貓 小頭版 (高解析度)」後套用。

### 調整游標大小
前往 Windows 10 / 11 **「設定 → 協助工具 → 滑鼠指標與觸控 → 大小」** 調整滑桿；游標內部採用 Windows 上限 **`256×256`** 無損 RGBA PNG 圖素，縮放後依然清晰。

---

## 靜態對比預覽（深／淺底色 + 熱點與 `64px` / `32px` 縮放）

| 大頭重疊版 | 小頭錯開版 |
| --- | --- |
| ![大頭版靜態預覽](FoldCat_HiRes_Cursors/preview.png) | ![小頭版靜態預覽](FoldCat_HiRes_Cursors_Small/preview.png) |

---

## 游標清單（共 15 款，每版合計 160 幀）

| 檔案 | 用途 | 幀數 | 循環週期 | 動畫內容 | 熱點位置 |
| --- | --- | ---: | ---: | --- | --- |
| `Arrow.ani` | 一般選擇 | 12 | 2.20 秒 | 天藍箭頭 + 大眼貓，靜止注視後平滑歪頭閃星並眨眼微笑 | 左上箭頭尖端 |
| `Hand.ani` | 連結選取 | 12 | 0.60 秒 | 粉紅箭頭 + 輕快彈跳與雙愛心漸浮放大 | 左上箭頭尖端 |
| `Help.ani` | 說明選取 | 12 | 0.60 秒 | 天藍箭頭 + 歪頭搖晃與 `?` 平滑彈性擺動 | 左上箭頭尖端 |
| `AppStarting.ani` | 背景執行 | 12 | 0.60 秒 | 天藍箭頭 + 驚訝貓與藍色進度圈 `30°`/幀絲滑旋轉 | 左上箭頭尖端 |
| `Wait.ani` | 忙碌中 | 12 | 0.60 秒 | 天藍箭頭 + 瞇眼貓、橘色進度圈旋轉與平滑滑落汗滴 | 左上箭頭尖端 |
| `Cross.ani` | 精確選取 | 10 | 0.67 秒 | 置中十字準心 + 大眼／歪頭切換與閃星漸亮 | 十字中心 |
| `IBeam.ani` | 文字選取 | 10 | 0.67 秒 | 置中 I 型線 + 吐舌貓平滑搖晃與閃星 | I 型中心 |
| `Handwriting.ani` | 手寫 | 10 | 0.67 秒 | 紫色箭頭 + 微笑貓、鉛筆平滑書寫與音符漂浮 | 左上箭頭尖端 |
| `NO.ani` | 無法使用 | 10 | 0.50 秒 | 天藍箭頭 + 氣噗噗快速左右搖頭、紅色 `⊘` 與怒筋脈動 | 左上箭頭尖端 |
| `SizeNS.ani` | 垂直調整大小 | 10 | 0.50 秒 | 青綠 `↕` 雙向箭頭正弦伸縮 + 驚訝貓 | 箭頭中心 |
| `SizeWE.ani` | 水平調整大小 | 10 | 0.50 秒 | 青綠 `↔` 雙向箭頭正弦伸縮 + 微笑貓 | 箭頭中心 |
| `SizeNWSE.ani` | 對角線調整 `↖↘` | 10 | 0.50 秒 | 琥珀 `↖↘` 雙向箭頭正弦伸縮 + 歪頭貓 | 箭頭中心 |
| `SizeNESW.ani` | 對角線調整 `↗↙` | 10 | 0.50 秒 | 琥珀 `↗↙` 雙向箭頭正弦伸縮 + 吐舌貓 | 箭頭中心 |
| `SizeAll.ani` | 移動 | 10 | 0.50 秒 | 天藍四向箭頭正弦伸縮 + 大眼貓 | 箭頭中心 |
| `UpArrow.ani` | 替代選取 | 10 | 0.67 秒 | 向上箭頭 + 驚訝／微笑浮動切換與閃星 | 上箭頭尖端 |

---

## 專案結構

```text
.
├── fisheye_foldcat_collage_9x16_cartoon.jpg   # 原始摺耳貓表情素材圖
├── FoldCat_Compare.gif                        # 雙版本並排 20fps 動態對比圖
├── FoldCat_HiRes_Cursors/                     # 大頭重疊版：15 款 256×256 .ani、預覽圖與腳本安裝檔
├── FoldCat_HiRes_Cursors_Small/               # 小頭錯開版：15 款 256×256 .ani、預覽圖與腳本安裝檔
└── foldcat_installer/                         # Rust 單檔 GUI 安裝器原始碼（零外部 crate）
    ├── Cargo.toml                             # 支援 `small` feature 切換雙版本
    ├── build.rs                               # 呼叫 Windows SDK rc.exe 內嵌圖示與 manifest
    ├── assets/                                # 大頭版 app.ico、app.rc、app.manifest、12 幀預覽素材
    ├── assets_small/                          # 小頭版 app.ico、app.rc、12 幀預覽素材
    └── src/main.rs
```

---

## 技術細節

- **已達 Windows 標準上限 `256×256`**：Windows `.cur` / `.ani` 格式的 `ICONDIRENTRY` 寬高欄位各只有 1 byte（`0` 代表 `256`）。經本機實測，`.ani` 容器內的每一幀只接受單一尺寸的 `CUR` 影像，但支援無損 RGBA PNG 壓縮；相較於未壓縮 `256×256` DIB32（160 幀約 `42 MB`／版），改用無損 PNG 可節省約 60% 空間並保持 100% 原始像素品質，且兩版共 30 個 `.ani` 皆通過 Windows `LoadCursorFromFileW` **與 `DrawIconEx` 實際像素繪製驗證**。
- **關於照片素材解析度**：向量箭頭、白框、愛心、問號、進度圈、鉛筆與陰影皆由 `512×512` 畫布超取樣縮小至 `256×256`。來源拼貼圖的 `normal`（大眼正面）頭像原生達 `355×308 px`（超過 `256`），其餘副表情則為 `136–189 px`，透過 Lanczos 插值與輕微銳化處理。
- **零外部相依 Rust GUI**：`foldcat_installer` 僅使用 Rust 標準函式庫與直接 Win32 FFI（`user32`、`gdi32`、`kernel32`、`advapi32`、`shell32`、`ole32`），Manifest 設定 `asInvoker` 與 `system` DPI aware，透過 `include_bytes!` 內嵌全部資源。

---

## 從原始碼建置 Rust 安裝器

需求：
- Rust（`x86_64-pc-windows-msvc`）
- Windows 10 / 11 SDK（提供 `rc.exe`）

```powershell
cd foldcat_installer

# 大頭重疊版
cargo build --release
# 輸出：target\release\FoldCat_Cursors.exe

# 小頭錯開版
cargo build --release --features small
# 輸出：target\release\FoldCat_Cursors.exe（可自行重新命名為 FoldCat_Cursors_Small.exe）
```

---

## 版本資訊

### `v2.0.0`
- **雙版本升級至 `256×256` 無損 RGBA PNG 最高解析度**（由 `512×512` 超取樣縮小）。
- **動畫大幅流暢化**：每款游標擴增至 **`10–12` 幀**（每版合計 **160 幀**，`15–20 fps` 正弦平滑緩動，較前版 49 幀提升 3 倍以上）。
- 兩個 Rust GUI 安裝器左上角即時預覽同步升級至 **12 幀流暢 `Arrow.ani` 動畫**。
- 新增 `20 fps` 動態預覽圖與 `FoldCat_Compare.gif` 雙版本並排對比動畫。

### `v1.2.0`
- 新增 **小頭錯開版** `FoldCat_HiRes_Cursors_Small/` 與 `FoldCat_Cursors_Small.exe`（可與大頭重疊版並存切換）。
- `foldcat_installer` 新增 `small` Cargo feature，同一份原始碼可建置雙版本。

### `v1.1.0`
- **超大貓頭重疊版排版**：讓箭頭與指示符號自然重疊於額頭／耳緣上，貓咪頭像大幅放大。
- 微調 `Wait.ani` 汗滴位置至額側，避免貼近邊緣。

### `v1.0.0`
- 以 6 種摺耳貓表情製作 15 款 `128×128` 動態 `.ani` 游標，並新增 Rust 零外部相依單檔安裝器 `FoldCat_Cursors.exe`。
