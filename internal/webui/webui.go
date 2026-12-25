// Package webui embeds the settings panel frontend.
package webui

import "embed"

// Files contains the static frontend assets.
//
//go:embed static
var Files embed.FS
