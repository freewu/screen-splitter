// Package app coordinates the backend, the persisted configuration and the
// HTTP API used by the settings panel.
package app

import (
	"errors"
	"fmt"
	"log"
	"sync"

	"github.com/bluefrog/screen-splitter/internal/config"
	"github.com/bluefrog/screen-splitter/internal/layout"
	"github.com/bluefrog/screen-splitter/internal/model"
	"github.com/bluefrog/screen-splitter/internal/openurl"
	"github.com/bluefrog/screen-splitter/internal/platform"
)

// App is the central controller.
type App struct {
	cfg     *config.Store
	backend platform.Backend

	snapMu sync.Mutex // serializes snapping / drag handling

	mu      sync.RWMutex
	baseURL string
	token   string
}

// New creates an App.
func New(cfg *config.Store, backend platform.Backend) *App {
	return &App{cfg: cfg, backend: backend}
}

// Backend exposes the platform backend (used by the HTTP server for
// permission requests).
func (a *App) Backend() platform.Backend { return a.backend }

// Config exposes the config store path for diagnostics.
func (a *App) ConfigPath() string { return a.cfg.Path() }

// SetServerInfo records the local settings URL and auth token.
func (a *App) SetServerInfo(baseURL, token string) {
	a.mu.Lock()
	a.baseURL = baseURL
	a.token = token
	a.mu.Unlock()
}

// SettingsURL returns the URL that opens the settings panel.
func (a *App) SettingsURL() string {
	a.mu.RLock()
	defer a.mu.RUnlock()
	if a.baseURL == "" {
		return ""
	}
	return a.baseURL + "/?t=" + a.token
}

// OpenSettings opens the settings panel in the default browser.
func (a *App) OpenSettings() error {
	u := a.SettingsURL()
	if u == "" {
		return errors.New("设置服务尚未就绪")
	}
	return openurl.Open(u)
}

// StartDragWatch begins listening for user window drags.
func (a *App) StartDragWatch() {
	a.backend.WatchDrag(a.handleDrag)
}

// layoutFor returns the effective layout for a monitor.
func layoutFor(cfg config.Config, monitorID string) model.Layout {
	if l, ok := cfg.Monitors[monitorID]; ok {
		if n, err := layout.Normalize(l); err == nil {
			return n
		}
	}
	if l, err := layout.Normalize(cfg.Default); err == nil {
		return l
	}
	return layout.Default()
}

func (a *App) buildMonitors(cfg config.Config) ([]model.MonitorState, error) {
	monitors, err := a.backend.Monitors()
	if err != nil {
		return nil, err
	}
	out := make([]model.MonitorState, 0, len(monitors))
	for _, m := range monitors {
		l := layoutFor(cfg, m.ID)
		out = append(out, model.MonitorState{
			Monitor: m,
			Layout:  l,
			Zones:   layout.Zones(l, m.Rect),
		})
	}
	return out, nil
}

// State returns the full snapshot for the settings panel.
func (a *App) State() model.State {
	cfg := a.cfg.Snapshot()
	st := model.State{
		Version:     model.Version,
		Platform:    a.backend.Name(),
		SnapOnDrag:  cfg.SnapOnDrag,
		Default:     cfg.Default,
		Permission:  a.backend.Permission(),
		Notice:      a.backend.Notice(),
		CanDragSnap: a.backend.CanDragSnap(),
	}
	monitors, err := a.buildMonitors(cfg)
	if err != nil {
		st.Notice = joinNotice(st.Notice, err.Error())
	} else {
		st.Monitors = monitors
	}
	if st.Permission == platform.PermOK {
		if wins, err := a.backend.Windows(); err == nil {
			st.Windows = wins
		} else {
			st.Notice = joinNotice(st.Notice, err.Error())
		}
	}
	return st
}

// Windows returns the current top-level windows and permission state.
func (a *App) Windows() ([]model.WindowInfo, string, error) {
	perm := a.backend.Permission()
	if perm != platform.PermOK {
		return nil, perm, nil
	}
	wins, err := a.backend.Windows()
	return wins, perm, err
}

