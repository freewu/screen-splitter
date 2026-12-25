// Package assets embeds the application icons.
package assets

import _ "embed"

// IconICO is the Windows tray icon (.ico).
//
//go:embed icon.ico
var IconICO []byte

// IconPNG is the color application icon (Linux tray, web UI).
//
//go:embed icon64.png
var IconPNG []byte

// IconPNG256 is the large color icon.
//
//go:embed icon.png
var IconPNG256 []byte

// IconTemplate is the monochrome macOS menu-bar template icon.
//
//go:embed icon_template.png
var IconTemplate []byte
