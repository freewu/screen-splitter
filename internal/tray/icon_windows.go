//go:build windows

package tray

import (
	"fyne.io/systray"

	"github.com/bluefrog/screen-splitter/internal/assets"
)

func setupIcon() {
	systray.SetIcon(assets.IconICO)
	systray.SetTooltip("分屏助手 Screen Splitter")
}
