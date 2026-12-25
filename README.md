# 分屏助手 · Screen Splitter

轻量级跨平台（Windows / Linux / macOS）桌面分屏工具：常驻系统托盘，把屏幕划分为 2–16 个区域，并可将正在运行的程序窗口**拖动到任意分屏区域，占满该区域**。

- **单一 Go 可执行文件**：无 Electron、无运行时依赖，安装即用。
- **极低资源占用**：常驻托盘 + 本地回环 HTTP 设置面板（仅在打开面板时使用浏览器），后台只有一个事件循环/轻量轮询。
- **托盘控制**：点击托盘图标或菜单「打开设置面板」打开界面；「退出」立即退出。
- **任意分屏布局**：`网格`、`纵向列`、`横向行`、`主左`、`主右`、`主上`、`主下`，数量 2–16 可调，主区域比例 20%–80% 可调；支持按屏幕单独覆盖或一键应用到全部屏幕。
- **拖动占满**：
  - 在设置面板中把「运行中的程序」卡片拖到分屏预览中的区域，或先选中程序再点击区域；
  - 在桌面上直接拖动任意窗口，松手后窗口会自动吸附到其中心所在的分屏区域（可通过托盘面板中的「拖动窗口自动吸附」开关关闭）。

## 平台支持

| 平台 | 窗口移动/缩放 | 拖动自动吸附 | 说明 |
| --- | --- | --- | --- |
| Windows 10/11 | ✅ Win32 `SetWindowPos` | ✅ `SetWinEventHook` 监听拖动结束 | 无需额外权限；高 DPI 感知 |
| Linux（X11） | ✅ EWMH `_NET_MOVERESIZE_WINDOW` | ✅ 鼠标轮询 + 窗口位置变化检测 | 需要支持 EWMH 的窗口管理器（GNOME/KDE/XFCE 等） |
| Linux（Wayland） | ❌ | ❌ | Wayland 不允许普通应用移动其它应用的窗口，仅能显示提示，后续可扩展 wlr 协议 |
| macOS 10.15+ | ✅ Accessibility API (`AXUIElement`) | ✅ 全局鼠标事件 + `CGWindowList` | 首次使用需在「系统设置 → 隐私与安全性 → 辅助功能」中授权本应用 |

macOS 上移动其它应用的窗口需要辅助功能权限；设置面板会显示「去授权」按钮并自动轮询授权状态。

## 使用

1. 启动 `screen-splitter`（首次运行会自动打开设置面板）。
2. 在设置面板中选择屏幕与分屏方式/数量（面板顶部可按屏幕单独设置，也可点击「应用到全部屏幕」）。
3. 将右侧「运行中的程序」条目拖到左侧任意分屏区域，窗口即被移动到该区域并占满；也可在桌面上把任意窗口拖到某个分屏位置松手自动吸附。
4. 关闭面板后程序继续驻留系统托盘：单击托盘图标可再次打开面板，右键（macOS 为点击）选择「退出」。

配置文件位置：
- Windows：`%AppData%\screen-splitter\config.json`
- Linux：`$XDG_CONFIG_HOME/screen-splitter/config.json`（默认 `~/.config/screen-splitter/config.json`）
- macOS：`~/Library/Application Support/screen-splitter/config.json`

配置也可手动编辑；布局覆盖按显示器 ID 保存。

## 构建（使用 `just`）

本项目使用 [`just`](https://github.com/casey/just) 管理任务，需要 Go 1.22+（Linux/Windows 交叉编译使用 `CGO_ENABLED=0`，macOS 构建需要 Xcode 命令行工具）。

```sh
just                # 查看所有任务
just run            # 从源码运行
just dev            # 当前系统开发模式：从源码运行（详细日志、自动打开设置面板）
just debug          # 使用 Delve 调试器启动（需 go install github.com/go-delve/delve/cmd/dlv@latest）
just release        # 为当前系统生成独立发布可执行文件 dist/screen-splitter-<os>-<arch>[.exe]
just test           # 运行测试
just lint           # go vet + gofmt 检查
just fmt            # 格式化 Go 代码
just build          # 为当前平台构建独立可执行文件 dist/screen-splitter[.exe]
just build-all      # 交叉编译 Windows/Linux（macOS 上额外编译 darwin）全部独立可执行文件
just build-target windows amd64   # 指定目标平台架构
just install        # 安装到 $GOPATH/bin
just clean          # 清理 dist/
just VERSION=1.2.3 release        # 指定写入二进制的版本号
```

调试说明：
- `just dev` 直接从源码运行应用（`go run ./cmd/screen-splitter -dev`）：输出详细日志（包括带令牌的本地设置地址 `dev settings URL`）、自动打开设置面板，按 `Ctrl+C` 退出。
- 需要断点调试时使用 `just debug`（依赖 [`dlv`](https://github.com/go-delve/delve)：`go install github.com/go-delve/delve/cmd/dlv@latest`）。
- 设置 `SCREEN_SPLITTER_NO_OPEN=1` 可阻止自动打开浏览器（适合自动化/无界面测试）。
- `just release` 会先清理 `dist/`，再为当前系统/架构生成独立可执行文件，例如 Windows amd64 下输出 `dist/screen-splitter-windows-amd64.exe`。

构建产物为**独立单文件可执行程序**：

- `dist/screen-splitter.exe`（Windows，`-H=windowsgui` 无控制台窗口）
- `dist/screen-splitter`（Linux / macOS）
- `just build-all` 会生成 `dist/screen-splitter-<os>-<arch>[.exe]`，其中 darwin 目标必须在 macOS 上构建（依赖 Objective-C / Cocoa / Accessibility 框架）。

图标已嵌入二进制；如需重新生成托盘图标：

```sh
just icons   # 需要 Python + Pillow
```

## 架构说明

```
cmd/screen-splitter/    入口：加载配置、启动本地设置服务与托盘
internal/model/         共享数据结构（Rect/Layout/Monitor/WindowInfo/State）
internal/layout/        分屏算法（网格/列/行/主区域 + 比例），含单元测试
internal/config/        JSON 配置读写（原子写入）
internal/platform/      平台原生窗口管理后端
  platform_windows.go   Win32：显示器/窗口枚举、图标提取、SetWindowPos、SetWinEventHook
  platform_linux.go     X11：RandR + EWMH 窗口枚举/移动/图标、指针轮询拖动检测
  platform_darwin.go    macOS：Accessibility API（AXUIElement）+ Cocoa/CGWindowList
  darwin_darwin.m       Objective-C 桥接实现
internal/app/           状态聚合、布局应用、拖动吸附逻辑
internal/server/        仅监听 127.0.0.1 随机端口的本地 HTTP API + 静态面板
internal/webui/         嵌入的前端静态资源（原 HTML/CSS/JS，无构建步骤）
internal/tray/          系统托盘（fyne.io/systray；Windows ico / macOS 模板图标 / Linux png）
internal/assets/        内嵌图标资源
tools/gen_icons.py      图标生成脚本
```

安全设计：
- 设置服务仅监听 `127.0.0.1` 随机端口，所有 `/api/*` 请求必须携带每次启动随机生成的令牌（`X-Auth-Token` 或 `?t=`），防止其它本机网页/程序调用。
- 前端资源全部内嵌，无 CDN、无外部网络请求。

## 许可

MIT © 2026 bluefrog
