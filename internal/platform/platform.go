// Package platform contains the native, per-OS implementations for listing
// monitors and windows, snapping windows into rectangles and detecting window
// drags. Each supported OS provides a New() Backend.
package platform

import "github.com/bluefrog/screen-splitter/internal/model"

// DragEvent is emitted when the user finishes dragging or resizing an
// application window with the mouse.
type DragEvent struct {
	// WindowID identifies the dragged window using the same format that
	// Windows() and Snap() use.
	WindowID string
	// Rect is the window's rectangle after the drag finished.
	Rect model.Rect
}

// Permission values returned by Backend.Permission.
const (
	PermOK                 = "ok"
	PermNeedsAccessibility = "needs-accessibility"
	PermUnsupported        = "unsupported"
)

// Backend is the native window-management implementation of an OS.
type Backend interface {
	// Name returns the platform identifier: windows, darwin or linux.
	Name() string
	// Monitors lists connected displays with their work areas.
	Monitors() ([]model.Monitor, error)
	// Windows lists visible top-level application windows.
	Windows() ([]model.WindowInfo, error)
	// Snap moves and resizes the window identified by windowID so that it
	// fills rect completely.
	Snap(windowID string, rect model.Rect) error
	// WatchDrag starts observing window drags. cb is called from a background
	// goroutine whenever a user drag completes. WatchDrag returns immediately.
	WatchDrag(cb func(DragEvent))
	// Permission reports whether the process has the OS permissions it needs.
	Permission() string
	// RequestPermission asks the OS to grant missing permissions (e.g. macOS
	// Accessibility). It is a no-op on other platforms.
	RequestPermission()
	// Notice returns a user-facing limitation hint for the current session
	// (e.g. Wayland does not allow moving foreign windows), or "".
	Notice() string
	// CanDragSnap reports whether watching physical window drags is supported.
	CanDragSnap() bool
}
