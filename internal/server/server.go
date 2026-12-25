// Package server exposes the local HTTP API and the settings panel UI.
package server

import (
	"crypto/rand"
	"crypto/subtle"
	"encoding/hex"
	"encoding/json"
	"errors"
	"io/fs"
	"log"
	"net"
	"net/http"
	"path"
	"time"

	"github.com/bluefrog/screen-splitter/internal/app"
	"github.com/bluefrog/screen-splitter/internal/assets"
	"github.com/bluefrog/screen-splitter/internal/model"
	"github.com/bluefrog/screen-splitter/internal/webui"
)

const maxBodyBytes = 1 << 20

// Server serves the local settings panel.
type Server struct {
	app     *app.App
	token   string
	ln      net.Listener
	httpSrv *http.Server
	baseURL string
	assets  fs.FS
}

// New binds a random localhost port, generates an auth token and prepares the
// routes. Call Start to begin serving.
func New(a *app.App) (*Server, error) {
	ln, err := net.Listen("tcp", "127.0.0.1:0")
	if err != nil {
		return nil, err
	}
	buf := make([]byte, 24)
	if _, err := rand.Read(buf); err != nil {
		ln.Close()
		return nil, err
	}
	sub, err := fs.Sub(webui.Files, "static")
	if err != nil {
		ln.Close()
		return nil, err
	}
	s := &Server{
		app:     a,
		token:   hex.EncodeToString(buf),
		ln:      ln,
		baseURL: "http://" + ln.Addr().String(),
		assets:  sub,
	}

	mux := http.NewServeMux()
	mux.HandleFunc("GET /api/state", s.auth(s.handleState))
	mux.HandleFunc("GET /api/windows", s.auth(s.handleWindows))
	mux.HandleFunc("POST /api/layout", s.auth(s.handleLayout))
	mux.HandleFunc("POST /api/layout/apply-all", s.auth(s.handleApplyAll))
	mux.HandleFunc("POST /api/snap", s.auth(s.handleSnap))
	mux.HandleFunc("POST /api/settings", s.auth(s.handleSettings))
	mux.HandleFunc("POST /api/permission/request", s.auth(s.handlePermissionRequest))
	mux.HandleFunc("GET /", s.handleStatic)

	s.httpSrv = &http.Server{
		Handler:           noCache(mux),
		ReadHeaderTimeout: 5 * time.Second,
		ReadTimeout:       15 * time.Second,
		WriteTimeout:      30 * time.Second,
		IdleTimeout:       60 * time.Second,
		ErrorLog:          log.Default(),
	}
	a.SetServerInfo(s.baseURL, s.token)
	return s, nil
}

// BaseURL returns the http://127.0.0.1:port base address.
func (s *Server) BaseURL() string { return s.baseURL }

// Start serves requests in the background.
func (s *Server) Start() {
	go func() {
		if err := s.httpSrv.Serve(s.ln); err != nil && !errors.Is(err, http.ErrServerClosed) {
			log.Printf("settings server stopped: %v", err)
		}
	}()
}

// Close shuts the server down.
func (s *Server) Close() error {
	return s.httpSrv.Close()
}

func noCache(next http.Handler) http.Handler {
	return http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		w.Header().Set("X-Content-Type-Options", "nosniff")
		w.Header().Set("Referrer-Policy", "no-referrer")
		if len(r.URL.Path) >= 4 && r.URL.Path[:4] == "/api" {
			w.Header().Set("Cache-Control", "no-store")
		}
		next.ServeHTTP(w, r)
	})
}

func (s *Server) auth(next http.HandlerFunc) http.HandlerFunc {
	token := []byte(s.token)
	return func(w http.ResponseWriter, r *http.Request) {
		got := r.Header.Get("X-Auth-Token")
		if got == "" {
			got = r.URL.Query().Get("t")
		}
		if subtle.ConstantTimeCompare([]byte(got), token) != 1 {
			writeError(w, http.StatusUnauthorized, "未授权的访问，请从系统托盘重新打开设置")
			return
		}
		next(w, r)
	}
}

func writeJSON(w http.ResponseWriter, status int, v any) {
	w.Header().Set("Content-Type", "application/json; charset=utf-8")
	w.WriteHeader(status)
	_ = json.NewEncoder(w).Encode(v)
}

func writeError(w http.ResponseWriter, status int, msg string) {
	writeJSON(w, status, map[string]string{"error": msg})
}

func decodeJSON(w http.ResponseWriter, r *http.Request, dst any) error {
	r.Body = http.MaxBytesReader(w, r.Body, maxBodyBytes)
	dec := json.NewDecoder(r.Body)
	if err := dec.Decode(dst); err != nil {
		return errors.New("请求格式有误")
	}
	return nil
}

