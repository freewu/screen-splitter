package app

import (
	"path/filepath"
	"testing"

	"github.com/bluefrog/screen-splitter/internal/config"
	"github.com/bluefrog/screen-splitter/internal/model"
	"github.com/bluefrog/screen-splitter/internal/platform"
)

type snapCall struct {
	windowID string
	rect     model.Rect
}

type fakeBackend struct {
	monitors []model.Monitor
	windows  []model.WindowInfo
	snapped  []snapCall
	dragCB   func(platform.DragEvent)
	perm     string
	canDrag  bool
	notice   string
}

func (f *fakeBackend) Name() string                          { return "fake" }
func (f *fakeBackend) Monitors() ([]model.Monitor, error)    { return f.monitors, nil }
func (f *fakeBackend) Windows() ([]model.WindowInfo, error)  { return f.windows, nil }
func (f *fakeBackend) WatchDrag(cb func(platform.DragEvent)) { f.dragCB = cb }
func (f *fakeBackend) Permission() string {
	if f.perm == "" {
		return platform.PermOK
	}
	return f.perm
}
func (f *fakeBackend) RequestPermission() {}
func (f *fakeBackend) Notice() string     { return f.notice }
func (f *fakeBackend) CanDragSnap() bool  { return f.canDrag }
func (f *fakeBackend) Snap(id string, r model.Rect) error {
	f.snapped = append(f.snapped, snapCall{windowID: id, rect: r})
	return nil
}

func newTestApp(t *testing.T) (*App, *fakeBackend) {
	t.Helper()
	store, err := config.Load(filepath.Join(t.TempDir(), "config.json"))
	if err != nil {
		t.Fatalf("load config: %v", err)
	}
	backend := &fakeBackend{
		canDrag: true,
		monitors: []model.Monitor{{
			ID:      "m1",
			Name:    "Display 1",
			Primary: true,
			Rect:    model.Rect{X: 0, Y: 0, W: 1920, H: 1040},
			Bounds:  model.Rect{X: 0, Y: 0, W: 1920, H: 1080},
			Scale:   1,
		}},
		windows: []model.WindowInfo{{ID: "w1", Title: "Demo", App: "demo"}},
	}
	return New(store, backend), backend
}

func TestStateDefaults(t *testing.T) {
	a, _ := newTestApp(t)
	st := a.State()
	if len(st.Monitors) != 1 {
		t.Fatalf("monitors = %d, want 1", len(st.Monitors))
	}
	m := st.Monitors[0]
	if m.Layout.Type != "grid" || m.Layout.Count != 4 || len(m.Zones) != 4 {
		t.Fatalf("unexpected default layout: %+v", m.Layout)
	}
	if len(st.Windows) != 1 || !st.SnapOnDrag || st.Permission != platform.PermOK || !st.CanDragSnap {
		t.Fatalf("unexpected state: %+v", st)
	}
}

func TestPermissionHidesWindows(t *testing.T) {
	a, backend := newTestApp(t)
	backend.perm = platform.PermNeedsAccessibility
	st := a.State()
	if st.Permission != platform.PermNeedsAccessibility {
		t.Fatalf("permission = %q", st.Permission)
	}
	if len(st.Windows) != 0 {
		t.Fatalf("windows should be hidden without permission, got %d", len(st.Windows))
	}
}

