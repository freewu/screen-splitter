# AGENTS.md — screen-splitter 协作约定

本文件记录本项目对编码代理（agent）的硬性协作规则。所有接管本仓库的 agent 都必须遵守。

## 项目速览

- **定位**：跨平台（Windows / Linux / macOS）轻量级桌面分屏工具，常驻系统托盘，支持把运行中的窗口拖动到分屏区域并占满该区域。
- **技术栈**：Rust（核心库 + 平台原生 API）+ Tauri v2（单可执行文件桌面壳 + 系统 WebView + 托盘）+ 内嵌静态 HTML/CSS/JS 设置面板；任务管理使用 `just`。
- **入口**：`src-tauri/src/main.rs` → `screen_splitter_lib::run()`（`src-tauri/src/lib.rs`）
- **关键目录**：
  - `crates/core`（核心库：`model` 数据结构、`layout` 分屏算法、`config` 配置读写、`app` 状态与吸附逻辑、`platform` 平台后端）
  - `crates/core/src/platform`（Windows Win32 / Linux X11 EWMH / macOS Accessibility+Cocoa，及 `native/darwin.m`）
  - `src-tauri`（Tauri 托盘、窗口、IPC command、打包配置与图标）
  - `ui`（内嵌设置面板前端）
  - `scripts/gen_icons.py`（图标生成）
- **远程仓库**：`origin` → `https://github.com/freewu/screen-splitter.git`，主分支 `main`。

常用命令：

```sh
just            # 查看任务
just dev        # 当前系统开发模式：从源码运行（详细日志）
just test       # cargo test --workspace
just lint       # cargo fmt --check + cargo clippy -D warnings
just fmt        # cargo fmt --all
just build      # 当前平台独立发布可执行文件 -> dist/screen-splitter-<os>-<arch>[.exe]
just release    # 清理 dist/ 后构建带版本号戳的独立发布可执行文件
just bundle     # 使用 Tauri CLI 打包安装包（需 npm install）
just build-all  # 仅构建当前主机（Tauri 桌面端不支持跨 OS 编译）
just icons      # 重新生成图标（Python + Pillow）
```

## 硬性规则

### 规则 1：每次开发完成，必须 git commit 并 push 到远程

每次完成一个开发任务（修复 / 新功能 / 文档 / 配置变更）后，必须按顺序执行，不得跳过：

1. 运行校验并确保通过：
   ```sh
   just fmt
   just lint
   just test
   ```
2. 将本次改动全部提交（不要把 `dist/`、`target/`、`node_modules/`、`src-tauri/gen/schemas/`、临时文件、密钥提交进仓库；这些已在 `.gitignore` 中）：
   ```sh
   git status
   git add -A
   git commit -m "<type>: <简明摘要>"
   ```
   提交信息建议使用 Conventional Commits（`feat:`、`fix:`、`chore:`、`docs:`、`ci:`、`refactor:` 等），用中文或英文描述均可，但需说清本次改动。
3. 推送到远程当前分支（通常为 `main`）：
   ```sh
   git push origin main
   ```
   若远程有更新，先 `git pull --rebase origin main` 再 push，禁止强推共享分支。
4. 如果推送失败（无网络、无权限、冲突等），必须如实向用户报告失败原因和未推送的提交，不得假装已推送；修复后重试推送。

### 规则 2：接到「修改版本号」指令，必须打 tag、汇总发布说明并触发 GitHub Action 打包

当用户要求“修改版本号 / 发版 / release / 发布新版本”（例如“升级到 0.2.0”）时，必须执行完整发布流程：

1. **确认版本号**：目标版本为 `X.Y.Z`，对应 Git tag `vX.Y.Z`。确认工作区干净、`main` 已推送、`just lint` 与 `just test` 通过。
2. **更新仓库内版本信息**：
   - `crates/core/Cargo.toml`、`src-tauri/Cargo.toml`、`package.json` 的 `version` 字段更新为 `X.Y.Z`，同步 `src-tauri/tauri.conf.json` 的 `version` 字段与 `Cargo.lock`（运行 `cargo check --workspace` 自动刷新）；
   - `justfile` 中的兜底版本号可同步更新；
   - 修改后遵循规则 1：`just fmt && just lint && just test` → commit → push。
   - 发布构建会通过 `SCREEN_SPLITTER_VERSION`（由 tag 派生）在编译期把版本号注入二进制。
