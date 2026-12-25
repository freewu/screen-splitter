# screen-splitter task runner
# Usage: just            (list tasks)
#        just dev        (debug/develop the app on the current OS)
#        just build      (standalone binary for the current OS/arch)
#        just release    (standalone release binary for the current OS/arch)
#        just build-all  (cross-compile every supported target)
#        just VERSION=1.2.3 release  (custom version stamp)

version := env("VERSION", `git describe --tags --dirty 2>/dev/null || echo 0.1.0`)
os_name := os()
arch_name := arch()
goarch := if arch_name == "x86_64" { "amd64" } else if arch_name == "aarch64" { "arm64" } else { arch_name }
exe := if os_name == "windows" { ".exe" } else { "" }
bin := "dist/screen-splitter" + exe
pkg := "github.com/bluefrog/screen-splitter/internal/model"
ldflags := "-s -w -X " + pkg + ".Version=" + version

# List available tasks
default:
    @just --list

# Print the version that will be stamped into binaries
version-info:
    @echo "{{version}} ({{os_name}}/{{arch_name}})"

# Run the app from source (first run opens the settings panel)
run:
    go run ./cmd/screen-splitter

# Develop/debug the app on the current OS (verbose logs, auto-open panel, Delve when installed)
dev:
    #!/usr/bin/env sh
    set -eu
    echo "dev mode: {{os_name}}/{{goarch}} ({{version}})"
    if command -v dlv >/dev/null 2>&1; then
        echo "using delve: dlv debug ./cmd/screen-splitter -- -dev"
        exec dlv debug ./cmd/screen-splitter -- -dev
    fi
    echo "delve (dlv) not found; running with verbose logs: go run ./cmd/screen-splitter -dev"
    echo "tip: install delve for step debugging: go install github.com/go-delve/delve/cmd/dlv@latest"
    exec go run ./cmd/screen-splitter -dev

# Run all tests
test:
    go test ./...

# Run go vet and check formatting
lint:
    go vet ./...
    @unformatted="$(gofmt -l .)"; if [ -n "$unformatted" ]; then echo "gofmt needed for:"; echo "$unformatted"; exit 1; fi

# Format all Go sources
fmt:
    gofmt -w .

# Tidy go.mod / go.sum
tidy:
    go mod tidy

# Regenerate embedded tray icons (requires Python + Pillow)
icons:
    python tools/gen_icons.py

# Build a standalone binary for the current OS/arch into dist/
build:
    #!/usr/bin/env sh
    set -eu
    mkdir -p dist
    cgo=0
    gui=""
    if [ "{{os_name}}" = "darwin" ]; then cgo=1; fi
    if [ "{{os_name}}" = "windows" ]; then gui=" -H=windowsgui"; fi
    CGO_ENABLED=$cgo go build -trimpath \
        -ldflags "{{ldflags}}$gui" \
        -o "{{bin}}" ./cmd/screen-splitter
    echo "built {{bin}} ({{version}})"

# Build a standalone binary for one target: just build-target <windows|linux|darwin> <amd64|arm64>
build-target target_os target_arch:
    #!/usr/bin/env sh
    set -eu
    mkdir -p dist
    ext=""
    gui=""
    cgo=0
    if [ "{{target_os}}" = "windows" ]; then ext=".exe"; gui=" -H=windowsgui"; fi
    if [ "{{target_os}}" = "darwin" ]; then
        cgo=1
        if [ "{{os_name}}" != "darwin" ]; then
            echo "error: darwin builds require macOS (Objective-C / Accessibility framework)" >&2
            exit 1
        fi
    fi
    out="dist/screen-splitter-{{target_os}}-{{target_arch}}$ext"
    GOOS={{target_os}} GOARCH={{target_arch}} CGO_ENABLED=$cgo go build -trimpath \
        -ldflags "{{ldflags}}$gui" \
        -o "$out" ./cmd/screen-splitter
    echo "built $out ({{version}})"

# Build a standalone release executable for the current OS/arch into dist/
release: clean
    @just build-target {{os_name}} {{goarch}}
    @echo "release ready: dist/screen-splitter-{{os_name}}-{{goarch}}{{exe}} ({{version}})"

# Cross-compile standalone binaries for all targets buildable on this host
build-all:
    #!/usr/bin/env sh
    set -eu
    for target in "windows amd64" "windows arm64" "linux amd64" "linux arm64"; do
        set -- $target
        just build-target "$1" "$2"
    done
    if [ "{{os_name}}" = "darwin" ]; then
        just build-target darwin amd64
        just build-target darwin arm64
    else
        echo "note: skipping darwin targets (must be built on macOS)"
    fi

# Install into $GOBIN / $GOPATH/bin
install:
    #!/usr/bin/env sh
    set -eu
    cgo=0
    if [ "{{os_name}}" = "darwin" ]; then cgo=1; fi
    CGO_ENABLED=$cgo go install -trimpath -ldflags "{{ldflags}}" ./cmd/screen-splitter

# Remove build outputs
clean:
    rm -rf dist
