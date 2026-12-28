# 分屏助手 · Screen Splitter

[English](README.md) | **简体中文** | [繁體中文](README.zh-TW.md)

轻量级跨平台（Windows / Linux / macOS）桌面分屏工具：常驻系统托盘，将每个屏幕划分为 2–16 个区域，并可将正在运行的程序窗口**拖动到任意分屏区域，自动占满该区域**。

![分屏助手设置面板 · 深色主题](docs/screenshots/settings-zh-cn-dark.png)

![分屏助手设置面板 · 浅色主题](docs/screenshots/settings-zh-cn-light.png)

## 功能亮点

- **原生轻量**：基于 Rust + Tauri v2 构建，单一独立可执行文件 + 系统 WebView（Windows WebView2 / macOS WKWebView / Linux WebKitGTK），无 Electron、无后台服务进程。
- **任意分屏布局**：支持网格、纵向列、横向行、主左、主右、主上、主下；分屏数量 2–16 块可调，主区域比例 20%–80% 可调；网格模式下分屏数量无法平均分行时，可选择「上多下少」或「上少下多」。
- **按屏幕独立设置**：通过顶部屏幕标签切换显示器。每个屏幕独立保存分屏方式、数量、比例、开启状态、显示虚线和虚线颜色；默认选中主屏，首次启动仅在主屏开启分屏。可使用「应用到全部屏幕」复制当前设置。
- **鼠标穿透的虚线辅助线**：每个屏幕使用一个透明、无边框、置顶且鼠标穿透的覆盖层绘制带编号的分屏区域，不拦截桌面点击；支持全局开关、按屏幕开关，以及每个屏幕独立的虚线颜色。
- **拖动窗口自动吸附**：在桌面上拖动任意窗口到分屏区域松手，窗口即以约 170ms 的 ease-out 动画平滑滑入并占满该区域；以鼠标指针位置优先判断目标区域，超大窗口同样可以准确吸附。Windows 下按 DWM 可见边框校正，吸附后可见区域与分屏区域精确贴合。
- **托盘常驻与图标菜单**：单击托盘图标或菜单「打开设置面板」显示设置界面；关闭面板自动隐藏到托盘。托盘菜单所有选项均配有图标，包含版本信息、显示分屏虚线开关、主题与语言子菜单（当前项带 `✓` 标记）以及退出。
- **内嵌设置面板**：左右双栏布局，左侧设置、右侧实时预览分屏区域，支持加载动画、深色/浅色主题、按屏幕选择虚线颜色，以及简体中文、繁體中文、English、日本語、Español 五种界面语言。全部资源内嵌本地，不发起任何外部网络请求。
- **自带项目官网**：`docs/` 下为零构建静态站点，支持五种语言与深浅主题，可用 `just website` 本地预览。

## 平台支持

| 平台 | 窗口移动 / 缩放 | 拖动自动吸附 | 说明 |
| --- | --- | --- | --- |
| Windows 10 / 11 | ✅ Win32 `SetWindowPos` + DWM 可见边框补偿 | ✅ `SetWinEventHook` 监听拖动结束 + 指针定位 | 无需额外权限；高 DPI 感知；支持大窗口按指针吸附 |
| Linux（X11） | ✅ EWMH `_NET_MOVERESIZE_WINDOW` | ✅ 鼠标轮询 + 窗口位置变化检测 | 需要支持 EWMH 的窗口管理器（GNOME、KDE、XFCE 等） |
| Linux（Wayland） | ❌ | ❌ | Wayland 不允许第三方程序移动其它应用窗口；应用会显示降级提示，仅能管理 X11 / XWayland 窗口 |
| macOS 10.15+ | ✅ Accessibility API（`AXUIElement`） | ✅ 全局鼠标事件 + `CGWindowList` | 首次使用需在「系统设置 → 隐私与安全性 → 辅助功能」中授权本应用 |
| iOS / Android | ❌ | ❌ | 暂不支持：本项目是桌面托盘应用，依赖桌面平台 API，仓库中暂无移动端工程 |

macOS 上设置面板会显示「去授权」按钮，并自动轮询辅助功能授权状态；授权后自动刷新。

## 使用方式

1. 启动 `screen-splitter`，首次运行会自动打开设置面板。
2. 在顶部选择屏幕标签，设置分屏方式、分屏数量和（主区域布局下的）主区域比例；修改会实时生效，并按屏幕独立保存。
3. 在桌面上把任意窗口拖到某个分屏区域松手，窗口会自动吸附到鼠标指针所在区域并铺满。
4. 可通过顶部「屏幕显示分屏虚线」、当前屏幕的「显示虚线」或托盘菜单「在屏幕上显示分屏虚线」显示/隐藏虚线覆盖层；在面板中为当前屏幕选择虚线颜色即可按屏幕分别生效。
5. 关闭面板后程序继续驻留托盘：单击托盘图标或选择「打开设置面板」可再次打开，选择「退出」可完全退出。

如果只需要显示分屏虚线、不需要拖动吸附，可在设置面板中关闭「拖动窗口自动吸附」。

### 配置文件位置

- Windows：`%AppData%\screen-splitter\config.json`
- Linux：`$XDG_CONFIG_HOME/screen-splitter/config.json`（默认 `~/.config/screen-splitter/config.json`）
- macOS：`~/Library/Application Support/screen-splitter/config.json`

配置为 JSON 文件，可手动编辑；布局覆盖、虚线颜色和开启状态按显示器 ID 保存，写入过程为原子操作。

