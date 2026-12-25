// Package layout computes split-screen zone rectangles.
package layout

import (
	"errors"
	"math"

	"github.com/bluefrog/screen-splitter/internal/model"
)

const (
	MinZones = 2
	MaxZones = 16
)

// Types lists all supported layout types.
var Types = []string{"grid", "columns", "rows", "main-left", "main-right", "main-top", "main-bottom"}

// Default returns the default layout.
func Default() model.Layout {
	return model.Layout{Type: "grid", Count: 4, Ratio: 0.6}
}

// Normalize validates and clamps a layout, filling in defaults.
func Normalize(l model.Layout) (model.Layout, error) {
	valid := false
	for _, t := range Types {
		if t == l.Type {
			valid = true
			break
		}
	}
	if l.Type == "" {
		l.Type = "grid"
		valid = true
	}
	if !valid {
		return l, errors.New("未知的分屏方式: " + l.Type)
	}
	if l.Count == 0 {
		l.Count = 4
	}
	if l.Count < MinZones {
		l.Count = MinZones
	}
	if l.Count > MaxZones {
		l.Count = MaxZones
	}
	if l.Ratio < 0.2 {
		l.Ratio = 0.2
	}
	if l.Ratio > 0.8 {
		l.Ratio = 0.8
	}
	if math.IsNaN(l.Ratio) || math.IsInf(l.Ratio, 0) {
		l.Ratio = 0.6
	}
	return l, nil
}

// NeedsRatio reports whether the layout type uses the main-area ratio.
func NeedsRatio(t string) bool {
	switch t {
	case "main-left", "main-right", "main-top", "main-bottom":
		return true
	}
	return false
}

// Zones computes pixel rectangles for every zone of the layout inside area.
func Zones(l model.Layout, area model.Rect) []model.Zone {
	l, _ = Normalize(l)
	n := l.Count
	if area.W < 1 || area.H < 1 {
		return nil
	}
	var rects []model.Rect
	switch l.Type {
	case "columns":
		rects = columns(area, n)
	case "rows":
		rects = rows(area, n)
	case "main-left":
		rects = mainLeft(area, n, l.Ratio)
	case "main-right":
		rects = mainRight(area, n, l.Ratio)
	case "main-top":
		rects = mainTop(area, n, l.Ratio)
	case "main-bottom":
		rects = mainBottom(area, n, l.Ratio)
	default: // grid
		rects = grid(area, n)
	}
	zones := make([]model.Zone, 0, len(rects))
	for i, r := range rects {
		zones = append(zones, model.Zone{Index: i, Rect: r})
	}
	return zones
}

type span struct{ start, length int }

// spans divides total length into n proportional integer spans with no gaps or overlaps.
func spans(origin, total, n int) []span {
	if n <= 0 {
		return nil
	}
	res := make([]span, n)
	for i := 0; i < n; i++ {
		a := origin + total*i/n
		b := origin + total*(i+1)/n
		res[i] = span{a, b - a}
	}
	return res
}

func columns(area model.Rect, n int) []model.Rect {
	xs := spans(area.X, area.W, n)
	out := make([]model.Rect, n)
	for i, s := range xs {
		out[i] = model.Rect{X: s.start, Y: area.Y, W: s.length, H: area.H}
	}
	return out
}

func rows(area model.Rect, n int) []model.Rect {
	ys := spans(area.Y, area.H, n)
	out := make([]model.Rect, n)
	for i, s := range ys {
		out[i] = model.Rect{X: area.X, Y: s.start, W: area.W, H: s.length}
	}
	return out
}

func grid(area model.Rect, n int) []model.Rect {
	rowsN, colsN := bestGrid(n, float64(area.W)/float64(area.H))
	ys := spans(area.Y, area.H, rowsN)
	out := make([]model.Rect, 0, n)
	remaining := n
	for r := 0; r < rowsN; r++ {
		cells := colsN
		if remaining < cells {
			cells = remaining
		}
		if cells <= 0 {
			break
		}
		// The last (possibly partial) row stretches its cells across the full width.
		xs := spans(area.X, area.W, cells)
		for _, s := range xs {
			out = append(out, model.Rect{X: s.start, Y: ys[r].start, W: s.length, H: ys[r].length})
		}
		remaining -= cells
	}
	return out
}

