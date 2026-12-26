# screen-splitter task runner (Rust + Tauri)
# Usage: just            (list tasks)
#        just dev        (run the app from source on the current OS)
#        just test       (run workspace unit tests)
#        just lint       (cargo fmt --check + clippy)
#        just build      (standalone release binary for the current OS/arch)
#        just release    (standalone release binary with version stamp)
#        just bundle     (Tauri installers/packages for the current OS via the Tauri CLI)
#        just website    (preview the docs/ website at http://127.0.0.1:4173)
#        just VERSION=1.2.3 release  (custom version stamp)

version := env("VERSION", `git describe --tags --dirty 2>/dev/null || echo 1.0.0`)
os_name := os()
arch_name := arch()
exe := if os_name == "windows" { ".exe" } else { "" }
bin := "dist/screen-splitter" + exe
arch_label := if arch_name == "aarch64" { "arm64" } else if arch_name == "x86_64" { "amd64" } else { arch_name }
triple := if os_name == "windows" {
    if arch_name == "x86_64" { "x86_64-pc-windows-msvc" } else if arch_name == "aarch64" { "aarch64-pc-windows-msvc" } else { arch_name }
} else if os_name == "linux" {
    if arch_name == "x86_64" { "x86_64-unknown-linux-gnu" } else if arch_name == "aarch64" { "aarch64-unknown-linux-gnu" } else { arch_name }
} else if os_name == "macos" {
    if arch_name == "x86_64" { "x86_64-apple-darwin" } else if arch_name == "aarch64" { "aarch64-apple-darwin" } else { arch_name }
} else {
    arch_name
}

# List available tasks
default:
    @just --list

# Print the version and target that will be stamped into binaries
version-info:
    @echo "{{version}} ({{os_name}}/{{arch_name}} -> {{triple}})"

# Run the app from source (debug profile)
run:
    cargo run --package screen-splitter

# Development mode: run the app from source with verbose logs
dev:
    RUST_LOG=debug cargo run --package screen-splitter

# Run all workspace tests
test:
    cargo test --workspace

# Check formatting and run clippy (warnings are errors)
lint:
    cargo fmt --all -- --check
    cargo clippy --workspace --all-targets -- -D warnings

# Format all Rust sources
fmt:
    cargo fmt --all

# Regenerate application icons and tray menu icons (requires Python + Pillow)
icons:
    python scripts/gen_icons.py

# Preview the docs website locally (default http://127.0.0.1:4173)
website port="4173":
    #!/usr/bin/env sh
    set -eu
    py=""
    if command -v python3 >/dev/null 2>&1 && python3 --version >/dev/null 2>&1; then
        py=python3
    elif command -v python >/dev/null 2>&1 && python --version >/dev/null 2>&1; then
        py=python
    fi
    if [ -z "$py" ]; then
        echo "error: Python 3 is required to preview the docs website" >&2
        exit 1
    fi
    exec "$py" scripts/preview_docs.py docs "{{port}}"

# Build a standalone release binary for the current OS/arch into dist/
build:
    #!/usr/bin/env sh
    set -eu
    just build-target {{os_name}} {{arch_name}}

# Build a standalone release binary for one target: just build-target <windows|linux|macos> <amd64|arm64|native>
build-target target_os target_arch:
    #!/usr/bin/env sh
    set -eu
    mkdir -p dist
    host_arch="{{arch_label}}"
    if [ "{{target_os}}" != "{{os_name}}" ]; then
        echo "error: cross-compiling the Tauri desktop app is not supported; build {{target_os}} on a {{target_os}} host (or use the GitHub Actions release workflow)" >&2
        exit 1
    fi
    if [ "{{target_arch}}" != "native" ] && [ "{{target_arch}}" != "$host_arch" ] && [ "{{target_arch}}" != "{{arch_name}}" ]; then
        echo "error: target arch {{target_arch}} does not match host {{arch_name}}; cross-arch builds are not supported" >&2
        exit 1
    fi
    ext=""
    if [ "{{target_os}}" = "windows" ]; then ext=".exe"; fi
    out="dist/screen-splitter-{{target_os}}-${host_arch}${ext}"
    ver="{{version}}"
    ver="${ver#v}"
    SCREEN_SPLITTER_VERSION="$ver" cargo build --release --locked --package screen-splitter
    cp "target/release/screen-splitter{{exe}}" "$out"
    echo "built $out ($ver)"

# Build a standalone release binary with version stamp for the current OS/arch into dist/
release: clean
    @just build-target {{os_name}} {{arch_name}}
    @echo "release ready: dist/screen-splitter-{{os_name}}-{{arch_label}}{{exe}} ({{version}})"

# Build for the current host (desktop Tauri apps must be built natively per OS)
build-all:
    @echo "note: Tauri desktop builds must run on each target OS; building current host ({{os_name}}/{{arch_label}}) only."
    @just build

# Build installers/bundles (.msi/.exe, .dmg, .deb/.AppImage) with the Tauri CLI
bundle:
    npx tauri build

# Remove standalone build outputs
clean:
    rm -rf dist

# Remove all Cargo build outputs as well
distclean: clean
    cargo clean
