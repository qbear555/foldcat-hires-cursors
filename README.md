# 摺耳貓高解析度動態滑鼠游標（FoldCat HiRes Cursors）

一套以可愛摺耳貓表情製作的 **15 款 `128×128` Windows 高解析度動態滑鼠游標（`.ani`）**，保留清晰的高對比向量箭頭與指示符號，並搭配使用 **Rust（零外部套件、純 Win32 API）**編譯的單檔圖形介面安裝器。

![摺耳貓 15 款高解析度動態滑鼠游標預覽](FoldCat_HiRes_Cursors/preview.gif)

---

## 快速下載與安裝

### 方式一：單檔圖形介面安裝器（推薦，免管理員權限）
1. 前往 [Releases 最新版本](https://github.com/qbear555/foldcat-hires-cursors/releases/latest) 下載 **`FoldCat_Cursors.exe`**。
2. 雙擊執行，視窗內會即時播放 `Arrow.ani` 動畫並顯示全部 15 款游標預覽。
3. 點擊 **「安裝並套用游標」**，程式會將內嵌的 15 個 `.ani` 寫入 `%LOCALAPPDATA%\Cursors\FoldCatHiRes\`、註冊並套用「摺耳貓 (高解析度)」游標配置，立即生效。
4. 想復原時點擊 **「還原 Windows 預設」**，或點擊 **「解除安裝並刪除已複製的游標檔」** 完整清除。

> 執行檔也支援命令列參數：`--install`、`--restore`、`--extract <資料夾>`。

### 方式二：PowerShell 腳本（免管理員權限）
1. 取得或解壓本倉庫，進入 `FoldCat_HiRes_Cursors/`。
2. 右鍵點擊 **`安裝游標.ps1`** →「使用 PowerShell 執行」。
3. 還原時執行 **`還原預設游標.ps1`**。

### 方式三：傳統 INF 安裝（需系統管理員權限）
1. 在 `FoldCat_HiRes_Cursors/Setup.inf` 上按右鍵 →「安裝」。
2. 前往「控制台 → 滑鼠 → 指標」，選擇「摺耳貓 (高解析度)」後套用。

### 調整游標大小
前往 Windows 10 / 11 **「設定 → 協助工具 → 滑鼠指標與觸控 → 大小」** 調整滑桿；游標內部採用 `128×128` 未壓縮 32-bit BGRA 圖素，縮放後依然清晰。

---

## 靜態對比預覽（深／淺底色 + 熱點與 `64px` / `32px` 縮放）

![靜態對比預覽](FoldCat_HiRes_Cursors/preview.png)

---

## 游標清單（共 15 款）

| 檔案 | 用途 | 幀數 | 循環週期 | 動畫內容 | 熱點位置 |
| --- | --- | ---: | ---: | --- | --- |
| `Arrow.ani` | 一般選擇 | 4 | 1.92 秒 | 天藍箭頭 + 大眼貓，定時歪頭閃星並眨眼微笑 | 左上箭頭尖端 |
| `Hand.ani` | 連結選取 | 3 | 0.67 秒 | 粉紅箭頭 + 微笑跳動與冒愛心 | 左上箭頭尖端 |
| `Help.ani` | 說明選取 | 3 | 0.53 秒 | 天藍箭頭 + 歪頭好奇貓與跳動 `?` | 左上箭頭尖端 |
| `AppStarting.ani` | 背景執行 | 6 | 0.60 秒 | 天藍箭頭 + 驚訝貓與藍色旋轉進度圈 | 左上箭頭尖端 |
| `Wait.ani` | 忙碌中 | 6 | 0.70 秒 | 天藍箭頭 + 瞇眼貓與橘色旋轉圈、汗滴 | 左上箭頭尖端 |
| `Cross.ani` | 精確選取 | 2 | 0.53 秒 | 置中十字準心 + 大眼／歪頭切換與閃星 | 十字中心 |
| `IBeam.ani` | 文字選取 | 2 | 0.53 秒 | 置中 I 型線 + 吐舌貓微晃與閃星 | I 型中心 |
| `Handwriting.ani` | 手寫 | 3 | 0.60 秒 | 紫色箭頭 + 微笑貓、鉛筆擺動與音符 | 左上箭頭尖端 |
| `NO.ani` | 無法使用 | 4 | 0.53 秒 | 天藍箭頭 + 氣噗噗左右搖頭、紅色 `⊘` 與怒筋 | 左上箭頭尖端 |
| `SizeNS.ani` | 垂直調整大小 | 3 | 0.50 秒 | 青綠 `↕` 雙向箭頭伸縮 + 驚訝貓 | 箭頭中心 |
| `SizeWE.ani` | 水平調整大小 | 3 | 0.50 秒 | 青綠 `↔` 雙向箭頭伸縮 + 微笑貓 | 箭頭中心 |
| `SizeNWSE.ani` | 對角線調整 `↖↘` | 3 | 0.50 秒 | 琥珀 `↖↘` 雙向箭頭伸縮 + 歪頭貓 | 箭頭中心 |
| `SizeNESW.ani` | 對角線調整 `↗↙` | 3 | 0.50 秒 | 琥珀 `↗↙` 雙向箭頭伸縮 + 吐舌貓 | 箭頭中心 |
| `SizeAll.ani` | 移動 | 2 | 0.40 秒 | 天藍四向箭頭微縮放 + 大眼貓 | 箭頭中心 |
| `UpArrow.ani` | 替代選取 | 2 | 0.47 秒 | 向上箭頭 + 驚訝／微笑切換與閃星 | 上箭頭尖端 |

---

## 專案結構

```text
.
├── fisheye_foldcat_collage_9x16_cartoon.jpg   # 原始摺耳貓表情素材圖
├── FoldCat_HiRes_Cursors/                     # 15 款 .ani 游標、預覽圖與腳本安裝檔
│   ├── *.ani
│   ├── preview.gif                            # 即時速度動態預覽圖
│   ├── preview.png                            # 深／淺背景與熱點靜態預覽圖
│   ├── Setup.inf                              # UTF-16LE Unicode INF 安裝檔
│   ├── 安裝游標.ps1                           # 免管理員一鍵安裝腳本
│   ├── 還原預設游標.ps1                       # 一鍵還原 Windows 預設腳本
│   └── 使用說明.txt
└── foldcat_installer/                         # Rust 單檔 GUI 安裝器原始碼（零外部 crate）
    ├── Cargo.toml
    ├── build.rs                               # 呼叫 Windows SDK rc.exe 內嵌圖示與 manifest
    ├── assets/                                # app.ico、app.rc、app.manifest、預覽點陣素材
    └── src/main.rs
```

---

## 技術細節

- **為何採用單一 `128×128` 內嵌於 `.ani`？**  
  經 Windows `LoadCursorFromFileW` / `LoadImageW` 實測，雖然獨立 `.cur` 可包含多組解析度，但 `.ani` 容器內的每一幀只接受單一尺寸的 `CUR` 影像；因此本套游標採用 `128×128` 未壓縮 32-bit BGRA DIB + 1-bit AND 遮罩，在各種 DPI 與指標大小設定下都能正常載入並保持清晰。
- **白色貼紙外框 + 柔陰影 + 向量雙層描邊箭頭**：確保在深色模式與純白網頁背景上都能清楚辨識。
- **零外部相依 Rust GUI**：`foldcat_installer` 僅使用 Rust 標準函式庫與直接 Win32 FFI（`user32`、`gdi32`、`kernel32`、`advapi32`、`shell32`、`ole32`），Manifest 設定 `asInvoker` 與 `system` DPI aware，透過 `include_bytes!` 內嵌全部資源。

---

## 從原始碼建置 Rust 安裝器

需求：
- Rust（`x86_64-pc-windows-msvc`）
- Windows 10 / 11 SDK（提供 `rc.exe`）

```powershell
cd foldcat_installer
cargo build --release
# 輸出：target\release\FoldCat_Cursors.exe
```

---

## 版本資訊

### `v1.1.0`
- **超大貓頭重疊版排版**：讓箭頭與指示符號自然重疊於額頭／耳緣上，全部 15 款貓咪頭像大幅放大（`Arrow.ani` 由 `382 px` → `472 px`，佔 `512 px` 畫布約 92%，覆蓋率 `55.5%` → `69.8%`），在小尺寸與深／淺底色都更清楚醒目。
- 微調 `Wait.ani` 汗滴位置至額側，避免貼近邊緣。
- 更新 `preview.gif`（全影格 `palettegen` 保留紫色／粉紅／青綠／琥珀鮮豔色澤）、`preview.png` 與內嵌新版游標的 `FoldCat_Cursors.exe`（`1.1.0.0`）。

### `v1.0.0`
- 以 6 種摺耳貓表情製作 15 款 `128×128` 動態 `.ani` 游標，並放大貓咪頭像比例提升 `32px` / `64px` 辨識度。
- 新增 `preview.gif` 動態預覽與 `preview.png` 深淺底色對比預覽。
- 新增 Rust 零外部相依單檔安裝器 `FoldCat_Cursors.exe`（內建即時動畫預覽、安裝、還原、解壓縮、解除安裝與指標設定捷徑）。