## 构建与开发

需要 Rust 1.77+（stable）、Cargo 和 [`just`](https://github.com/casey/just)。Linux 构建还需要 WebKitGTK 等系统依赖（Debian / Ubuntu）：

```sh
sudo apt-get install -y libwebkit2gtk-4.1-dev libgtk-3-dev libsoup-3.0-dev \
  libayatana-appindicator3-dev librsvg2-dev patchelf libxdo-dev
```

常用任务：

```sh
just                       # 查看所有任务
just version-info          # 打印将写入二进制的版本号与目标平台
just run                   # 从源码运行（debug profile）
just dev                   # 开发模式：RUST_LOG=debug 从源码运行
just test                  # cargo test --workspace
just lint                  # cargo fmt --check + cargo clippy -D warnings
just fmt                   # 格式化全部 Rust 源码
just build                 # 为当前平台构建独立发布可执行文件 -> dist/
just release               # 清理 dist/ 并构建带版本号戳的发布可执行文件
just build-target windows amd64   # 指定平台检查（仅支持本机原生构建）
just build-all             # 仅构建当前主机（桌面端需在各目标系统上分别构建）
just bundle                # 使用 Tauri CLI 打包安装包（.msi/.dmg/.deb/.AppImage）
just clean                 # 清理 dist/
just distclean             # 清理 dist/ 与 Cargo target/
just icons                 # 重新生成应用图标与托盘图标（需要 Python + Pillow）
just website               # 本地预览 docs/ 官网（默认 http://127.0.0.1:4173）
just website 8080          # 指定端口预览 docs/ 官网
just VERSION=1.2.3 release # 自定义写入二进制的版本号
```

说明：

- Tauri 桌面应用不支持跨操作系统编译：Windows、Linux、macOS 产物必须分别在对应系统上构建；GitHub Actions 发布工作流使用原生 runner 矩阵覆盖六个目标平台。
- `just release` 通过 `SCREEN_SPLITTER_VERSION` 在编译期注入版本号；版本由 `git describe --tags` 推导（`justfile` 中 fallback 为 `1.1.0`），也可用 `VERSION=...` 覆盖。
- macOS 窗口控制使用 Objective-C 桥接（`crates/core/native/darwin.m`），由 `build.rs` 通过 `cc` 编译，需要 Xcode 命令行工具。
- `just bundle` 调用 `npx tauri build`；发布工作流上传的是独立可执行文件压缩包（`.zip` / `.tar.gz`）到 GitHub Release。
- `just website` 运行 `scripts/preview_docs.py` 并打开 `http://127.0.0.1:4173`；使用 `NO_BROWSER=1 just website` 可仅启动服务而不打开浏览器。

### 下载与发布

Windows（amd64 / arm64）、Linux（amd64 / arm64）和 macOS（amd64 / arm64）的预编译包发布在 [GitHub Releases](https://github.com/freewu/screen-splitter/releases)。推送 `vX.Y.Z` 标签会触发 `.github/workflows/release.yml`：执行 lint / 测试，构建全部桌面目标并上传产物到对应 Release。

## 项目结构

```text
Cargo.toml                     Rust workspace（crates/core + src-tauri）
crates/core/                   与 UI 无关的核心库（含单元测试）
  src/model.rs                 共享数据结构（Rect / Layout / Monitor / WindowInfo / State）
  src/layout.rs                分屏算法（网格/列/行/主区域 + 比例）
  src/config.rs                JSON 配置读写（原子写入）与归一化
  src/app.rs                   状态聚合、应用到全部屏幕、拖动吸附逻辑
  src/platform/                平台原生窗口管理后端（Backend trait）
    windows.rs                 Win32：显示器/窗口枚举、图标提取、SetWindowPos、SetWinEventHook
    linux.rs                   X11：RandR + EWMH 窗口枚举/移动/图标、指针轮询
    macos.rs                   macOS：Accessibility API（AXUIElement）+ Cocoa/CGWindowList
  native/darwin.m              Objective-C 桥接实现
src-tauri/                     Tauri v2 桌面外壳
  src/lib.rs                   托盘、单实例、窗口隐藏/显示与 IPC command
  src/guides.rs                透明无边框、鼠标穿透的分屏虚线覆盖层（每显示器一个）
  tauri.conf.json              窗口、打包与安全配置
  capabilities/                Tauri 权限能力（主窗口 + guide-* 覆盖层）
  icons/                       应用图标（ico/icns/png）
  icons/tray/                  托盘菜单项图标（32x32 PNG）
ui/                            内嵌静态设置面板（index.html / app.js / style.css）
docs/                          零构建多语言官网 + screenshots/ 截图
scripts/gen_icons.py           应用与托盘图标生成脚本（Python + Pillow）
scripts/preview_docs.py        docs/ 本地静态预览服务
.github/workflows/release.yml  发布矩阵与 GitHub Release 上传
justfile                       任务管理
```

## 安全设计

- 设置面板通过 Tauri IPC（`invoke`）调用受控 command 与 Rust 核心通信，不再监听本地 HTTP 端口，也不对外暴露令牌接口。
- 前端资源全部内嵌本地，无 CDN、无外部网络请求；`tauri.conf.json` 未启用远程 URL 加载。
- 平台原生调用集中在 `crates/core/src/platform/`，布局、配置与吸附逻辑与平台解耦并具备单元测试。

## 许可

MIT © 2026 bluefrog
