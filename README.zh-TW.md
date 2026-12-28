# 分屏助手 · Screen Splitter

[English](README.md) | [简体中文](README.zh-CN.md) | **繁體中文**

輕量級跨平台（Windows / Linux / macOS）桌面分割工具：常駐系統匣，將每個螢幕劃分為 2–16 個區域，並可將執行中的程式視窗**拖曳到任意分割區域，自動佔滿該區域**。

![分屏助手設定面板 · 深色主題](docs/screenshots/settings-zh-tw-dark.png)

![分屏助手設定面板 · 淺色主題](docs/screenshots/settings-zh-tw-light.png)

## 功能亮點

- **原生輕量**：以 Rust + Tauri v2 打造，單一獨立可執行檔 + 系統 WebView（Windows WebView2 / macOS WKWebView / Linux WebKitGTK），無 Electron、無背景服務程序。
- **靈活分割版面**：支援網格、縱向列、橫向行、主左、主右、主上、主下；分割數量 2–16 塊可調，主區域比例 20%–80% 可調；網格模式下分割數量無法平均分行時，可選擇「上多下少」或「上少下多」。
- **各螢幕獨立設定**：透過頂部螢幕標籤切換顯示器。每個螢幕獨立儲存分割方式、數量、比例、開啟狀態、顯示虛線與虛線顏色；預設選取主螢幕，首次啟動僅在主螢幕開啟分割。可使用「套用到全部螢幕」複製目前設定。
- **滑鼠穿透的虛線輔助線**：每個螢幕使用一個透明、無邊框、置頂且滑鼠穿透的覆蓋層，繪製帶編號的分割區域，不攔截桌面點擊；支援全域開關、各螢幕開關，以及每個螢幕獨立的虛線顏色。
- **拖曳視窗自動吸附**：在桌面上拖曳任意視窗到分割區域放手，視窗會以約 170ms 的 ease-out 動畫平滑滑入並佔滿該區域；以滑鼠指標位置優先判斷目標區域，超大視窗同樣能準確吸附。Windows 下依 DWM 可見邊框校正，吸附後可見區域與分割區域精確貼合。
- **系統匣常駐與圖示選單**：點選系統匣圖示或選單「開啟設定面板」顯示設定介面；關閉面板後自動隱藏至系統匣。系統匣選單所有選項皆附圖示，包含版本資訊、顯示分割虛線開關、主題與語言子選單（目前項目帶 `✓` 標記）以及結束。
- **內嵌設定面板**：左右雙欄版面，左側設定、右側即時預覽分割區域，支援載入動畫、深色/淺色主題、依螢幕選擇虛線顏色，以及简体中文、繁體中文、English、日本語、Español 五種介面語言。所有資源皆內嵌本機，不發起任何外部網路請求。
- **內建專案官網**：`docs/` 下為零建置靜態網站，支援五種語言與深淺主題，可用 `just website` 在本機預覽。

## 平台支援

| 平台 | 視窗移動 / 縮放 | 拖曳自動吸附 | 說明 |
| --- | --- | --- | --- |
| Windows 10 / 11 | ✅ Win32 `SetWindowPos` + DWM 可見邊框補償 | ✅ `SetWinEventHook` 監聽拖曳結束 + 指標定位 | 無需額外權限；高 DPI 感知；支援大視窗依指標吸附 |
| Linux（X11） | ✅ EWMH `_NET_MOVERESIZE_WINDOW` | ✅ 滑鼠輪詢 + 視窗位置變化偵測 | 需要支援 EWMH 的視窗管理員（GNOME、KDE、XFCE 等） |
| Linux（Wayland） | ❌ | ❌ | Wayland 不允許第三方程式移動其他應用程式視窗；應用程式會顯示降級提示，僅能管理 X11 / XWayland 視窗 |
| macOS 10.15+ | ✅ Accessibility API（`AXUIElement`） | ✅ 全域滑鼠事件 + `CGWindowList` | 首次使用需在「系統設定 → 隱私權與安全性 → 輔助使用」中授權本應用程式 |
| iOS / Android | ❌ | ❌ | 暫不支援：本專案為桌面系統匣應用程式，依賴桌面平台 API，儲存庫中尚無行動端專案 |

macOS 上設定面板會顯示「去授權」按鈕，並自動輪詢輔助功能授權狀態；授權後自動重新整理。

## 使用方式

1. 啟動 `screen-splitter`，首次執行會自動開啟設定面板。
2. 在頂部選擇螢幕標籤，設定分割方式、分割數量和（主區域版面下的）主區域比例；修改會即時生效，並依螢幕獨立儲存。
3. 在桌面上把任意視窗拖曳到某個分割區域放手，視窗會自動吸附到滑鼠指標所在區域並填滿。
4. 可透過頂部「螢幕顯示分割虛線」、目前螢幕的「顯示虛線」或系統匣選單「在螢幕上顯示分割虛線」顯示/隱藏虛線覆蓋層；在面板中為目前螢幕選擇虛線顏色即可分別生效。
5. 關閉面板後程式繼續常駐系統匣：點選系統匣圖示或選擇「開啟設定面板」可再次開啟，選擇「結束」可完全結束程式。

若只需要顯示分割虛線、不需要拖曳吸附，可在設定面板中關閉「拖曳視窗自動吸附」。

### 設定檔位置

- Windows：`%AppData%\screen-splitter\config.json`
- Linux：`$XDG_CONFIG_HOME/screen-splitter/config.json`（預設 `~/.config/screen-splitter/config.json`）
- macOS：`~/Library/Application Support/screen-splitter/config.json`

設定為 JSON 檔案，可手動編輯；版面覆寫、虛線顏色與開啟狀態依顯示器 ID 儲存，寫入過程為原子操作。

