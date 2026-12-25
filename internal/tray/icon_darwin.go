//go:build darwin

package tray

import (
	"fyne.io/systray"

	"github.com/bluefrog/screen-splitter/internal/assets"
)

func setupIcon() {
	systray.SetTemplateIcon(assets.IconTemplate, assets.IconPNG)
	systray.SetTooltip("分屏助手 Screen Splitter")
}
