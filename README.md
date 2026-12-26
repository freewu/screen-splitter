# 分屏助手 · Screen Splitter

轻量级跨平台（Windows / Linux / macOS）桌面分屏工具：常驻系统托盘，把屏幕划分为 2–16 个区域，并可将正在运行的程序窗口**拖动到任意分屏区域，占满该区域**。

- **Rust + Tauri v2 桌面应用**：单一原生可执行文件 + 系统 WebView（Windows WebView2 / macOS WKWebView / Linux WebKitGTK），无 Electron、无服务端进程。
- **极简设置面板**：左右两栏：左侧设置分屏方式、数量、主区域比例与按屏幕设置/「应用到全部屏幕」，右侧实时预览分屏区域；多显示器通过顶部标签页切换，默认选中主屏，每个屏幕可独立保存自己的分屏方式/数量/比例，并可单独开关「开启分屏」（默认仅主屏开启，其它屏幕默认关闭）和「显示虚线」，以及「屏幕显示分屏虚线」「拖动窗口自动吸附」两个开关。
- **极低资源占用**：常驻托盘；设置面板是内嵌静态前端 + Tauri IPC，后台只有一个事件循环/轻量拖动监听。
- **托盘控制**：点击托盘图标或菜单「打开设置面板」打开界面；「退出」立即退出；关闭面板只隐藏到托盘。
- **任意分屏布局**：`网格`、`纵向列`、`横向行`、`主左`、`主右`、`主上`、`主下`，数量 2–16 可调，主区域比例 20%–80% 可调；支持按屏幕单独覆盖或一键应用到全部屏幕。
- **屏幕虚线辅助线**：透明、无边框、置顶且鼠标穿透的覆盖层直接在每个显示器上用虚线绘制当前分屏区域（无需主窗体），可在设置面板「屏幕显示分屏虚线」、每个屏幕的「显示虚线」或托盘菜单「在屏幕上显示分屏虚线」中开关，默认开启。
- **拖动占满**：在桌面上直接拖动任意窗口，松手后窗口会自动吸附到鼠标指针所在的分屏区域（大窗口超出屏幕时同样按指针位置判断；可通过设置面板中的「拖动窗口自动吸附」开关关闭）。
- **精确铺满**：Windows 下按 DWM 可见边框校正窗口不可见阴影边界，吸附后窗口可见区域与分屏区域完全贴合、无空隙。
- **吸附动效**：吸附时窗口以 ease-out 曲线平滑滑入目标区域（约 170ms），同时屏幕覆盖层中对应的分屏虚线区域闪烁高亮提示。

## 平台支持

| 平台 | 窗口移动/缩放 | 拖动自动吸附 | 说明 |
| --- | --- | --- | --- |
| Windows 10/11 | ✅ Win32 `SetWindowPos` + DWM 可见边框补偿 | ✅ `SetWinEventHook` 监听拖动结束 + 指针定位区域 | 无需额外权限；高 DPI 感知；大窗口按指针吸附 |
| Linux（X11） | ✅ EWMH `_NET_MOVERESIZE_WINDOW` | ✅ 鼠标轮询 + 窗口位置变化检测 | 需要支持 EWMH 的窗口管理器（GNOME/KDE/XFCE 等） |
| Linux（Wayland） | ❌ | ❌ | Wayland 不允许普通应用移动其它应用的窗口，仅能显示提示，后续可扩展 wlr 协议 |
| macOS 10.15+ | ✅ Accessibility API (`AXUIElement`) | ✅ 全局鼠标事件 + `CGWindowList` | 首次使用需在「系统设置 → 隐私与安全性 → 辅助功能」中授权本应用 |

macOS 上移动其它应用的窗口需要辅助功能权限；设置面板会显示「去授权」按钮并自动轮询授权状态。

## 使用

1. 启动 `screen-splitter`（首次运行会自动打开设置面板）。
2. 在设置面板中选择屏幕与分屏方式/数量（面板顶部可按屏幕单独设置，也可点击「应用到全部屏幕」）。
3. 在桌面上把任意窗口拖到某个分屏位置松手，窗口即平滑吸附到指针所在区域并铺满（无需在面板里选择程序）。
4. 关闭面板后程序继续驻留系统托盘：单击托盘图标可再次打开面板，右键（macOS 为点击）选择「退出」。
5. 屏幕上的分屏虚线由独立的透明覆盖层绘制，不会拦截鼠标点击；如不需要可在面板或托盘菜单中关闭。

配置文件位置：
- Windows：`%AppData%\screen-splitter\config.json`
- Linux：`$XDG_CONFIG_HOME/screen-splitter/config.json`（默认 `~/.config/screen-splitter/config.json`）
- macOS：`~/Library/Application Support/screen-splitter/config.json`

配置也可手动编辑；布局覆盖按显示器 ID 保存。

## 构建（使用 `just`）