func (s *Server) handleState(w http.ResponseWriter, r *http.Request) {
	writeJSON(w, http.StatusOK, s.app.State())
}

func (s *Server) handleWindows(w http.ResponseWriter, r *http.Request) {
	wins, perm, err := s.app.Windows()
	if err != nil {
		writeError(w, http.StatusBadRequest, err.Error())
		return
	}
	if wins == nil {
		wins = []model.WindowInfo{}
	}
	writeJSON(w, http.StatusOK, map[string]any{"windows": wins, "permission": perm})
}

func (s *Server) handleLayout(w http.ResponseWriter, r *http.Request) {
	var req struct {
		MonitorID string       `json:"monitorId"`
		Layout    model.Layout `json:"layout"`
	}
	if err := decodeJSON(w, r, &req); err != nil {
		writeError(w, http.StatusBadRequest, err.Error())
		return
	}
	ms, err := s.app.SetLayout(req.MonitorID, req.Layout)
	if err != nil {
		writeError(w, http.StatusBadRequest, err.Error())
		return
	}
	writeJSON(w, http.StatusOK, map[string]any{"monitor": ms})
}

func (s *Server) handleApplyAll(w http.ResponseWriter, r *http.Request) {
	var req struct {
		Layout model.Layout `json:"layout"`
	}
	if err := decodeJSON(w, r, &req); err != nil {
		writeError(w, http.StatusBadRequest, err.Error())
		return
	}
	monitors, def, err := s.app.ApplyAll(req.Layout)
	if err != nil {
		writeError(w, http.StatusBadRequest, err.Error())
		return
	}
	writeJSON(w, http.StatusOK, map[string]any{"monitors": monitors, "defaultLayout": def})
}

func (s *Server) handleSnap(w http.ResponseWriter, r *http.Request) {
	var req struct {
		WindowID  string `json:"windowId"`
		MonitorID string `json:"monitorId"`
		ZoneIndex int    `json:"zoneIndex"`
	}
	if err := decodeJSON(w, r, &req); err != nil {
		writeError(w, http.StatusBadRequest, err.Error())
		return
	}
	if err := s.app.SnapWindow(req.WindowID, req.MonitorID, req.ZoneIndex); err != nil {
		writeError(w, http.StatusBadRequest, err.Error())
		return
	}
	writeJSON(w, http.StatusOK, map[string]any{"ok": true})
}

func (s *Server) handleSettings(w http.ResponseWriter, r *http.Request) {
	var req struct {
		SnapOnDrag *bool `json:"snapOnDrag"`
	}
	if err := decodeJSON(w, r, &req); err != nil {
		writeError(w, http.StatusBadRequest, err.Error())
		return
	}
	if req.SnapOnDrag == nil {
		writeError(w, http.StatusBadRequest, "缺少 snapOnDrag 字段")
		return
	}
	if err := s.app.SetSnapOnDrag(*req.SnapOnDrag); err != nil {
		writeError(w, http.StatusBadRequest, err.Error())
		return
	}
	writeJSON(w, http.StatusOK, map[string]any{"snapOnDrag": *req.SnapOnDrag})
}

func (s *Server) handlePermissionRequest(w http.ResponseWriter, r *http.Request) {
	s.app.Backend().RequestPermission()
	writeJSON(w, http.StatusOK, map[string]any{"permission": s.app.Backend().Permission()})
}

var contentTypes = map[string]string{
	".html": "text/html; charset=utf-8",
	".css":  "text/css; charset=utf-8",
	".js":   "text/javascript; charset=utf-8",
	".png":  "image/png",
	".svg":  "image/svg+xml",
	".ico":  "image/x-icon",
}

func (s *Server) handleStatic(w http.ResponseWriter, r *http.Request) {
	name := r.URL.Path
	if name == "/" {
		name = "/index.html"
	}
	if name == "/favicon.png" {
		w.Header().Set("Content-Type", "image/png")
		w.Header().Set("Cache-Control", "public, max-age=3600")
		_, _ = w.Write(assets.IconPNG256)
		return
	}
	clean := path.Clean(name)
	if clean != name || len(name) < 2 || name[0] != '/' || path.Ext(name) == "" {
		http.NotFound(w, r)
		return
	}
	data, err := fs.ReadFile(s.assets, name[1:])
	if err != nil {
		http.NotFound(w, r)
		return
	}
	ct, ok := contentTypes[path.Ext(name)]
	if !ok {
		ct = "application/octet-stream"
	}
	w.Header().Set("Content-Type", ct)
	if name == "/index.html" {
		w.Header().Set("Cache-Control", "no-cache")
	}
	_, _ = w.Write(data)
}