3. **汇总本版本开发内容**：对比上一个 tag 与本次的提交，整理发布说明：
   ```sh
   git fetch --tags
   git log --oneline $(git describe --tags --abbrev=0 2>/dev/null || echo "")..HEAD
   git log --oneline   # 若尚无历史 tag，则查看全部提交
   ```
   发布说明按「新功能 / 修复 / 改进 / 其他」分类，使用面向用户的中文描述，可参考 `git log` 与本次改动内容。
4. **打 annotated tag 并推送**：
   ```sh
   git tag -a vX.Y.Z -m "vX.Y.Z"
   git push origin main
   git push origin vX.Y.Z
   ```
5. **创建 GitHub Release 并写入发布说明**：
   ```sh
   gh release create vX.Y.Z --title "vX.Y.Z" --notes "<本版本开发内容汇总>"
   ```
   （如该 Release 已存在，用 `gh release edit vX.Y.Z --notes "..."` 更新说明。）
   推送 tag 会自动触发 `.github/workflows/release.yml` 打包并将产物上传到该 Release；也可通过 `gh workflow run release.yml -f version=vX.Y.Z` 手动触发。
6. **确认 GitHub Action 完成并核对产物**：
   ```sh
   gh run list --workflow=release.yml --limit 5
   gh run watch <run-id>
   gh release view vX.Y.Z --json url,assets
   ```
   必须确认工作流成功，并向用户汇报 Release 链接、本版本汇总以及各平台产物列表；若失败需检查日志并修复后重试。

### 五平台打包矩阵要求

每次发版的 GitHub Action（`.github/workflows/release.yml`）必须覆盖以下五个目标平台的可独立执行文件或安装包（由 tag `v*` 触发）：

| 平台 | 目标产物 | 当前状态 |
| --- | --- | --- |
| Windows | 独立 `.exe`（amd64 / arm64，含 zip 包） | ✅ 已支持 |
| Linux | 独立可执行文件（amd64 / arm64，含 tar.gz 包） | ✅ 已支持 |
| macOS | 独立可执行文件（amd64 / arm64，含 tar.gz 包） | ✅ 已支持（需在 macOS runner 上编译） |
| iOS | `.ipa` / 安装包 | ⚠️ 待移动端适配（当前是桌面托盘应用，`src-tauri` 与 `crates/core` 依赖 Win32/X11/Cocoa 桌面 API，且未生成 Tauri 移动端工程 `gen/android`、`gen/apple`；`release.yml` 已预留位置） |
| Android | `.apk` / 安装包 | ⚠️ 待移动端适配（同上，需新增 Android 工程并配置 Android SDK/NDK 构建任务；`release.yml` 已预留位置） |

**iOS / Android 说明**：Tauri v2 虽支持移动端，但本项目当前是桌面托盘应用，`crates/core/src/platform` 与托盘代码依赖桌面系统 API，无法直接产出 iOS/Android 可执行文件。接到版本号修改指令时，仍需触发工作流并如实说明 iOS/Android 的当前状态；待仓库新增移动端工程后，必须在 `.github/workflows/release.yml` 补齐 `ios`、`android` 打包 job，并同步更新本表。

## 开发注意事项

- **平台构建**：
  - Tauri 桌面应用需在目标 OS 上原生构建：Windows（MSVC 工具链 + WebView2）、Linux（WebKitGTK 4.1 等见 README）、macOS（Xcode 命令行工具，`crates/core/native/darwin.m` 通过 `build.rs` 用 `cc` 编译）；
  - `just build-target` / `just build` 仅支持当前主机，跨平台产物由 GitHub Actions 原生 runner 矩阵生成。
- **安全**：
  - 设置面板通过 Tauri IPC（`invoke`）调用受控 command，不再监听本地 HTTP 端口，不暴露令牌接口；
  - 前端资源必须内嵌（`ui/` 静态文件），不引入外部网络资源；
  - `src-tauri/capabilities/default.json` 只授予主窗口必要的最小权限。
- **平台限制**：Linux Wayland 下无法移动其它应用窗口，后端需保持降级提示；macOS 需辅助功能权限，权限缺失时返回 `needs-accessibility` 并引导授权。
- **Windows 环境**：`just` 使用 Git Bash 的 `sh` 执行脚本（配方为 POSIX sh 语法）；`just lint` 使用 `cargo fmt --check` 与 `clippy`；在 MSYS/Git Bash 中直接从终端前台启动 GUI 程序可能因 WebView2 初始化而崩溃，验证 UI 请在 PowerShell/资源管理器等原生环境启动（`just dev` 建议配合 PowerShell 或 `cargo run`）。
- **不要**修改或删除 `LICENSE` 中的版权信息。
