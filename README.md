# Screen Splitter

**English** | [简体中文](README.zh-CN.md) | [繁體中文](README.zh-TW.md)

A lightweight cross-platform desktop split-screen tool for Windows, Linux and macOS. It stays in the system tray, splits each monitor into 2–16 zones, and snaps any running window into the zone where you drop it.

![Screen Splitter settings panel — dark theme](docs/screenshots/settings-en-dark.png)

![Screen Splitter settings panel — light theme](docs/screenshots/settings-en-light.png)

## Highlights

- **Native and lightweight**: built with Rust + Tauri v2. One standalone executable plus the system WebView (WebView2 on Windows, WKWebView on macOS, WebKitGTK on Linux) — no Electron, no background server.
- **Flexible layouts**: Grid, Columns, Rows, Main left, Main right, Main top and Main bottom. Choose 2–16 zones and tune the main-area ratio from 20% to 80%. In grid mode with an odd/unbalanced zone count, pick whether the larger rows go on top (more on top) or at the bottom (more on bottom).
- **Per-monitor control**: switch monitors with the tabs at the top. Every monitor remembers its own layout, enabled state, guide visibility and guide color; the primary monitor is selected by default, and splitting is enabled only on the primary monitor on first launch. Use **Apply to all monitors** to copy the current setup.
- **Click-through dashed guides**: each monitor gets a transparent, borderless, always-on-top overlay that draws the numbered split zones. The overlay never blocks clicks and can be toggled globally or per monitor, with a separate color for each monitor.
- **Drag-to-snap**: drag any running window and release it inside a split zone. The window glides into place with an ease-out animation (~170 ms) and fills the zone. Zone targeting is pointer-first, so even oversized windows snap to the zone under the cursor. On Windows, DWM extended-frame bounds are compensated for pixel-accurate fit.
- **Launch at login**: toggle **Launch at login** in the settings header to register the app as a startup item (Windows `Run` registry key, macOS LaunchAgent, Linux XDG autostart). When started by the OS it boots straight into the tray instead of opening the panel.
- **Tray-first workflow**: clicking the tray icon or **Open settings** shows the panel; closing the panel hides it to the tray. The tray menu includes icons for every item, a version label, a screen-guides toggle, theme and language submenus with check marks, and Quit.
- **Embedded settings UI**: a two-column control/preview layout with live zone preview, loading animation, dark/light theme, per-monitor guide color picker, and five interface languages: 简体中文, 繁體中文, English, 日本語 and Español. All assets are local; the UI makes no external network requests.
- **Project website included**: a zero-build static site lives in `docs/` with five languages and dark/light themes. Preview it locally with `just website`.

## Platform support

| Platform | Move / resize windows | Drag-to-snap | Notes |
| --- | --- | --- | --- |
| Windows 10 / 11 | ✅ Win32 `SetWindowPos` + DWM visible-frame compensation | ✅ `SetWinEventHook` drag-end detection + pointer targeting | No extra permissions; DPI aware; works with oversized windows |
| Linux (X11) | ✅ EWMH `_NET_MOVERESIZE_WINDOW` | ✅ Pointer polling + window move detection | Needs an EWMH-compatible window manager (GNOME, KDE, XFCE, etc.) |
| Linux (Wayland) | ❌ | ❌ | Wayland does not allow third-party apps to move other apps’ windows; the app shows a degradation notice and only manages X11/XWayland windows |
| macOS 10.15+ | ✅ Accessibility API (`AXUIElement`) | ✅ Global pointer events + `CGWindowList` | Requires Accessibility permission in System Settings → Privacy & Security → Accessibility |
| iOS / Android | ❌ | ❌ | Not supported yet — this is a desktop tray application with desktop-only APIs; no mobile project exists in the repository |

On macOS the settings panel shows a **Grant access** button and polls the permission state until Accessibility access is granted.

## Usage

1. Launch `screen-splitter`. The settings panel opens automatically on first run.
2. Pick a monitor tab and choose the layout, number of zones and (for main-area layouts) the ratio. Changes apply live and are saved per monitor.
3. Drag any window on the desktop into a split zone and release. The window snaps to the zone under the pointer and fills it.
4. Use **Screen guides** in the header, **Show guides** on a monitor, or the tray menu item to show/hide the dashed overlays. Pick a monitor’s guide color in the panel to set that monitor’s overlay color.
5. Close the panel to keep the app running in the tray. Click the tray icon or **Open settings** to reopen it, and choose **Quit** to exit.

`Drag window auto-snap` can be turned off in the settings panel or header if you only want visual guides. `Launch at login` in the header starts the app in the background after you sign in.

### Configuration file

- Windows: `%AppData%\screen-splitter\config.json`
- Linux: `$XDG_CONFIG_HOME/screen-splitter/config.json` (default `~/.config/screen-splitter/config.json`)
- macOS: `~/Library/Application Support/screen-splitter/config.json`