// SetLayout stores a layout override for one monitor and returns its zones.
func (a *App) SetLayout(monitorID string, l model.Layout) (model.MonitorState, error) {
	if monitorID == "" {
		return model.MonitorState{}, errors.New("缺少屏幕标识")
	}
	nl, err := layout.Normalize(l)
	if err != nil {
		return model.MonitorState{}, err
	}
	if err := a.cfg.Update(func(c *config.Config) error {
		c.Monitors[monitorID] = nl
		return nil
	}); err != nil {
		return model.MonitorState{}, err
	}
	cfg := a.cfg.Snapshot()
	monitors, err := a.buildMonitors(cfg)
	if err != nil {
		return model.MonitorState{}, err
	}
	for _, m := range monitors {
		if m.ID == monitorID {
			return m, nil
		}
	}
	return model.MonitorState{}, fmt.Errorf("未找到屏幕: %s", monitorID)
}

// ApplyAll sets the layout for all monitors and clears overrides.
func (a *App) ApplyAll(l model.Layout) ([]model.MonitorState, model.Layout, error) {
	nl, err := layout.Normalize(l)
	if err != nil {
		return nil, model.Layout{}, err
	}
	if err := a.cfg.Update(func(c *config.Config) error {
		c.Default = nl
		c.Monitors = map[string]model.Layout{}
		return nil
	}); err != nil {
		return nil, model.Layout{}, err
	}
	monitors, err := a.buildMonitors(a.cfg.Snapshot())
	if err != nil {
		return nil, nl, err
	}
	return monitors, nl, nil
}

// SetSnapOnDrag toggles automatic snapping while dragging windows.
func (a *App) SetSnapOnDrag(enabled bool) error {
	return a.cfg.Update(func(c *config.Config) error {
		c.SnapOnDrag = enabled
		return nil
	})
}

// SnapWindow moves the given window into a zone of a monitor.
func (a *App) SnapWindow(windowID, monitorID string, zoneIndex int) error {
	if windowID == "" {
		return errors.New("缺少窗口标识")
	}
	a.snapMu.Lock()
	defer a.snapMu.Unlock()
	monitors, err := a.backend.Monitors()
	if err != nil {
		return err
	}
	cfg := a.cfg.Snapshot()
	var target *model.Monitor
	for i := range monitors {
		if monitors[i].ID == monitorID {
			target = &monitors[i]
			break
		}
	}
	if target == nil {
		return fmt.Errorf("未找到屏幕: %s", monitorID)
	}
	l := layoutFor(cfg, target.ID)
	zones := layout.Zones(l, target.Rect)
	if zoneIndex < 0 || zoneIndex >= len(zones) {
		return fmt.Errorf("分屏序号超出范围: %d", zoneIndex)
	}
	log.Printf("snap: window=%s monitor=%s zone=%d rect=%+v", windowID, monitorID, zoneIndex, zones[zoneIndex].Rect)
	if err := a.backend.Snap(windowID, zones[zoneIndex].Rect); err != nil {
		log.Printf("snap failed: %v", err)
		return err
	}
	return nil
}

// handleDrag snaps a window after the user finished dragging it, based on the
// position of the window's center point.
func (a *App) handleDrag(ev platform.DragEvent) {
	cfg := a.cfg.Snapshot()
	if !cfg.SnapOnDrag {
		return
	}
	a.snapMu.Lock()
	defer a.snapMu.Unlock()
	monitors, err := a.backend.Monitors()
	if err != nil {
		return
	}
	cx, cy := ev.Rect.Center()
	for _, m := range monitors {
		if !m.Bounds.Contains(cx, cy) && !m.Rect.Contains(cx, cy) {
			continue
		}
		l := layoutFor(cfg, m.ID)
		zones := layout.Zones(l, m.Rect)
		zi := layout.ZoneAt(zones, cx, cy)
		if zi < 0 {
			return
		}
		target := zones[zi].Rect
		if nearlyEqual(ev.Rect, target, 3) {
			return
		}
		log.Printf("drag-snap: window=%s monitor=%s zone=%d rect=%+v", ev.WindowID, m.ID, zi, target)
		if err := a.backend.Snap(ev.WindowID, target); err != nil {
			log.Printf("drag-snap failed: %v", err)
		}
		return
	}
}

func nearlyEqual(a, b model.Rect, tol int) bool {
	d := abs(a.X-b.X) + abs(a.Y-b.Y) + abs(a.W-b.W) + abs(a.H-b.H)
	return d <= tol*4
}

func abs(v int) int {
	if v < 0 {
		return -v
	}
	return v
}

func joinNotice(a, b string) string {
	if a == "" {
		return b
	}
	if b == "" || a == b {
		return a
	}
	return a + "；" + b
}