func TestSetLayoutAndApplyAll(t *testing.T) {
	a, _ := newTestApp(t)
	ms, err := a.SetLayout("m1", model.Layout{Type: "main-left", Count: 3, Ratio: 0.65})
	if err != nil {
		t.Fatalf("SetLayout: %v", err)
	}
	if ms.Layout.Type != "main-left" || ms.Layout.Count != 3 || len(ms.Zones) != 3 {
		t.Fatalf("unexpected monitor state: %+v", ms)
	}
	if ms.Zones[0].Rect.W != int(1920*0.65) {
		t.Fatalf("main zone width = %d, want %d", ms.Zones[0].Rect.W, int(1920*0.65))
	}
	// Invalid layouts are rejected.
	if _, err := a.SetLayout("m1", model.Layout{Type: "bogus", Count: 1}); err == nil {
		t.Fatal("expected error for invalid layout")
	}
	if _, err := a.SetLayout("", model.Layout{Type: "grid", Count: 4}); err == nil {
		t.Fatal("expected error for missing monitor id")
	}
	if _, err := a.SetLayout("nope", model.Layout{Type: "grid", Count: 4}); err == nil {
		t.Fatal("expected error for unknown monitor")
	}

	monitors, def, err := a.ApplyAll(model.Layout{Type: "columns", Count: 2})
	if err != nil {
		t.Fatalf("ApplyAll: %v", err)
	}
	if def.Type != "columns" || def.Count != 2 {
		t.Fatalf("default layout = %+v", def)
	}
	if len(monitors) != 1 || monitors[0].Layout.Type != "columns" || len(monitors[0].Zones) != 2 {
		t.Fatalf("monitor after apply-all = %+v", monitors)
	}
	// Overrides are cleared, so the default applies.
	cfg := a.cfg.Snapshot()
	if len(cfg.Monitors) != 0 {
		t.Fatalf("monitor overrides not cleared: %+v", cfg.Monitors)
	}
}

func TestSnapWindow(t *testing.T) {
	a, backend := newTestApp(t)
	ms, err := a.SetLayout("m1", model.Layout{Type: "columns", Count: 2})
	if err != nil {
		t.Fatalf("SetLayout: %v", err)
	}
	if err := a.SnapWindow("w1", "m1", 1); err != nil {
		t.Fatalf("SnapWindow: %v", err)
	}
	if len(backend.snapped) != 1 {
		t.Fatalf("snapped calls = %d, want 1", len(backend.snapped))
	}
	got := backend.snapped[0]
	if got.windowID != "w1" || got.rect != ms.Zones[1].Rect {
		t.Fatalf("snap = %+v, want zone 1 %+v", got, ms.Zones[1].Rect)
	}
	if err := a.SnapWindow("w1", "m1", 5); err == nil {
		t.Fatal("expected out-of-range error")
	}
	if err := a.SnapWindow("", "m1", 0); err == nil {
		t.Fatal("expected missing window error")
	}
	if err := a.SnapWindow("w1", "missing", 0); err == nil {
		t.Fatal("expected missing monitor error")
	}
}

func TestHandleDragSnapsToZone(t *testing.T) {
	a, backend := newTestApp(t)
	a.StartDragWatch()
	if backend.dragCB == nil {
		t.Fatal("WatchDrag callback not registered")
	}
	// Default layout for 1920x1040 is a 2x2 grid. Drop the window's center in
	// the bottom-right zone.
	ms := a.State().Monitors[0]
	target := ms.Zones[3].Rect
	ev := platform.DragEvent{
		WindowID: "w1",
		Rect:     model.Rect{X: target.X + 40, Y: target.Y + 40, W: target.W - 80, H: target.H - 80},
	}
	backend.dragCB(ev)
	if len(backend.snapped) != 1 {
		t.Fatalf("snapped calls = %d, want 1", len(backend.snapped))
	}
	if backend.snapped[0].rect != target {
		t.Fatalf("snap rect = %+v, want %+v", backend.snapped[0].rect, target)
	}

	// Already filling the zone: no redundant snap.
	backend.snapped = nil
	backend.dragCB(platform.DragEvent{
		WindowID: "w1",
		Rect:     model.Rect{X: target.X + 1, Y: target.Y, W: target.W, H: target.H},
	})
	if len(backend.snapped) != 0 {
		t.Fatalf("expected no redundant snap, got %d", len(backend.snapped))
	}

	// Disabled toggle stops auto-snapping.
	if err := a.SetSnapOnDrag(false); err != nil {
		t.Fatalf("SetSnapOnDrag: %v", err)
	}
	backend.dragCB(ev)
	if len(backend.snapped) != 0 {
		t.Fatalf("expected no snap when disabled, got %d", len(backend.snapped))
	}
}

func TestSettingsURL(t *testing.T) {
	a, _ := newTestApp(t)
	if a.SettingsURL() != "" {
		t.Fatal("expected empty URL before server info")
	}
	a.SetServerInfo("http://127.0.0.1:1234", "tok")
	if got := a.SettingsURL(); got != "http://127.0.0.1:1234/?t=tok" {
		t.Fatalf("SettingsURL = %q", got)
	}
}