The JSON file can be edited manually; layout overrides, guide colors and enabled flags are stored per monitor ID. Saves are atomic.

## Build and development

Requirements: Rust 1.77+ (stable), Cargo, and [`just`](https://github.com/casey/just). On Linux (Debian / Ubuntu), install the Tauri system dependencies first:

```sh
sudo apt-get install -y libwebkit2gtk-4.1-dev libgtk-3-dev libsoup-3.0-dev \
  libayatana-appindicator3-dev librsvg2-dev patchelf libxdo-dev
```

Common tasks:

```sh
just                       # list all tasks
just version-info          # show the version and target that will be stamped into binaries
just run                   # run from source (debug profile)
just dev                   # run from source with verbose RUST_LOG=debug logging
just test                  # cargo test --workspace
just lint                  # cargo fmt --check + cargo clippy -D warnings
just fmt                   # format all Rust sources
just build                 # standalone release binary for the current OS/arch -> dist/
just release               # clean dist/ and build a version-stamped standalone binary
just build-target windows amd64   # target check (native OS only)
just build-all             # build the current host only (desktop apps must be built per OS)
just bundle                # build installers with the Tauri CLI (.msi/.dmg/.deb/.AppImage)
just clean                 # remove dist/
just distclean             # remove dist/ and Cargo target/
just icons                 # regenerate app and tray icons (requires Python + Pillow)
just website               # preview docs/ at http://127.0.0.1:4173
just website 8080          # preview docs/ on a custom port
just VERSION=1.2.3 release # override the version stamped into the binary
```

Notes:

- Tauri desktop apps cannot be cross-compiled between operating systems. Build Windows on Windows, Linux on Linux and macOS on macOS; the GitHub Actions release workflow uses native runners for all six targets.
- `just release` writes version information at compile time via `SCREEN_SPLITTER_VERSION`, derived from `git describe --tags` (fallback `1.1.0` in `justfile`) or `VERSION=...`.
- macOS window control uses an Objective-C bridge (`crates/core/native/darwin.m`) compiled by `cc` in `build.rs`, so Xcode Command Line Tools are required.
- `just bundle` calls `npx tauri build`; the release workflow instead uploads standalone binary archives (`.zip` / `.tar.gz`) to GitHub Releases.
- `just website` runs `scripts/preview_docs.py` and opens `http://127.0.0.1:4173`; use `NO_BROWSER=1 just website` to skip opening a browser.

### Downloads and releases

Prebuilt archives for Windows (amd64 / arm64), Linux (amd64 / arm64) and macOS (amd64 / arm64) are published on [GitHub Releases](https://github.com/freewu/screen-splitter/releases). Tags `vX.Y.Z` trigger `.github/workflows/release.yml`, which runs lint/tests, builds all desktop targets, and uploads the archives to the matching release.

## Project structure

```text
Cargo.toml                     Rust workspace (crates/core + src-tauri)
crates/core/                   UI-independent core library (unit-tested)
  src/model.rs                 Shared types (Rect, Layout, Monitor, WindowInfo, State)
  src/layout.rs                Split algorithms (grid/columns/rows/main-area + ratio)
  src/config.rs                Atomic JSON config load/save and normalization
  src/app.rs                   State aggregation, apply-all, drag-snap logic
  src/platform/                Native window backends (Backend trait)
    windows.rs                 Win32: monitor/window enumeration, icons, SetWindowPos, SetWinEventHook
    linux.rs                   X11: RandR + EWMH window enumeration/move/icons, pointer polling
    macos.rs                   macOS: Accessibility API (AXUIElement) + Cocoa/CGWindowList
  native/darwin.m              Objective-C bridge
src-tauri/                     Tauri v2 desktop shell
  src/lib.rs                   Tray, single instance, window hide/show and IPC commands
  src/guides.rs                Transparent click-through dashed guide overlays (one per monitor)
  tauri.conf.json              Window, bundle and security configuration
  capabilities/                Tauri permissions (main window + guide-* overlays)
  icons/                       App icons (ico/icns/png)
  icons/tray/                  Tray menu icons (32x32 PNG)
ui/                            Embedded static settings panel (index.html / app.js / style.css)
docs/                          Zero-build multilingual website + screenshots/
scripts/gen_icons.py           App and tray icon generator (Python + Pillow)
scripts/preview_docs.py        Local static preview server for docs/
.github/workflows/release.yml  Release matrix and GitHub Release publishing
justfile                       Task runner
```

## Security design

- The settings panel talks to the Rust core directly through Tauri IPC (`invoke`) and scoped commands; there is no local HTTP server and no token endpoint exposed to the network.
- All UI assets are embedded locally with no CDN or external network requests; `tauri.conf.json` does not load remote URLs.
- Native platform calls are isolated in `crates/core/src/platform/`; layout, configuration and snap logic stay platform-independent and testable.

## License

MIT © 2026 bluefrog
