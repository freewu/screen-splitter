package server

import (
	"bytes"
	"encoding/json"
	"io"
	"net/http"
	"path/filepath"
	"strings"
	"testing"

	"github.com/bluefrog/screen-splitter/internal/app"
	"github.com/bluefrog/screen-splitter/internal/config"
	"github.com/bluefrog/screen-splitter/internal/model"
	"github.com/bluefrog/screen-splitter/internal/platform"
)

type fakeBackend struct {
	monitors []model.Monitor
	windows  []model.WindowInfo
	snapped  []model.Rect
	perm     string
}

func (f *fakeBackend) Name() string                         { return "fake" }
func (f *fakeBackend) Monitors() ([]model.Monitor, error)   { return f.monitors, nil }
func (f *fakeBackend) Windows() ([]model.WindowInfo, error) { return f.windows, nil }
func (f *fakeBackend) Snap(_ string, r model.Rect) error {
	f.snapped = append(f.snapped, r)
	return nil
}
func (f *fakeBackend) WatchDrag(func(platform.DragEvent)) {}
func (f *fakeBackend) Permission() string {
	if f.perm == "" {
		return platform.PermOK
	}
	return f.perm
}
func (f *fakeBackend) RequestPermission() { f.perm = platform.PermOK }
func (f *fakeBackend) Notice() string     { return "" }
func (f *fakeBackend) CanDragSnap() bool  { return true }

func newTestServer(t *testing.T) (*Server, *fakeBackend) {
	t.Helper()
	store, err := config.Load(filepath.Join(t.TempDir(), "config.json"))
	if err != nil {
		t.Fatalf("load config: %v", err)
	}
	backend := &fakeBackend{
		monitors: []model.Monitor{{
			ID: "m1", Primary: true,
			Rect:   model.Rect{X: 0, Y: 0, W: 1920, H: 1040},
			Bounds: model.Rect{X: 0, Y: 0, W: 1920, H: 1080},
			Scale:  1,
		}},
		windows: []model.WindowInfo{{ID: "w1", Title: "Demo", App: "demo"}},
	}
	a := app.New(store, backend)
	srv, err := New(a)
	if err != nil {
		t.Fatalf("server.New: %v", err)
	}
	srv.Start()
	t.Cleanup(func() { _ = srv.Close() })
	return srv, backend
}

func doJSON(t *testing.T, srv *Server, method, path string, body any) (int, map[string]any) {
	t.Helper()
	var rd io.Reader
	if body != nil {
		data, err := json.Marshal(body)
		if err != nil {
			t.Fatalf("marshal: %v", err)
		}
		rd = bytes.NewReader(data)
	}
	req, err := http.NewRequest(method, srv.BaseURL()+path, rd)
	if err != nil {
		t.Fatalf("new request: %v", err)
	}
	req.Header.Set("X-Auth-Token", srv.token)
	if body != nil {
		req.Header.Set("Content-Type", "application/json")
	}
	resp, err := http.DefaultClient.Do(req)
	if err != nil {
		t.Fatalf("%s %s: %v", method, path, err)
	}
	defer resp.Body.Close()
	var out map[string]any
	_ = json.NewDecoder(resp.Body).Decode(&out)
	return resp.StatusCode, out
}

func TestStaticAndAuth(t *testing.T) {
	srv, _ := newTestServer(t)

	resp, err := http.Get(srv.BaseURL() + "/")
	if err != nil {
		t.Fatalf("GET /: %v", err)
	}
	body, _ := io.ReadAll(resp.Body)
	resp.Body.Close()
	if resp.StatusCode != 200 || !strings.Contains(string(body), "分屏助手") {
		t.Fatalf("unexpected index response: %d", resp.StatusCode)
	}
	if ct := resp.Header.Get("Content-Type"); !strings.HasPrefix(ct, "text/html") {
		t.Fatalf("content type = %q", ct)
	}

	// API requires the token.
	resp, err = http.Get(srv.BaseURL() + "/api/state")
	if err != nil {
		t.Fatalf("GET /api/state: %v", err)
	}
	resp.Body.Close()
	if resp.StatusCode != http.StatusUnauthorized {
		t.Fatalf("unauth status = %d, want 401", resp.StatusCode)
	}

	// Unknown static file is 404.
	resp, err = http.Get(srv.BaseURL() + "/nope.js")
	if err != nil {
		t.Fatalf("GET /nope.js: %v", err)
	}
	resp.Body.Close()
	if resp.StatusCode != http.StatusNotFound {
		t.Fatalf("unknown file status = %d, want 404", resp.StatusCode)
	}

	// Token via query parameter for GET endpoints.
	resp, err = http.Get(srv.BaseURL() + "/api/state?t=" + srv.token)
	if err != nil {
		t.Fatalf("GET /api/state?t=: %v", err)
	}
	resp.Body.Close()
	if resp.StatusCode != 200 {
		t.Fatalf("query token status = %d, want 200", resp.StatusCode)
	}
}