本项目使用 [`just`](https://github.com/casey/just) 管理任务，需要 Rust 1.77+ 工具链（stable）与 Cargo（首次构建自动拉取 crates）。
Linux 构建还需要 WebKitGTK 等系统依赖：

```sh
# Debian / Ubuntu
sudo apt-get install -y libwebkit2gtk-4.1-dev libgtk-3-dev libsoup-3.0-dev \
  libayatana-appindicator3-dev librsvg2-dev patchelf libxdo-dev
```

```sh
just                # 查看所有任务
just run            # 从源码运行（debug profile）
just dev            # 开发模式：RUST_LOG=debug 从源码运行
just test           # cargo test --workspace（布局/配置/吸附核心单元测试）
just lint           # cargo fmt --check + cargo clippy -D warnings
just fmt            # cargo fmt --all
just build          # 为当前平台构建发布可执行文件 dist/screen-splitter-<os>-<arch>[.exe]
just release        # 清理 dist/ 后为当前平台生成带版本号戳的发布可执行文件
just build-target windows amd64   # 指定平台架构（只支持本机原生构建）
just build-all      # 提示桌面端需在各目标系统上构建，并构建当前平台
just bundle         # 使用 Tauri CLI 打包安装包（.msi/.dmg/.deb/.AppImage，需 npm install）
just clean          # 清理 dist/
just distclean      # 清理 dist/ 与 cargo target/
just icons          # 重新生成应用图标与托盘菜单图标（需要 Python + Pillow）
just website        # 本地预览 docs/ 项目官网（默认 http://127.0.0.1:4173）
just VERSION=1.2.3 release        # 指定写入二进制的版本号
```

说明：
- 桌面端 Tauri 应用不支持跨操作系统编译：Windows / Linux / macOS 产物必须在对应系统上构建（CI 使用原生 runner 矩阵）。`just build-all` 因此仅构建当前主机。
- `just release` 会先清理 `dist/`，再为当前系统/架构生成独立可执行文件，例如 Windows amd64 下输出 `dist/screen-splitter-windows-amd64.exe`；版本号通过 `SCREEN_SPLITTER_VERSION` 在编译期注入。
- `just bundle` 调用 Tauri CLI 生成安装包；发布工作流上传的是独立可执行文件的 zip / tar.gz 包。
- macOS 拖窗/移动窗口依赖 Objective-C 桥接（`crates/core/native/darwin.m`，通过 `build.rs` 用 `cc` 编译，需要 Xcode 命令行工具）。

项目官网位于 `docs/`，是零依赖的静态站点（支持简 / 繁 / 英 / 日 / 西五种语言与深浅主题），可直接作为 GitHub Pages 站点发布；本地预览：

```sh
just website              # 启动本地预览并打开浏览器（http://127.0.0.1:4173）
just website 8080         # 指定端口
NO_BROWSER=1 just website # 仅启动服务，不自动打开浏览器
```

应用图标与托盘菜单图标已内置于 `src-tauri/icons/`（托盘菜单图标位于 `src-tauri/icons/tray/`）与 `ui/favicon.png`；如需重新生成：

```sh
just icons   # 需要 Python + Pillow
```

## 架构说明

```
Cargo.toml              Rust workspace（crates/core + src-tauri）
crates/core/            与 UI 无关的核心库（可单元测试）
  src/model.rs          共享数据结构（Rect/Layout/Monitor/WindowInfo/State）
  src/layout.rs         分屏算法（网格/列/行/主区域 + 比例），含单元测试
  src/config.rs         JSON 配置读写（原子写入）
  src/app.rs            状态聚合、布局应用、拖动吸附逻辑，含单元测试
  src/platform/         平台原生窗口管理后端（Backend trait）
    windows.rs          Win32：显示器/窗口枚举、图标提取、SetWindowPos、SetWinEventHook
    linux.rs            X11：RandR + EWMH 窗口枚举/移动/图标、指针轮询拖动检测
    macos.rs            macOS：Accessibility API（AXUIElement）+ Cocoa/CGWindowList
  native/darwin.m       Objective-C 桥接实现
src-tauri/              Tauri v2 桌面外壳
  src/lib.rs            托盘、单实例、窗口隐藏/显示与 IPC command（get_state/get_windows/set_layout/...）
  src/guides.rs         透明无边框、鼠标穿透的分屏虚线覆盖层（每显示器一个 overlay webview）
  tauri.conf.json       窗口、打包与安全配置
  capabilities/         Tauri 权限能力（仅主窗口核心权限）
  icons/                应用图标（ico/icns/png）
  icons/tray/           系统托盘菜单项图标（32x32 PNG）
ui/                     内嵌静态设置面板（index.html / app.js / style.css，无构建步骤）
scripts/gen_icons.py    图标生成脚本
```

安全设计：
- 设置面板直接通过 Tauri IPC（`invoke`）调用受控 command，不再监听任何本地 HTTP 端口，也不对外暴露令牌接口。
- 前端资源全部内嵌，无 CDN、无外部网络请求；`tauri.conf.json` 未启用远程 URL 加载。
- 平台原生调用集中在 `crates/core/src/platform/`，其余逻辑与 UI 解耦。

## 许可

MIT © 2026 bluefrog