## 建置與開發

需要 Rust 1.77+（stable）、Cargo 和 [`just`](https://github.com/casey/just)。Linux 建置還需要 WebKitGTK 等系統相依套件（Debian / Ubuntu）：

```sh
sudo apt-get install -y libwebkit2gtk-4.1-dev libgtk-3-dev libsoup-3.0-dev \
  libayatana-appindicator3-dev librsvg2-dev patchelf libxdo-dev
```

常用任務：

```sh
just                       # 查看所有任務
just version-info          # 印出將寫入執行檔的版本號與目標平台
just run                   # 從原始碼執行（debug profile）
just dev                   # 開發模式：RUST_LOG=debug 從原始碼執行
just test                  # cargo test --workspace
just lint                  # cargo fmt --check + cargo clippy -D warnings
just fmt                   # 格式化全部 Rust 原始碼
just build                 # 為目前平台建置獨立發佈執行檔 -> dist/
just release               # 清理 dist/ 並建置帶版本號戳的發佈執行檔
just build-target windows amd64   # 指定平台檢查（僅支援本機原生建置）
just build-all             # 僅建置目前主機（桌面端需在各目標系統分別建置）
just bundle                # 使用 Tauri CLI 打包安裝檔（.msi/.dmg/.deb/.AppImage）
just clean                 # 清理 dist/
just distclean             # 清理 dist/ 與 Cargo target/
just icons                 # 重新產生應用程式圖示與系統匣圖示（需要 Python + Pillow）
just website               # 本機預覽 docs/ 官網（預設 http://127.0.0.1:4173）
just website 8080          # 指定連接埠預覽 docs/ 官網
just VERSION=1.2.3 release # 自訂寫入執行檔的版本號
```

說明：

- Tauri 桌面應用程式不支援跨作業系統編譯：Windows、Linux、macOS 產物必須分別在對應系統上建置；GitHub Actions 發佈工作流程使用原生 runner 矩陣涵蓋六個目標平台。
- `just release` 透過 `SCREEN_SPLITTER_VERSION` 在建置時注入版本號；版本由 `git describe --tags` 推導（`justfile` 中 fallback 為 `1.1.0`），也可用 `VERSION=...` 覆寫。
- macOS 視窗控制使用 Objective-C 橋接（`crates/core/native/darwin.m`），由 `build.rs` 透過 `cc` 編譯，需要 Xcode 命令列工具。
- `just bundle` 呼叫 `npx tauri build`；發佈工作流程上傳的是獨立可執行檔壓縮包（`.zip` / `.tar.gz`）到 GitHub Release。
- `just website` 執行 `scripts/preview_docs.py` 並開啟 `http://127.0.0.1:4173`；使用 `NO_BROWSER=1 just website` 可僅啟動服務而不開啟瀏覽器。

### 下載與發佈

Windows（amd64 / arm64）、Linux（amd64 / arm64）和 macOS（amd64 / arm64）的預先編譯套件發佈於 [GitHub Releases](https://github.com/freewu/screen-splitter/releases)。推送 `vX.Y.Z` 標籤會觸發 `.github/workflows/release.yml`：執行 lint / 測試，建置全部桌面目標並上傳產物到對應 Release。

## 專案結構

```text
Cargo.toml                     Rust workspace（crates/core + src-tauri）
crates/core/                   與 UI 無關的核心函式庫（含單元測試）
  src/model.rs                 共用資料結構（Rect / Layout / Monitor / WindowInfo / State）
  src/layout.rs                分割演算法（網格/列/行/主區域 + 比例）
  src/config.rs                JSON 設定讀寫（原子寫入）與正規化
  src/app.rs                   狀態彙整、套用到全部螢幕、拖曳吸附邏輯
  src/platform/                平台原生視窗管理後端（Backend trait）
    windows.rs                 Win32：顯示器/視窗列舉、圖示擷取、SetWindowPos、SetWinEventHook
    linux.rs                   X11：RandR + EWMH 視窗列舉/移動/圖示、指標輪詢
    macos.rs                   macOS：Accessibility API（AXUIElement）+ Cocoa/CGWindowList
  native/darwin.m              Objective-C 橋接實作
src-tauri/                     Tauri v2 桌面外殼
  src/lib.rs                   系統匣、單一實例、視窗隱藏/顯示與 IPC command
  src/guides.rs                透明無邊框、滑鼠穿透的分割虛線覆蓋層（每顯示器一個）
  tauri.conf.json              視窗、打包與安全設定
  capabilities/                Tauri 權限能力（主視窗 + guide-* 覆蓋層）
  icons/                       應用程式圖示（ico/icns/png）
  icons/tray/                  系統匣選單項目圖示（32x32 PNG）
ui/                            內嵌靜態設定面板（index.html / app.js / style.css）
docs/                          零建置多語言官網 + screenshots/ 截圖
scripts/gen_icons.py           應用程式與系統匣圖示產生腳本（Python + Pillow）
scripts/preview_docs.py        docs/ 本機靜態預覽服務
.github/workflows/release.yml  發佈矩陣與 GitHub Release 上傳
justfile                       任務管理
```

## 安全設計

- 設定面板透過 Tauri IPC（`invoke`）呼叫受控 command 與 Rust 核心通訊，不再監聽本機 HTTP 連接埠，也不對外暴露權杖介面。
- 前端資源全部內嵌本機，無 CDN、無外部網路請求；`tauri.conf.json` 未啟用遠端 URL 載入。
- 平台原生呼叫集中在 `crates/core/src/platform/`，版面、設定與吸附邏輯與平台解耦並具備單元測試。

## 授權

MIT © 2026 bluefrog