func TestAPIFlow(t *testing.T) {
	srv, backend := newTestServer(t)

	status, st := doJSON(t, srv, "GET", "/api/state", nil)
	if status != 200 {
		t.Fatalf("state status = %d", status)
	}
	monitors, _ := st["monitors"].([]any)
	if len(monitors) != 1 {
		t.Fatalf("monitors = %v", st["monitors"])
	}

	// Update monitor layout.
	status, res := doJSON(t, srv, "POST", "/api/layout", map[string]any{
		"monitorId": "m1",
		"layout":    map[string]any{"type": "columns", "count": 2},
	})
	if status != 200 {
		t.Fatalf("layout status = %d, res = %v", status, res)
	}
	mon, _ := res["monitor"].(map[string]any)
	zones, _ := mon["zones"].([]any)
	if len(zones) != 2 {
		t.Fatalf("zones = %v", mon["zones"])
	}

	// Snap a window to zone 1.
	status, res = doJSON(t, srv, "POST", "/api/snap", map[string]any{
		"windowId": "w1", "monitorId": "m1", "zoneIndex": 1,
	})
	if status != 200 || res["ok"] != true {
		t.Fatalf("snap status = %d, res = %v", status, res)
	}
	if len(backend.snapped) != 1 || backend.snapped[0].X != 960 || backend.snapped[0].W != 960 {
		t.Fatalf("snapped = %+v", backend.snapped)
	}
	// Invalid zone index → 400.
	status, _ = doJSON(t, srv, "POST", "/api/snap", map[string]any{
		"windowId": "w1", "monitorId": "m1", "zoneIndex": 9,
	})
	if status != 400 {
		t.Fatalf("bad snap status = %d, want 400", status)
	}

	// Toggle snap-on-drag.
	status, res = doJSON(t, srv, "POST", "/api/settings", map[string]any{"snapOnDrag": false})
	if status != 200 || res["snapOnDrag"] != false {
		t.Fatalf("settings status = %d, res = %v", status, res)
	}
	_, st = doJSON(t, srv, "GET", "/api/state", nil)
	if st["snapOnDrag"] != false {
		t.Fatalf("snapOnDrag not persisted: %v", st["snapOnDrag"])
	}

	// Apply to all monitors.
	status, res = doJSON(t, srv, "POST", "/api/layout/apply-all", map[string]any{
		"layout": map[string]any{"type": "rows", "count": 3},
	})
	if status != 200 {
		t.Fatalf("apply-all status = %d, res = %v", status, res)
	}
	def, _ := res["defaultLayout"].(map[string]any)
	if def["type"] != "rows" {
		t.Fatalf("defaultLayout = %v", def)
	}

	// Malformed body → 400.
	req, _ := http.NewRequest("POST", srv.BaseURL()+"/api/settings", strings.NewReader("{bad"))
	req.Header.Set("X-Auth-Token", srv.token)
	resp, err := http.DefaultClient.Do(req)
	if err != nil {
		t.Fatalf("bad body request: %v", err)
	}
	resp.Body.Close()
	if resp.StatusCode != 400 {
		t.Fatalf("malformed body status = %d, want 400", resp.StatusCode)
	}
}

func TestWindowsPermission(t *testing.T) {
	srv, backend := newTestServer(t)
	backend.perm = platform.PermNeedsAccessibility

	status, res := doJSON(t, srv, "GET", "/api/windows", nil)
	if status != 200 || res["permission"] != platform.PermNeedsAccessibility {
		t.Fatalf("windows status = %d res = %v", status, res)
	}
	wins, _ := res["windows"].([]any)
	if len(wins) != 0 {
		t.Fatalf("windows should be empty: %v", wins)
	}

	status, res = doJSON(t, srv, "POST", "/api/permission/request", map[string]any{})
	if status != 200 || res["permission"] != platform.PermOK {
		t.Fatalf("permission request status = %d res = %v", status, res)
	}
}