// bestGrid picks the row/column count for n zones that keeps cells closest to
// the screen aspect ratio, with a penalty for leaving gaps in the last row.
func bestGrid(n int, aspect float64) (rowsN, colsN int) {
	if aspect <= 0 {
		aspect = 16.0 / 9.0
	}
	bestCost := math.Inf(1)
	rowsN, colsN = 1, n
	for r := 1; r <= n; r++ {
		c := (n + r - 1) / r
		if c < 1 {
			c = 1
		}
		waste := float64(r*c - n)
		// Target cell aspect ratio of 1: cellW/cellH = aspect * r / c.
		cellAspect := aspect * float64(r) / float64(c)
		cost := math.Abs(math.Log(cellAspect)) + 0.4*waste
		if cost < bestCost-1e-9 {
			bestCost = cost
			rowsN, colsN = r, c
		}
	}
	return rowsN, colsN
}

func mainLeft(area model.Rect, n int, ratio float64) []model.Rect {
	mainW := int(math.Round(float64(area.W) * ratio))
	if mainW < 1 {
		mainW = 1
	}
	if mainW > area.W-1 {
		mainW = area.W - 1
	}
	side := rows(model.Rect{X: area.X + mainW, Y: area.Y, W: area.W - mainW, H: area.H}, n-1)
	out := make([]model.Rect, 0, n)
	out = append(out, model.Rect{X: area.X, Y: area.Y, W: mainW, H: area.H})
	out = append(out, side...)
	return out
}

func mainRight(area model.Rect, n int, ratio float64) []model.Rect {
	mainW := int(math.Round(float64(area.W) * ratio))
	if mainW < 1 {
		mainW = 1
	}
	if mainW > area.W-1 {
		mainW = area.W - 1
	}
	side := rows(model.Rect{X: area.X, Y: area.Y, W: area.W - mainW, H: area.H}, n-1)
	out := make([]model.Rect, 0, n)
	out = append(out, side...)
	out = append(out, model.Rect{X: area.X + area.W - mainW, Y: area.Y, W: mainW, H: area.H})
	return out
}

func mainTop(area model.Rect, n int, ratio float64) []model.Rect {
	mainH := int(math.Round(float64(area.H) * ratio))
	if mainH < 1 {
		mainH = 1
	}
	if mainH > area.H-1 {
		mainH = area.H - 1
	}
	bottom := columns(model.Rect{X: area.X, Y: area.Y + mainH, W: area.W, H: area.H - mainH}, n-1)
	out := make([]model.Rect, 0, n)
	out = append(out, model.Rect{X: area.X, Y: area.Y, W: area.W, H: mainH})
	out = append(out, bottom...)
	return out
}

// ZoneAt returns the index of the zone containing the point, or -1.
func ZoneAt(zones []model.Zone, x, y int) int {
	for _, z := range zones {
		if z.Rect.Contains(x, y) {
			return z.Index
		}
	}
	return -1
}

// MonitorAt returns the index of the monitor containing the point, or -1.
func MonitorAt(monitors []model.Monitor, x, y int) int {
	for i, m := range monitors {
		if m.Rect.Contains(x, y) || m.Bounds.Contains(x, y) {
			return i
		}
	}
	return -1
}

func mainBottom(area model.Rect, n int, ratio float64) []model.Rect {
	mainH := int(math.Round(float64(area.H) * ratio))
	if mainH < 1 {
		mainH = 1
	}
	if mainH > area.H-1 {
		mainH = area.H - 1
	}
	top := columns(model.Rect{X: area.X, Y: area.Y, W: area.W, H: area.H - mainH}, n-1)
	out := make([]model.Rect, 0, n)
	out = append(out, top...)
	out = append(out, model.Rect{X: area.X, Y: area.Y + area.H - mainH, W: area.W, H: mainH})
	return out
}
