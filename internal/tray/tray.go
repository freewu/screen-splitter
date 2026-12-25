// Package tray manages the system tray icon and menu.
package tray

import (
	"sync"

	"fyne.io/systray"
)

// Callbacks are invoked from the tray menu.
type Callbacks struct {
	// OnOpen is called when the user opens the settings panel (menu item or
	// clicking the tray icon).
	OnOpen func()
	// OnQuit is called once when the user asks to quit.
	OnQuit func()
	// OnReady is called once the tray icon and menu have been created.
	OnReady func()
}

// Run starts the tray event loop. It blocks until the tray is quit.
func Run(cb Callbacks) {
	var quitOnce sync.Once
	notifyQuit := func() {
		quitOnce.Do(func() {
			if cb.OnQuit != nil {
				cb.OnQuit()
			}
		})
	}

	systray.Run(func() {
		setupIcon()
		openItem := systray.AddMenuItem("打开设置面板", "打开分屏与窗口管理面板")
		systray.AddSeparator()
		quitItem := systray.AddMenuItem("退出", "退出分屏助手")

		if cb.OnOpen != nil {
			systray.SetOnTapped(cb.OnOpen)
		}
		go func() {
			for {
				select {
				case <-openItem.ClickedCh:
					if cb.OnOpen != nil {
						cb.OnOpen()
					}
				case <-quitItem.ClickedCh:
					notifyQuit()
					systray.Quit()
					return
				}
			}
		}()
		if cb.OnReady != nil {
			cb.OnReady()
		}
	}, notifyQuit)
}
