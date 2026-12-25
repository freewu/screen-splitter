// Package model holds the shared data types used across the application.
package model

// Version is the application version, overridden at build time.
var Version = "dev"

// Rect is an axis-aligned rectangle in virtual-screen pixel coordinates
// (origin at the top-left of the primary monitor).
type Rect struct {
	X int `json:"x"`
	Y int `json:"y"`
	W int `json:"w"`
	H int `json:"h"`
}

// Center returns the center point of the rectangle.
func (r Rect) Center() (int, int) {
	return r.X + r.W/2, r.Y + r.H/2
}

// Contains reports whether the point (x, y) lies inside the rectangle.
func (r Rect) Contains(x, y int) bool {
	return x >= r.X && x < r.X+r.W && y >= r.Y && y < r.Y+r.H
}

// Layout describes how a monitor is split into zones.
type Layout struct {
	// Type is one of: grid, columns, rows, main-left, main-right, main-top, main-bottom.
	Type string `json:"type"`
	// Count is the number of zones, 2..MaxZones.
	Count int `json:"count"`
	// Ratio is used by the main-* layouts: the share of the main zone (0.2..0.8).
	Ratio float64 `json:"ratio,omitempty"`
}

// Zone is a single split region of a monitor.
type Zone struct {
	Index int  `json:"index"`
	Rect  Rect `json:"rect"`
}

// Monitor describes a display and its usable work area.
type Monitor struct {
	ID      string `json:"id"`
	Name    string `json:"name"`
	Primary bool   `json:"primary"`
	// Rect is the usable work area (excludes taskbars, docks and menu bars).
	Rect Rect `json:"rect"`
	// Bounds is the full monitor bounds.
	Bounds Rect    `json:"bounds"`
	Scale  float64 `json:"scale"`
}

// WindowInfo describes a top-level application window that can be snapped.
type WindowInfo struct {
	ID        string `json:"id"`
	Title     string `json:"title"`
	App       string `json:"app"`
	Icon      string `json:"icon,omitempty"` // data: URL
	PID       uint32 `json:"pid"`
	Rect      Rect   `json:"rect"`
	Minimized bool   `json:"minimized"`
}

// MonitorState bundles a monitor with its active layout and computed zones.
type MonitorState struct {
	Monitor
	Layout Layout `json:"layout"`
	Zones  []Zone `json:"zones"`
}

// State is the full snapshot returned by GET /api/state.
type State struct {
	Version     string         `json:"version"`
	Platform    string         `json:"platform"`
	Monitors    []MonitorState `json:"monitors"`
	Windows     []WindowInfo   `json:"windows"`
	SnapOnDrag  bool           `json:"snapOnDrag"`
	Default     Layout         `json:"defaultLayout"`
	Permission  string         `json:"permission"` // ok | needs-accessibility | unsupported
	Notice      string         `json:"notice,omitempty"`
	CanDragSnap bool           `json:"canDragSnap"`
}
