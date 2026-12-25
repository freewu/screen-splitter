//go:build darwin

package platform

/*
#cgo darwin CFLAGS: -DDARWIN -x objective-c -fobjc-arc
#cgo darwin LDFLAGS: -framework Cocoa -framework ApplicationServices -framework CoreGraphics
#include <stdlib.h>

char* ss_darwin_monitors_json(void);
char* ss_darwin_windows_json(void);
int ss_darwin_snap(const char* windowId, int x, int y, int w, int h);
int ss_darwin_trusted(void);
void ss_darwin_request_trusted(void);
void ss_darwin_start_drag_monitor(void);
void ss_darwin_free(char* p);
*/
import "C"

import (
	"encoding/json"
	"errors"
	"fmt"
	"sync"
	"unsafe"

	"github.com/bluefrog/screen-splitter/internal/model"
)

type darwinBackend struct{}

// New returns the macOS backend.
func New() Backend { return &darwinBackend{} }

func (b *darwinBackend) Name() string { return "darwin" }

func (b *darwinBackend) Permission() string {
	if C.ss_darwin_trusted() != 0 {
		return PermOK
	}
	return PermNeedsAccessibility
}

func (b *darwinBackend) RequestPermission() { C.ss_darwin_request_trusted() }

func (b *darwinBackend) Notice() string { return "" }

func (b *darwinBackend) CanDragSnap() bool { return true }

func rectFromArray(a [4]int) model.Rect {
	return model.Rect{X: a[0], Y: a[1], W: a[2], H: a[3]}
}

type cMonitor struct {
	ID      string  `json:"id"`
	Name    string  `json:"name"`
	Primary bool    `json:"primary"`
	Rect    [4]int  `json:"rect"`
	Bounds  [4]int  `json:"bounds"`
	Scale   float64 `json:"scale"`
}

func (b *darwinBackend) Monitors() ([]model.Monitor, error) {
	cjson := C.ss_darwin_monitors_json()
	if cjson == nil {
		return nil, errors.New("读取显示器信息失败")
	}
	defer C.ss_darwin_free(cjson)
	var raw []cMonitor
	if err := json.Unmarshal([]byte(C.GoString(cjson)), &raw); err != nil {
		return nil, fmt.Errorf("解析显示器信息失败: %w", err)
	}
	out := make([]model.Monitor, 0, len(raw))
	for _, m := range raw {
		out = append(out, model.Monitor{
			ID:      m.ID,
			Name:    m.Name,
			Primary: m.Primary,
			Rect:    rectFromArray(m.Rect),
			Bounds:  rectFromArray(m.Bounds),
			Scale:   m.Scale,
		})
	}
	if len(out) == 0 {
		return nil, errors.New("未检测到显示器")
	}
	return out, nil
}

type cWindow struct {
	ID        string `json:"id"`
	PID       uint32 `json:"pid"`
	Title     string `json:"title"`
	App       string `json:"app"`
	Icon      string `json:"icon"`
	Rect      [4]int `json:"rect"`
	Minimized bool   `json:"minimized"`
}

func (b *darwinBackend) Windows() ([]model.WindowInfo, error) {
	cjson := C.ss_darwin_windows_json()
	if cjson == nil {
		return nil, nil
	}
	defer C.ss_darwin_free(cjson)
	var raw []cWindow
	if err := json.Unmarshal([]byte(C.GoString(cjson)), &raw); err != nil {
		return nil, fmt.Errorf("解析窗口列表失败: %w", err)
	}
	out := make([]model.WindowInfo, 0, len(raw))
	for _, w := range raw {
		out = append(out, model.WindowInfo{
			ID:        w.ID,
			Title:     w.Title,
			App:       w.App,
			Icon:      w.Icon,
			PID:       w.PID,
			Rect:      rectFromArray(w.Rect),
			Minimized: w.Minimized,
		})
	}
	return out, nil
}

var errSnapFailed = errors.New("无法调整该窗口（可能未授予辅助功能权限，或窗口不支持缩放）")

func (b *darwinBackend) Snap(windowID string, rect model.Rect) error {
	cid := C.CString(windowID)
	defer C.free(unsafe.Pointer(cid))
	rc := C.ss_darwin_snap(cid, C.int(rect.X), C.int(rect.Y), C.int(rect.W), C.int(rect.H))
	if rc != 0 {
		if C.ss_darwin_trusted() == 0 {
			return errors.New("需要辅助功能权限：请在系统设置 → 隐私与安全性 → 辅助功能中允许本应用")
		}
		return fmt.Errorf("%w (code %d)", errSnapFailed, int(rc))
	}
	return nil
}

var (
	darwinDragMu   sync.Mutex
	darwinDragCB   func(DragEvent)
	darwinDragCh   = make(chan DragEvent, 8)
	darwinDragOnce sync.Once
)

//export goDragEvent
func goDragEvent(cjson *C.char) {
	if cjson == nil {
		return
	}
	data := C.GoString(cjson)
	C.ss_darwin_free(cjson)
	var raw struct {
		ID string `json:"id"`
		X  int    `json:"x"`
		Y  int    `json:"y"`
		W  int    `json:"w"`
		H  int    `json:"h"`
	}
	if err := json.Unmarshal([]byte(data), &raw); err != nil || raw.ID == "" {
		return
	}
	select {
	case darwinDragCh <- DragEvent{WindowID: raw.ID, Rect: model.Rect{X: raw.X, Y: raw.Y, W: raw.W, H: raw.H}}:
	default:
	}
}

func (b *darwinBackend) WatchDrag(cb func(DragEvent)) {
	darwinDragMu.Lock()
	darwinDragCB = cb
	darwinDragMu.Unlock()
	darwinDragOnce.Do(func() {
		go func() {
			for ev := range darwinDragCh {
				darwinDragMu.Lock()
				fn := darwinDragCB
				darwinDragMu.Unlock()
				if fn != nil {
					fn(ev)
				}
			}
		}()
	})
	C.ss_darwin_start_drag_monitor()
}
