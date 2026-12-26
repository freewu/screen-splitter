(function () {
  "use strict";

  var I18N = {
    "zh-CN": {
      docTitle: "分屏助手 · Screen Splitter — 拖到哪，窗口就铺满哪",
      metaDescription: "分屏助手（Screen Splitter）是一款轻量的跨平台桌面分屏工具：拖动窗口到分屏区域松手，窗口自动铺满该区域。支持 Windows / Linux / macOS，Rust + Tauri v2 构建。",
      skipLink: "跳到主要内容",
      brandName: "分屏助手",
      brandSub: "Screen Splitter",
      navLabel: "主导航",
      navFeatures: "特性",
      navUsage: "使用方式",
      navPlatforms: "平台支持",
      navBuild: "获取与构建",
      navRepo: "GitHub",
      languageLabel: "界面语言",
      themeToLight: "切换到浅色",
      themeToDark: "切换到深色",
      heroBadge: "Rust + Tauri v2 · 原生桌面应用",
      heroTitleHtml: "拖到哪，<br><em>窗口就铺满哪。</em>",
      heroLead: "分屏助手是一款轻量的跨平台桌面分屏工具：把正在运行的窗口拖到任意分屏区域，松手即自动铺满该区域，无需快捷键，也无需在面板里挑选程序。",
      ctaBuild: "查看构建方式",
      ctaRepo: "GitHub 仓库",
      statZones: "可调分屏数量",
      statLayouts: "种分屏布局",
      statLangs: "种界面语言",
      statSize: "个原生可执行文件",
      mockAria: "设置面板示意：分屏方式、开关与实时预览",
      mockApp: "分屏助手",
      mockPrimary: "主屏",
      mockScreen1: "屏幕 1 · 主屏",
      mockScreen2: "屏幕 2 · 2560×1440",
      mockLayout: "分屏方式",
      mockGrid: "网格",
      mockCols: "纵向列",
      mockRows: "横向行",
      mockCount: "分屏数量",
      mockRatio: "主区域比例",
      mockColor: "虚线颜色",
      mockEnable: "开启分屏",
      mockGuides: "显示虚线",
      mockApply: "应用到全部屏幕",
      mockPreview: "实时预览",
      featuresEyebrow: "核心特性",
      featuresTitle: "为桌面分屏而生",
      featuresLead: "原生、轻量、直观：把窗口拖到想放的位置，剩下的交给分屏助手。",
      f1Title: "拖动即吸附",
      f1Desc: "在桌面直接拖动任意窗口，松手后自动吸附到鼠标指针所在的分屏区域，大窗口超出屏幕也能准确判断。",
      f2Title: "7 种分屏布局",
      f2Desc: "网格、纵向列、横向行、主左、主右、主上、主下，2–16 块可调，主区域比例 20%–80% 自由设置。",
      f3Title: "透明虚线辅助线",
      f3Desc: "每块屏幕都有独立的透明置顶覆盖层，用虚线标出分屏区域，鼠标点击完全穿透，不打断任何操作。",
      f4Title: "按屏幕独立配置",
      f4Desc: "顶部屏幕标签快速切换，每块屏幕独立保存分屏方式、数量、比例、开关状态，默认仅主屏开启分屏。",
      f5Title: "按屏幕设置虚线颜色",
      f5Desc: "每块屏幕都可以单独选择虚线颜色，预览与桌面覆盖层实时同步，屏幕标签上的色点一眼区分。",
      f6Title: "五种语言与深浅主题",
      f6Desc: "支持简体中文、繁體中文、English、日本語、Español，内置深色 / 浅色主题，一键切换并持久保存。",
      f7Title: "精确铺满，无缝隙",
      f7Desc: "Windows 下结合 DWM 可见边框补偿，吸附后窗口可见区域与分屏区域完全贴合，并带有平滑滑入动效。",
      f8Title: "托盘常驻，极低占用",
      f8Desc: "常驻系统托盘，关闭面板只隐藏不退出；单一原生可执行文件，无需 Electron，也没有后台服务进程。",
      stepsEyebrow: "使用方式",
      stepsTitle: "三步完成窗口分屏",
      step1Title: "打开设置面板",
      step1Desc: "启动后在托盘常驻，点击托盘图标或菜单即可打开设置面板；首次启动会自动弹出。",
      step2Title: "选择屏幕与布局",
      step2Desc: "在顶部选择屏幕，设置分屏方式、数量与比例，也可以单独设置该屏幕的虚线颜色与开关。",
      step3Title: "拖动窗口松手",
      step3Desc: "在桌面上把任意窗口拖到目标分屏区域松手，窗口会平滑吸附并铺满该区域。",
      platformsEyebrow: "平台支持",
      platformsTitle: "跨平台原生体验",
      platformsLead: "同一套核心逻辑，针对每个桌面系统提供原生窗口管理能力。",
      platformWinBadge: "完整支持",
      platformWinDesc: "Win32 原生窗口移动 + DWM 可见边框补偿，无需额外权限，高 DPI 感知，拖动结束事件精确检测。",
      platformLinuxBadge: "X11 完整支持",
      platformLinuxDesc: "X11 下通过 EWMH 移动窗口并轮询指针与窗口位置完成吸附；Wayland 受系统限制，仅显示不支持提示。",
      platformMacBadge: "需辅助功能权限",
      platformMacDesc: "基于 Accessibility API 移动窗口，全局鼠标事件配合窗口列表检测拖动；首次使用需在系统设置中授权。",
      buildEyebrow: "获取与构建",
      buildTitle: "一条命令，开始使用",
      buildLead: "使用 Rust 工具链与 just 即可从源码运行、构建独立可执行文件或打包安装包。",
      cmdRun: "# 从源码运行",
      cmdBuild: "# 构建当前平台独立可执行文件",
      cmdRelease: "# 生成带版本号的发布文件到 dist/",
      cmdBundle: "# 生成 Tauri 安装包",
      cmdWebsite: "# 本地预览本官网",
      buildCardTitle: "从源码到发布",
      buildCardDesc: "Windows / Linux / macOS 三个桌面平台均使用同一套 Rust 核心代码，在对应系统上原生构建即可。",
      releaseTitle: "自动发布",
      releaseNote: "推送 v* 标签会触发 GitHub Actions，自动构建 Windows、Linux、macOS 产物并创建 Release。",
      configTitle: "配置文件",
      configNote: "配置以 JSON 保存于各平台的用户配置目录；布局与开关按显示器 ID 独立保存，也可手动编辑。",
      releasesBtn: "查看 GitHub Releases",
      footerText: "用 Rust 与 Tauri v2 构建的轻量级桌面分屏工具。",
      footerLicense: "MIT License"
    },
    "zh-TW": {
      docTitle: "分屏助手 · Screen Splitter — 拖到哪，視窗就填滿哪",
      metaDescription: "分屏助手（Screen Splitter）是一款輕量的跨平台桌面分屏工具：將視窗拖曳到分屏區域後放開，視窗會自動填滿該區域。支援 Windows / Linux / macOS，以 Rust + Tauri v2 打造。",
      skipLink: "跳到主要內容",
      brandName: "分屏助手",
      brandSub: "Screen Splitter",
      navLabel: "主導覽",
      navFeatures: "特色",
      navUsage: "使用方式",
      navPlatforms: "平台支援",
      navBuild: "取得與建置",
      navRepo: "GitHub",
      languageLabel: "介面語言",
      themeToLight: "切換到淺色",
      themeToDark: "切換到深色",
      heroBadge: "Rust + Tauri v2 · 原生桌面應用程式",
      heroTitleHtml: "拖到哪，<br><em>視窗就填滿哪。</em>",
      heroLead: "分屏助手是一款輕量的跨平台桌面分屏工具：把執行中的視窗拖到任意分屏區域，放開即自動填滿該區域，不需快捷鍵，也不需在面板裡挑選程式。",
      ctaBuild: "查看建置方式",
      ctaRepo: "GitHub 儲存庫",
      statZones: "可調分屏數量",
      statLayouts: "種分屏版面",
      statLangs: "種介面語言",
      statSize: "個原生執行檔",
      mockAria: "設定面板示意：分屏方式、開關與即時預覽",
      mockApp: "分屏助手",
      mockPrimary: "主螢幕",
      mockScreen1: "螢幕 1 · 主螢幕",
      mockScreen2: "螢幕 2 · 2560×1440",
      mockLayout: "分屏方式",
      mockGrid: "網格",
      mockCols: "縱向欄",
      mockRows: "橫向列",
      mockCount: "分屏數量",
      mockRatio: "主區域比例",
      mockColor: "虛線色彩",
      mockEnable: "開啟分屏",
      mockGuides: "顯示虛線",
      mockApply: "套用到全部螢幕",
      mockPreview: "即時預覽",
      featuresEyebrow: "核心特色",
      featuresTitle: "為桌面分屏而生",
      featuresLead: "原生、輕量、直覺：把視窗拖到想放的位置，其餘交給分屏助手。",
      f1Title: "拖曳即吸附",
      f1Desc: "在桌面直接拖曳任意視窗，放開後自動吸附到滑鼠指標所在的分屏區域，大視窗超出螢幕也能準確判斷。",
      f2Title: "7 種分屏版面",
      f2Desc: "網格、縱向欄、橫向列、主左、主右、主上、主下，2–16 塊可調，主區域比例 20%–80% 自由設定。",
      f3Title: "透明虛線輔助線",
      f3Desc: "每塊螢幕都有獨立的透明置頂覆蓋層，用虛線標出分屏區域，滑鼠點擊完全穿透，不打斷任何操作。",
      f4Title: "依螢幕獨立設定",
      f4Desc: "頂部螢幕標籤快速切換，每塊螢幕獨立儲存分屏方式、數量、比例、開關狀態，預設僅主螢幕開啟分屏。",
      f5Title: "依螢幕設定虛線色彩",
      f5Desc: "每塊螢幕都可以單獨選擇虛線色彩，預覽與桌面覆蓋層即時同步，螢幕標籤上的色點一眼區分。",
      f6Title: "五種語言與深淺主題",
      f6Desc: "支援简体中文、繁體中文、English、日本語、Español，內建深色 / 淺色主題，一鍵切換並持久儲存。",
      f7Title: "精確填滿，無縫隙",
      f7Desc: "Windows 下結合 DWM 可見邊框補償，吸附後視窗可見區域與分屏區域完全貼合，並帶有平滑滑入動效。",
      f8Title: "常駐系統匣，極低佔用",
      f8Desc: "常駐系統匣，關閉面板只隱藏不結束；單一原生執行檔，無需 Electron，也沒有背景服務程序。",
      stepsEyebrow: "使用方式",
      stepsTitle: "三步完成視窗分屏",
      step1Title: "開啟設定面板",
      step1Desc: "啟動後常駐系統匣，點擊匣圖示或選單即可開啟設定面板；首次啟動會自動彈出。",
      step2Title: "選擇螢幕與版面",
      step2Desc: "在頂部選擇螢幕，設定分屏方式、數量與比例，也可以單獨設定該螢幕的虛線色彩與開關。",
      step3Title: "拖曳視窗後放開",
      step3Desc: "在桌面上把任意視窗拖到目標分屏區域後放開，視窗會平滑吸附並填滿該區域。",
      platformsEyebrow: "平台支援",
      platformsTitle: "跨平台原生體驗",
      platformsLead: "同一套核心邏輯，針對每個桌面系統提供原生視窗管理能力。",
      platformWinBadge: "完整支援",
      platformWinDesc: "Win32 原生視窗移動 + DWM 可見邊框補償，無需額外權限，高 DPI 感知，拖曳結束事件精確偵測。",
      platformLinuxBadge: "X11 完整支援",
      platformLinuxDesc: "X11 下透過 EWMH 移動視窗並輪詢指標與視窗位置完成吸附；Wayland 受系統限制，僅顯示不支援提示。",
      platformMacBadge: "需輔助使用權限",
      platformMacDesc: "基於 Accessibility API 移動視窗，全域滑鼠事件搭配視窗清單偵測拖曳；首次使用需在系統設定中授權。",
      buildEyebrow: "取得與建置",
      buildTitle: "一條指令，開始使用",
      buildLead: "使用 Rust 工具鏈與 just 即可從原始碼執行、建置獨立執行檔或打包安裝程式。",
      cmdRun: "# 從原始碼執行",
      cmdBuild: "# 建置目前平台獨立執行檔",
      cmdRelease: "# 產生命名版本號的發佈檔案到 dist/",
      cmdBundle: "# 產生 Tauri 安裝程式",
      cmdWebsite: "# 本機預覽本官網",
      buildCardTitle: "從原始碼到發佈",
      buildCardDesc: "Windows / Linux / macOS 三個桌面平台皆使用同一套 Rust 核心程式碼，在對應系統上原生建置即可。",
      releaseTitle: "自動發佈",
      releaseNote: "推送 v* 標籤會觸發 GitHub Actions，自動建置 Windows、Linux、macOS 產物並建立 Release。",
      configTitle: "設定檔",
      configNote: "設定以 JSON 儲存於各平台的使用者設定目錄；版面與開關依顯示器 ID 獨立儲存，也可手動編輯。",
      releasesBtn: "查看 GitHub Releases",
      footerText: "以 Rust 與 Tauri v2 打造的輕量級桌面分屏工具。",
      footerLicense: "MIT License"
    },
    "en": {
      docTitle: "Screen Splitter — Drag it there, fill that zone",
      metaDescription: "Screen Splitter is a lightweight cross-platform desktop tiling tool: drag any window to a split zone and release to snap and fill it. Available for Windows, Linux and macOS, built with Rust + Tauri v2.",
      skipLink: "Skip to main content",
      brandName: "Screen Splitter",
      brandSub: "Desktop Tiling",
      navLabel: "Main navigation",
      navFeatures: "Features",
      navUsage: "How it works",
      navPlatforms: "Platforms",
      navBuild: "Build",
      navRepo: "GitHub",
      languageLabel: "Interface language",
      themeToLight: "Switch to light mode",
      themeToDark: "Switch to dark mode",
      heroBadge: "Rust + Tauri v2 · Native desktop app",
      heroTitleHtml: "Drag it there.<br><em>It fills the zone.</em>",
      heroLead: "Screen Splitter is a lightweight cross-platform desktop tiling tool. Drag any running window into a split zone and release — it snaps to and fills that zone, with no shortcuts and no picking apps from a panel.",
      ctaBuild: "See how to build",
      ctaRepo: "GitHub repository",
      statZones: "adjustable zones",
      statLayouts: "split layouts",
      statLangs: "interface languages",
      statSize: "native executable",
      mockAria: "Settings panel preview: layout controls, switches and live preview",
      mockApp: "Screen Splitter",
      mockPrimary: "Primary",
      mockScreen1: "Display 1 · Primary",
      mockScreen2: "Display 2 · 2560×1440",
      mockLayout: "Split mode",
      mockGrid: "Grid",
      mockCols: "Columns",
      mockRows: "Rows",
      mockCount: "Zone count",
      mockRatio: "Main zone ratio",
      mockColor: "Guide color",
      mockEnable: "Enable splitting",
      mockGuides: "Show guides",
      mockApply: "Apply to all displays",
      mockPreview: "Live preview",
      featuresEyebrow: "Features",
      featuresTitle: "Built for desktop tiling",
      featuresLead: "Native, lightweight and direct: drag a window where you want it and let Screen Splitter handle the rest.",
      f1Title: "Drag to snap",
      f1Desc: "Drag any window across the desktop and release to snap it into the zone under your pointer — even oversized windows are placed accurately.",
      f2Title: "7 split layouts",
      f2Desc: "Grid, columns, rows, main-left, main-right, main-top and main-bottom, with 2–16 zones and a 20%–80% main ratio.",
      f3Title: "Transparent dashed guides",
      f3Desc: "Every display gets its own click-through, always-on-top overlay that outlines the split zones with dashed lines, never blocking input.",
      f4Title: "Per-display settings",
      f4Desc: "Switch displays with the top tabs. Each display keeps its own layout, count, ratio and toggles, with splitting enabled only on the primary display by default.",
      f5Title: "Per-display guide color",
      f5Desc: "Pick a separate dashed-guide color for each display. The preview and desktop overlay update instantly, and a color dot marks each display tab.",
      f6Title: "5 languages, dark & light themes",
      f6Desc: "Available in 简体中文, 繁體中文, English, 日本語 and Español, with built-in dark and light themes that switch in one click and persist.",
      f7Title: "Exact fit, no gaps",
      f7Desc: "On Windows, DWM visible-frame compensation makes the snapped window align exactly with the zone, plus a smooth glide animation.",
      f8Title: "Quiet tray app, tiny footprint",
      f8Desc: "Lives in the system tray; closing the panel only hides it. A single native executable with no Electron and no background server.",
      stepsEyebrow: "How it works",
      stepsTitle: "Tile a window in three steps",
      step1Title: "Open the settings panel",
      step1Desc: "The app starts in the system tray. Click the tray icon or menu to open settings; it also opens automatically on first launch.",
      step2Title: "Pick a display and layout",
      step2Desc: "Choose a display in the top tabs, then set the split mode, count and ratio — or customize that display's guide color and switches.",
      step3Title: "Drag, release, done",
      step3Desc: "Drag any window to the target zone on the desktop and release. It glides into place and fills the zone.",
      platformsEyebrow: "Platform support",
      platformsTitle: "Native across desktop platforms",
      platformsLead: "One core with native window management for every desktop OS.",
      platformWinBadge: "Fully supported",
      platformWinDesc: "Native Win32 window moves with DWM visible-frame compensation. No extra permissions, high-DPI aware and event-driven drag-end detection.",
      platformLinuxBadge: "Full X11 support",
      platformLinuxDesc: "Moves windows via EWMH on X11 and polls the pointer and window bounds to snap. Wayland is restricted, so the app shows a clear notice.",
      platformMacBadge: "Accessibility permission needed",
      platformMacDesc: "Moves windows through the Accessibility API and detects drags with global mouse events plus the window list. Grant access on first use.",
      buildEyebrow: "Get & build",
      buildTitle: "One command to get started",
      buildLead: "Use the Rust toolchain and just to run from source, build a standalone executable or package installers.",
      cmdRun: "# run from source",
      cmdBuild: "# build a standalone executable for this OS",
      cmdRelease: "# create a versioned release binary in dist/",
      cmdBundle: "# build Tauri installers",
      cmdWebsite: "# preview this website locally",
      buildCardTitle: "From source to release",
      buildCardDesc: "Windows, Linux and macOS share the same Rust core; build natively on each target OS.",
      releaseTitle: "Automated releases",
      releaseNote: "Pushing a v* tag triggers GitHub Actions to build Windows, Linux and macOS artifacts and create a Release.",
      configTitle: "Configuration",
      configNote: "Settings are stored as JSON in each platform's user config directory. Layouts and switches are saved per display ID and can be edited manually.",
      releasesBtn: "View GitHub Releases",
      footerText: "A lightweight desktop tiling tool built with Rust and Tauri v2.",
      footerLicense: "MIT License"
    },
    "ja": {
      docTitle: "画面分割ツール · Screen Splitter — ドロップした場所に、ウィンドウが収まる",
      metaDescription: "Screen Splitter は軽量なクロスプラットフォームのデスクトップ画面分割ツールです。ウィンドウを分割エリアへドラッグして離すだけで自動的に吸着し、領域いっぱいに広がります。Windows / Linux / macOS 対応、Rust + Tauri v2 製。",
      skipLink: "メインコンテンツへスキップ",
      brandName: "画面分割ツール",
      brandSub: "Screen Splitter",
      navLabel: "メインナビゲーション",
      navFeatures: "機能",
      navUsage: "使い方",
      navPlatforms: "対応プラットフォーム",
      navBuild: "入手とビルド",
      navRepo: "GitHub",
      languageLabel: "表示言語",
      themeToLight: "ライトモードに切り替え",
      themeToDark: "ダークモードに切り替え",
      heroBadge: "Rust + Tauri v2 · ネイティブデスクトップアプリ",
      heroTitleHtml: "ドロップした場所へ、<br><em>ウィンドウがピタッと収まる。</em>",
      heroLead: "Screen Splitter（画面分割ツール）は軽量なクロスプラットフォームのデスクトップ分割ツールです。実行中のウィンドウを分割エリアまでドラッグして離すと、その領域に自動で吸着して画面いっぱいに広がります。ショートカットもアプリ選択も不要です。",
      ctaBuild: "ビルド方法を見る",
      ctaRepo: "GitHub リポジトリ",
      statZones: "調整可能な分割数",
      statLayouts: "種類のレイアウト",
      statLangs: "対応言語",
      statSize: "個のネイティブ実行ファイル",
      mockAria: "設定パネルのイメージ：分割方式、スイッチ、リアルタイムプレビュー",
      mockApp: "画面分割ツール",
      mockPrimary: "プライマリ",
      mockScreen1: "画面 1 · プライマリ",
      mockScreen2: "画面 2 · 2560×1440",
      mockLayout: "分割方式",
      mockGrid: "グリッド",
      mockCols: "縦分割",
      mockRows: "横分割",
      mockCount: "分割数",
      mockRatio: "メイン領域の比率",
      mockColor: "ガイド色",
      mockEnable: "分割を有効化",
      mockGuides: "ガイドを表示",
      mockApply: "すべての画面に適用",
      mockPreview: "リアルタイムプレビュー",
      featuresEyebrow: "主な機能",
      featuresTitle: "デスクトップ分割のために",
      featuresLead: "ネイティブで軽量、直感的。ウィンドウを置きたい場所へドラッグすれば、あとは Screen Splitter にお任せ。",
      f1Title: "ドラッグだけで吸着",
      f1Desc: "デスクトップ上の任意のウィンドウをドラッグして離すと、ポインター直下の分割エリアへ自動で吸着。画面より大きいウィンドウも正確に判定します。",
      f2Title: "7 種類のレイアウト",
      f2Desc: "グリッド、縦分割、横分割、メイン左・右・上・下の 7 種類。2〜16 分割、メイン領域の比率は 20%〜80% で自由に設定できます。",
      f3Title: "透過の破線ガイド",
      f3Desc: "画面ごとに独立した最前面の透過オーバーレイが破線で分割エリアを表示。クリックは完全に透過し、操作を邪魔しません。",
      f4Title: "画面ごとの個別設定",
      f4Desc: "上部の画面タブで素早く切り替え。分割方式、数、比率、スイッチを画面ごとに保存し、既定ではプライマリ画面のみ分割を有効にします。",
      f5Title: "画面ごとのガイド色",
      f5Desc: "画面ごとに破線ガイドの色を個別に選択可能。プレビューとデスクトップのオーバーレイが即時に同期し、タブの色ドットで見分けられます。",
      f6Title: "5 言語とダーク / ライトテーマ",
      f6Desc: "简体中文、繁體中文、English、日本語、Español に対応。ダーク / ライトテーマを内蔵し、ワンクリックで切り替えて保存します。",
      f7Title: "隙間なく正確にフィット",
      f7Desc: "Windows では DWM の可視フレーム補正により、吸着後のウィンドウと領域がぴったり一致。滑らかなスライドアニメーション付きです。",
      f8Title: "トレイ常駐で軽量",
      f8Desc: "システムトレイに常駐し、パネルを閉じても終了しません。単一のネイティブ実行ファイルで、Electron もバックグラウンドサーバーも不要です。",
      stepsEyebrow: "使い方",
      stepsTitle: "3 ステップでウィンドウを分割",
      step1Title: "設定パネルを開く",
      step1Desc: "起動後はシステムトレイに常駐。トレイアイコンまたはメニューから設定パネルを開けます。初回起動時は自動で表示されます。",
      step2Title: "画面とレイアウトを選ぶ",
      step2Desc: "上部で画面を選び、分割方式・数・比率を設定。その画面専用のガイド色やスイッチも変更できます。",
      step3Title: "ウィンドウをドラッグして離す",
      step3Desc: "デスクトップ上の任意のウィンドウを対象の分割エリアへドラッグして離すと、滑らかに吸着して領域いっぱいに広がります。",
      platformsEyebrow: "対応プラットフォーム",
      platformsTitle: "クロスプラットフォームでネイティブ体験",
      platformsLead: "共通のコアロジックに、各デスクトップ OS 向けのネイティブなウィンドウ管理を実装しています。",
      platformWinBadge: "完全対応",
      platformWinDesc: "Win32 によるネイティブなウィンドウ移動と DWM 可視フレーム補正。追加の権限は不要で、高 DPI 対応、ドラッグ終了イベントを正確に検出します。",
      platformLinuxBadge: "X11 完全対応",
      platformLinuxDesc: "X11 では EWMH でウィンドウを移動し、ポインターとウィンドウ位置をポーリングして吸着。Wayland は制限があるため非対応の案内を表示します。",
      platformMacBadge: "アクセシビリティ権限が必要",
      platformMacDesc: "Accessibility API でウィンドウを移動し、グローバルマウスイベントとウィンドウ一覧でドラッグを検出。初回利用時はシステム設定で許可してください。",
      buildEyebrow: "入手とビルド",
      buildTitle: "コマンド 1 つで始められる",
      buildLead: "Rust ツールチェーンと just を使って、ソースから実行、単体実行ファイルのビルド、インストーラーの作成ができます。",
      cmdRun: "# ソースから実行",
      cmdBuild: "# この OS 用の単体実行ファイルをビルド",
      cmdRelease: "# バージョン付きリリースファイルを dist/ に生成",
      cmdBundle: "# Tauri インストーラーを生成",
      cmdWebsite: "# この公式サイトをローカルでプレビュー",
      buildCardTitle: "ソースからリリースまで",
      buildCardDesc: "Windows / Linux / macOS は共通の Rust コアを使用。各対象 OS 上でネイティブにビルドします。",
      releaseTitle: "自動リリース",
      releaseNote: "v* タグをプッシュすると GitHub Actions が起動し、Windows・Linux・macOS の成果物を自動ビルドして Release を作成します。",
      configTitle: "設定ファイル",
      configNote: "設定は各プラットフォームのユーザー設定ディレクトリに JSON で保存されます。レイアウトとスイッチはディスプレイ ID ごとに独立保存され、手動編集も可能です。",
      releasesBtn: "GitHub Releases を見る",
      footerText: "Rust と Tauri v2 で作られた軽量なデスクトップ画面分割ツール。",
      footerLicense: "MIT ライセンス"
    },
    "es": {
      docTitle: "Screen Splitter — Arrástralo ahí y llena la zona",
      metaDescription: "Screen Splitter es una herramienta ligera y multiplataforma para dividir el escritorio: arrastra cualquier ventana a una zona y suéltala para que se ajuste y la llene. Disponible para Windows, Linux y macOS, creada con Rust + Tauri v2.",
      skipLink: "Saltar al contenido principal",
      brandName: "Screen Splitter",
      brandSub: "División de escritorio",
      navLabel: "Navegación principal",
      navFeatures: "Funciones",
      navUsage: "Cómo funciona",
      navPlatforms: "Plataformas",
      navBuild: "Obtener y compilar",
      navRepo: "GitHub",
      languageLabel: "Idioma de la interfaz",
      themeToLight: "Cambiar a modo claro",
      themeToDark: "Cambiar a modo oscuro",
      heroBadge: "Rust + Tauri v2 · Aplicación de escritorio nativa",
      heroTitleHtml: "Arrástralo ahí.<br><em>La ventana llena la zona.</em>",
      heroLead: "Screen Splitter es una herramienta ligera y multiplataforma para dividir el escritorio. Arrastra cualquier ventana en ejecución a una zona y suéltala: se ajusta automáticamente y llena esa zona, sin atajos ni tener que elegir programas en un panel.",
      ctaBuild: "Ver cómo compilar",
      ctaRepo: "Repositorio de GitHub",
      statZones: "zonas ajustables",
      statLayouts: "diseños de división",
      statLangs: "idiomas de interfaz",
      statSize: "ejecutable nativo",
      mockAria: "Vista del panel de ajustes: modos de división, interruptores y vista previa en vivo",
      mockApp: "Screen Splitter",
      mockPrimary: "Principal",
      mockScreen1: "Pantalla 1 · Principal",
      mockScreen2: "Pantalla 2 · 2560×1440",
      mockLayout: "Modo de división",
      mockGrid: "Cuadrícula",
      mockCols: "Columnas",
      mockRows: "Filas",
      mockCount: "Número de zonas",
      mockRatio: "Proporción de zona principal",
      mockColor: "Color de guía",
      mockEnable: "Activar división",
      mockGuides: "Mostrar guías",
      mockApply: "Aplicar a todas las pantallas",
      mockPreview: "Vista previa",
      featuresEyebrow: "Funciones",
      featuresTitle: "Hecho para dividir el escritorio",
      featuresLead: "Nativo, ligero y directo: arrastra una ventana donde quieras y deja el resto a Screen Splitter.",
      f1Title: "Arrastra y se ajusta",
      f1Desc: "Arrastra cualquier ventana por el escritorio y suéltala para ajustarla a la zona bajo el puntero, incluso si la ventana es más grande que la pantalla.",
      f2Title: "7 diseños de división",
      f2Desc: "Cuadrícula, columnas, filas, principal izquierda, derecha, arriba y abajo, con 2–16 zonas y una proporción principal de 20 %–80 %.",
      f3Title: "Guías discontinuas transparentes",
      f3Desc: "Cada pantalla tiene su propia capa superpuesta transparente y siempre visible que marca las zonas con líneas discontinuas sin bloquear clics ni interrumpir.",
      f4Title: "Ajustes por pantalla",
      f4Desc: "Cambia de pantalla con las pestañas superiores. Cada una guarda su diseño, cantidad, proporción e interruptores; de forma predeterminada solo la principal tiene la división activada.",
      f5Title: "Color de guía por pantalla",
      f5Desc: "Elige un color distinto para las líneas discontinuas de cada pantalla. La vista previa y la superposición se sincronizan al instante y un punto de color identifica cada pestaña.",
      f6Title: "5 idiomas y temas claro/oscuro",
      f6Desc: "Disponible en 简体中文, 繁體中文, English, 日本語 y Español, con temas oscuro y claro integrados que se cambian con un clic y se guardan.",
      f7Title: "Ajuste exacto, sin huecos",
      f7Desc: "En Windows, la compensación del marco visible de DWM alinea la ventana con la zona, con una animación de deslizamiento suave.",
      f8Title: "Bandeja discreta y recursos mínimos",
      f8Desc: "Permanece en la bandeja del sistema; cerrar el panel solo lo oculta. Un único ejecutable nativo, sin Electron ni servidor en segundo plano.",
      stepsEyebrow: "Cómo funciona",
      stepsTitle: "Divide una ventana en tres pasos",
      step1Title: "Abre el panel de ajustes",
      step1Desc: "La aplicación queda en la bandeja del sistema. Haz clic en el icono o menú para abrir los ajustes; también se abre automáticamente la primera vez.",
      step2Title: "Elige pantalla y diseño",
      step2Desc: "Selecciona una pantalla en las pestañas superiores y configura el modo, la cantidad y la proporción, o personaliza su color de guía e interruptores.",
      step3Title: "Arrastra, suelta y listo",
      step3Desc: "Arrastra cualquier ventana a la zona de destino en el escritorio y suéltala: se desliza hasta su sitio y llena la zona.",
      platformsEyebrow: "Compatibilidad",
      platformsTitle: "Experiencia nativa multiplataforma",
      platformsLead: "Un mismo núcleo con gestión nativa de ventanas para cada sistema de escritorio.",
      platformWinBadge: "Compatible completo",
      platformWinDesc: "Movimiento nativo de ventanas con Win32 y compensación del marco visible de DWM. Sin permisos extra, compatible con alto DPI y detección precisa del final del arrastre.",
      platformLinuxBadge: "X11 completo",
      platformLinuxDesc: "En X11 mueve ventanas mediante EWMH y detecta el ajuste sondeando el puntero y los límites de la ventana. Wayland está restringido, por lo que muestra un aviso claro.",
      platformMacBadge: "Requiere permiso de accesibilidad",
      platformMacDesc: "Mueve ventanas con la API de Accesibilidad y detecta arrastres con eventos globales del ratón y la lista de ventanas. Concede el permiso en el primer uso.",
      buildEyebrow: "Obtener y compilar",
      buildTitle: "Un solo comando para empezar",
      buildLead: "Usa la cadena de herramientas de Rust y just para ejecutar desde el código, compilar un ejecutable independiente o crear instaladores.",
      cmdRun: "# ejecutar desde el código",
      cmdBuild: "# compilar un ejecutable independiente para este SO",
      cmdRelease: "# generar un binario de versión en dist/",
      cmdBundle: "# crear instaladores de Tauri",
      cmdWebsite: "# previsualizar esta web en local",
      buildCardTitle: "Del código a la publicación",
      buildCardDesc: "Windows, Linux y macOS comparten el mismo núcleo en Rust; compila de forma nativa en cada sistema.",
      releaseTitle: "Publicación automática",
      releaseNote: "Subir una etiqueta v* activa GitHub Actions, que compila los artefactos para Windows, Linux y macOS y crea un Release.",
      configTitle: "Configuración",
      configNote: "Los ajustes se guardan como JSON en el directorio de configuración de usuario de cada plataforma. Los diseños e interruptores se guardan por ID de pantalla y se pueden editar a mano.",
      releasesBtn: "Ver GitHub Releases",
      footerText: "Una herramienta ligera para dividir el escritorio, creada con Rust y Tauri v2.",
      footerLicense: "Licencia MIT"
    }
  };

  var STORAGE_KEY = "screenSplitterDocs";
  var THEME_ICONS = {
    sun: '<svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="12" r="4.2" fill="none" stroke="currentColor" stroke-width="1.8"/><path d="M12 2.5v2.4M12 19.1v2.4M2.5 12h2.4M19.1 12h2.4M5.3 5.3l1.7 1.7M17 17l1.7 1.7M18.7 5.3 17 7M7 17l-1.7 1.7" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"/></svg>',
    moon: '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M20.2 14.2A8.4 8.4 0 0 1 9.8 3.8a8.4 8.4 0 1 0 10.4 10.4Z" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linejoin="round"/></svg>'
  };

  function normalizeLanguage(value) {
    var raw = String(value || "").toLowerCase().replace(/_/g, "-");
    if (raw.indexOf("zh") === 0) {
      return /(tw|hk|mo|hant)/.test(raw) ? "zh-TW" : "zh-CN";
    }
    if (raw.indexOf("en") === 0) return "en";
    if (raw.indexOf("ja") === 0) return "ja";
    if (raw.indexOf("es") === 0) return "es";
    return "zh-CN";
  }

  function readStore() {
    try {
      var parsed = JSON.parse(localStorage.getItem(STORAGE_KEY) || "null");
      return parsed && typeof parsed === "object" ? parsed : {};
    } catch (_) {
      return {};
    }
  }

  function saveStore() {
    try {
      localStorage.setItem(STORAGE_KEY, JSON.stringify({ language: state.language, theme: state.theme }));
    } catch (_) {
      /* storage unavailable: preview still works for this visit */
    }
  }

  var stored = readStore();
  var systemLight = window.matchMedia && window.matchMedia("(prefers-color-scheme: light)").matches;
  var state = {
    language: normalizeLanguage(stored.language || navigator.language || "zh-CN"),
    theme: stored.theme === "light" || stored.theme === "dark"
      ? stored.theme
      : (document.documentElement.dataset.theme === "light" ? "light" : (systemLight ? "light" : "dark"))
  };

  var languageSelect = document.getElementById("languageSelect");
  var themeToggle = document.getElementById("themeToggle");

  function dictionary() {
    return I18N[state.language] || I18N["zh-CN"];
  }

  function applyTheme() {
    var dict = dictionary();
    var nextLabel = state.theme === "dark" ? dict.themeToLight : dict.themeToDark;
    document.documentElement.dataset.theme = state.theme;
    if (themeToggle) {
      themeToggle.innerHTML = state.theme === "dark" ? THEME_ICONS.sun : THEME_ICONS.moon;
      themeToggle.title = nextLabel;
      themeToggle.setAttribute("aria-label", nextLabel);
    }
  }

  function applyTranslations() {
    var dict = dictionary();
    document.documentElement.lang = state.language;
    document.title = dict.docTitle;
    var meta = document.querySelector('meta[name="description"]');
    if (meta) meta.content = dict.metaDescription;

    var textNodes = document.querySelectorAll("[data-i18n]");
    for (var i = 0; i < textNodes.length; i++) {
      var key = textNodes[i].getAttribute("data-i18n");
      if (Object.prototype.hasOwnProperty.call(dict, key)) {
        textNodes[i].textContent = dict[key];
      }
    }

    var htmlNodes = document.querySelectorAll("[data-i18n-html]");
    for (var j = 0; j < htmlNodes.length; j++) {
      var htmlKey = htmlNodes[j].getAttribute("data-i18n-html");
      if (Object.prototype.hasOwnProperty.call(dict, htmlKey)) {
        htmlNodes[j].innerHTML = dict[htmlKey];
      }
    }

    var ariaNodes = document.querySelectorAll("[data-i18n-aria-label]");
    for (var k = 0; k < ariaNodes.length; k++) {
      var ariaKey = ariaNodes[k].getAttribute("data-i18n-aria-label");
      if (Object.prototype.hasOwnProperty.call(dict, ariaKey)) {
        ariaNodes[k].setAttribute("aria-label", dict[ariaKey]);
      }
    }

    if (languageSelect) languageSelect.value = state.language;
    applyTheme();
  }

  if (languageSelect) {
    languageSelect.addEventListener("change", function () {
      state.language = normalizeLanguage(languageSelect.value);
      applyTranslations();
      saveStore();
    });
  }

  if (themeToggle) {
    themeToggle.addEventListener("click", function () {
      state.theme = state.theme === "dark" ? "light" : "dark";
      applyTheme();
      saveStore();
    });
  }

  if (window.matchMedia) {
    var media = window.matchMedia("(prefers-color-scheme: light)");
    var onSystemThemeChange = function (event) {
      if (readStore().theme) return;
      state.theme = event.matches ? "light" : "dark";
      applyTheme();
    };
    if (media.addEventListener) {
      media.addEventListener("change", onSystemThemeChange);
    } else if (media.addListener) {
      media.addListener(onSystemThemeChange);
    }
  }

  applyTranslations();
})();
