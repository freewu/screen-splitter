# AGENTS.md — screen-splitter 协作约定

本文件记录本项目对编码代理（agent）的硬性协作规则。所有接管本仓库的 agent 都必须遵守。

## 项目速览

- **定位**：跨平台（Windows / Linux / macOS）轻量级桌面分屏工具，常驻系统托盘，支持把运行中的窗口拖动到分屏区域并占满该区域。
- **技术栈**：Go（单二进制）+ 原生平台 API + 内嵌 HTML/CSS/JS 设置面板；任务管理使用 `just`。
- **入口**：`cmd/screen-splitter/main.go`
- **关键目录**：`internal/platform`（平台后端）、`internal/layout`（分屏算法）、`internal/app`（状态与吸附逻辑）、`internal/server`（本地 API）、`internal/webui`（面板前端）、`internal/tray`（托盘）。
- **远程仓库**：`origin` → `https://github.com/freewu/screen-splitter.git`，主分支 `main`。

常用命令：

```sh
just            # 查看任务
just dev        # 当前系统开发模式：从源码运行（详细日志，自动打开面板）
just debug      # Delve 断点调试（需安装 dlv）
just test       # go test ./...
just lint       # go vet + gofmt 检查
just fmt        # gofmt -w .
just build      # 当前平台独立可执行文件 -> dist/screen-splitter[.exe]
just release    # 当前平台发布用独立可执行文件 -> dist/screen-splitter-<os>-<arch>[.exe]
just build-all  # 交叉编译全部可构建目标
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
2. 将本次改动全部提交（不要把 `dist/`、临时文件、密钥提交进仓库；`dist/` 已在 `.gitignore` 中）：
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
2. **更新仓库内版本信息（如有需要）**：
   - 项目版本由 `git describe --tags --dirty || echo 0.1.0`（`justfile` 中的 `version` 变量）自动推导；无 tag 时的兜底值位于 `justfile` 的 `version` 定义，可同步更新为新的开发版本号。
   - 若代码/文档中存在硬编码版本号（`README` 等），同步更新并提交（遵循规则 1：commit + push）。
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
| iOS | `.ipa` / 安装包 | ⚠️ 待移动端适配（当前桌面托盘代码依赖 Win32/X11/Cocoa 桌面 API，无法直接编译为 iOS 应用；`release.yml` 已预留位置） |
| Android | `.apk` / 安装包 | ⚠️ 待移动端适配（同上，需新增 Android 工程与 Android SDK 构建任务；`release.yml` 已预留位置） |

**iOS / Android 说明**：本项目当前是桌面托盘应用，`internal/platform` 与 `internal/tray` 依赖桌面系统 API，无法直接产出 iOS/Android 可执行文件。接到版本号修改指令时，仍需触发工作流并如实说明 iOS/Android 的当前状态；待仓库新增移动端工程后，必须在 `.github/workflows/release.yml` 补齐 `ios`、`android` 打包 job，并同步更新本表。

## 开发注意事项

- **平台构建**：
  - Windows/Linux 目标可 `CGO_ENABLED=0` 交叉编译；
  - macOS 目标依赖 Objective-C / Cocoa / Accessibility，必须在 macOS 上 `CGO_ENABLED=1` 构建（`internal/platform/darwin_darwin.m` 带 `_darwin` 后缀构建约束）；
  - `justfile` 中 `just build` / `just release` / `just build-target` 已处理上述差异。
- **安全**：设置面板服务仅绑定 `127.0.0.1` 随机端口，所有 `/api/*` 必须校验每次启动随机生成的 token；前端资源必须内嵌，不引入外部网络资源。
- **平台限制**：Linux Wayland 下无法移动其它应用窗口，后端需保持降级提示；macOS 需辅助功能权限，权限缺失时返回 `needs-accessibility` 并引导授权。
- **Windows 环境**：`just` 使用 Git Bash 的 `sh` 执行脚本（配方为 POSIX sh 语法）；`gofmt` 由 `just lint` 检查。
- **不要**修改或删除 `LICENSE` 中的版权信息。
