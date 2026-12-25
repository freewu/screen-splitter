//go:build windows

package platform

import (
	"bytes"
	"encoding/base64"
	"errors"
	"fmt"
	"image"
	"image/png"
	"path/filepath"
	"runtime"
	"strconv"
	"strings"
	"sync"
	"syscall"
	"unsafe"

	"golang.org/x/sys/windows"

	"github.com/bluefrog/screen-splitter/internal/model"
)

var (
	modUser32   = windows.NewLazySystemDLL("user32.dll")
	modShell32  = windows.NewLazySystemDLL("shell32.dll")
	modShcore   = windows.NewLazySystemDLL("shcore.dll")
	modKernel32 = windows.NewLazySystemDLL("kernel32.dll")
	modGdi32    = windows.NewLazySystemDLL("gdi32.dll")

	procSetDpiAwarenessContext = modUser32.NewProc("SetProcessDpiAwarenessContext")
	procSetProcessDPIAware     = modUser32.NewProc("SetProcessDPIAware")
	procEnumDisplayMonitors    = modUser32.NewProc("EnumDisplayMonitors")
	procGetMonitorInfoW        = modUser32.NewProc("GetMonitorInfoW")
	procGetDpiForMonitor       = modShcore.NewProc("GetDpiForMonitor")
	procEnumWindows            = modUser32.NewProc("EnumWindows")
	procIsWindowVisible        = modUser32.NewProc("IsWindowVisible")
	procIsWindow               = modUser32.NewProc("IsWindow")
	procIsIconic               = modUser32.NewProc("IsIconic")
	procIsZoomed               = modUser32.NewProc("IsZoomed")
	procGetWindowTextLengthW   = modUser32.NewProc("GetWindowTextLengthW")
	procGetWindowTextW         = modUser32.NewProc("GetWindowTextW")
	procGetWindowRect          = modUser32.NewProc("GetWindowRect")
	procGetWindowLongPtrW      = modUser32.NewProc("GetWindowLongPtrW")
	procGetClassLongPtrW       = modUser32.NewProc("GetClassLongPtrW")
	procGetClassNameW          = modUser32.NewProc("GetClassNameW")
	procGetWindowThreadPID     = modUser32.NewProc("GetWindowThreadProcessId")
	procShowWindow             = modUser32.NewProc("ShowWindow")
	procSetWindowPos           = modUser32.NewProc("SetWindowPos")
	procSendMessageTimeoutW    = modUser32.NewProc("SendMessageTimeoutW")
	procSetWinEventHook        = modUser32.NewProc("SetWinEventHook")
	procUnhookWinEvent         = modUser32.NewProc("UnhookWinEvent")
	procGetMessageW            = modUser32.NewProc("GetMessageW")
	procTranslateMessage       = modUser32.NewProc("TranslateMessage")
	procDispatchMessageW       = modUser32.NewProc("DispatchMessageW")
	procExtractIconExW         = modShell32.NewProc("ExtractIconExW")
	procDestroyIcon            = modUser32.NewProc("DestroyIcon")
	procDrawIconEx             = modUser32.NewProc("DrawIconEx")
	procCreateDIBSection       = modGdi32.NewProc("CreateDIBSection")
	procCreateCompatibleDC     = modGdi32.NewProc("CreateCompatibleDC")
	procDeleteDC               = modGdi32.NewProc("DeleteDC")
	procSelectObject           = modGdi32.NewProc("SelectObject")
	procDeleteObject           = modGdi32.NewProc("DeleteObject")
)

const (
	swShowNoActivate = 4
	swRestore        = 9

	swpNoZOrder       = 0x0004
	swpNoActivate     = 0x0010
	swpShowWindow     = 0x0040
	swpAsyncWindowPos = 0x4000

	gwlStyle   = -16
	gwlExStyle = -20
	gclpHIcon  = -14
	gclpHIconS = -32

	wsExToolWindow = 0x00000080
	wsCaption      = 0x00C00000

	wmGetIcon  = 0x007F
	iconSmall  = 0
	iconBig    = 1
	iconSmall2 = 2

	smtoAbortIfHung = 0x0002

	dwmwaCloaked       = 14
	monitorInfoPrimary = 0x00000001

	eventSystemMoveSizeStart = 0x000A
	eventSystemMoveSizeEnd   = 0x000B
	wineventOutOfContext     = 0x0000
	wineventSkipOwnProcess   = 0x0002

	diNormal     = 0x0003
	dibRGBColors = 0
	biRGB        = 0
)

type winRect struct{ Left, Top, Right, Bottom int32 }

type winPoint struct{ X, Y int32 }

type monitorInfoEx struct {
	CbSize    uint32
	RcMonitor winRect
	RcWork    winRect
	DwFlags   uint32
	SzDevice  [32]uint16
}

type bitmapInfoHeader struct {
	BiSize          uint32
	BiWidth         int32
	BiHeight        int32
	BiPlanes        uint16
	BiBitCount      uint16
	BiCompression   uint32
	BiSizeImage     uint32
	BiXPelsPerMeter int32
	BiYPelsPerMeter int32
	BiClrUsed       uint32
	BiClrImportant  uint32
}

type bitmapInfo struct {
	Header bitmapInfoHeader
	Colors [1]uint32
}

type winMSG struct {
	Hwnd    uintptr
	Message uint32
	WParam  uintptr
	LParam  uintptr
	Time    uint32
	Pt      winPoint
}

type windowsBackend struct {
	iconMu    sync.Mutex
	iconCache map[string]string // exe path -> data URL
	appCache  map[string]procInfo
}

type procInfo struct {
	app string
	exe string
}

// New returns the Windows backend.
func New() Backend {
	// Enable per-monitor DPI awareness so all coordinates are physical pixels.
	if r, _, _ := procSetDpiAwarenessContext.Call(^uintptr(3)); r == 0 {
		procSetProcessDPIAware.Call()
	}
	return &windowsBackend{
		iconCache: map[string]string{},
		appCache:  map[string]procInfo{},
	}
}

func i32ToUintptr(v int32) uintptr { return uintptr(v) }

func (b *windowsBackend) Name() string { return "windows" }

func (b *windowsBackend) Permission() string { return PermOK }

func (b *windowsBackend) RequestPermission() {}

func (b *windowsBackend) Notice() string { return "" }

func (b *windowsBackend) CanDragSnap() bool { return true }

func rectFromWin(r winRect) model.Rect {
	return model.Rect{X: int(r.Left), Y: int(r.Top), W: int(r.Right - r.Left), H: int(r.Bottom - r.Top)}
}

var monitorEnumState struct {
	mu   sync.Mutex
	list []model.Monitor
}

func (b *windowsBackend) Monitors() ([]model.Monitor, error) {
	monitorEnumState.mu.Lock()
	defer monitorEnumState.mu.Unlock()
	monitorEnumState.list = nil

	cb := syscall.NewCallback(func(hmon uintptr, hdc uintptr, lprect uintptr, lparam uintptr) uintptr {
		var mi monitorInfoEx
		mi.CbSize = uint32(unsafe.Sizeof(mi))
		if r, _, _ := procGetMonitorInfoW.Call(hmon, uintptr(unsafe.Pointer(&mi))); r == 0 {
			return 1
		}
		name := windows.UTF16ToString(mi.SzDevice[:])
		scale := 1.0
		var dpiX, dpiY uint32
		if procGetDpiForMonitor.Find() == nil {
			// MDT_EFFECTIVE_DPI = 0
			if hr, _, _ := procGetDpiForMonitor.Call(hmon, 0, uintptr(unsafe.Pointer(&dpiX)), uintptr(unsafe.Pointer(&dpiY))); hr == 0 && dpiX > 0 {
				scale = float64(dpiX) / 96.0
			}
		}
		monitorEnumState.list = append(monitorEnumState.list, model.Monitor{
			ID:      name,
			Name:    strings.TrimPrefix(name, `\\.\`),
			Primary: mi.DwFlags&monitorInfoPrimary != 0,
			Rect:    rectFromWin(mi.RcWork),
			Bounds:  rectFromWin(mi.RcMonitor),
			Scale:   scale,
		})
		return 1
	})
	if r, _, _ := procEnumDisplayMonitors.Call(0, 0, cb, 0); r == 0 {
		return nil, errors.New("枚举显示器失败")
	}
	// Keep primary monitor first, then sort by position for stable ordering.
	out := make([]model.Monitor, len(monitorEnumState.list))
	copy(out, monitorEnumState.list)
	if len(out) == 0 {
		return nil, errors.New("未检测到显示器")
	}
	for i := 0; i < len(out); i++ {
		for j := i + 1; j < len(out); j++ {
			if monitorLess(out[j], out[i]) {
				out[i], out[j] = out[j], out[i]
			}
		}
	}
	return out, nil
}

func monitorLess(a, b model.Monitor) bool {
	if a.Primary != b.Primary {
		return a.Primary
	}
	if a.Bounds.X != b.Bounds.X {
		return a.Bounds.X < b.Bounds.X
	}
	return a.Bounds.Y < b.Bounds.Y
}

var windowEnumState struct {
	mu    sync.Mutex
	items []model.WindowInfo
	hash  map[windows.HWND]struct{}
}

var skipWindowClasses = map[string]bool{
	"Progman":                               true,
	"WorkerW":                               true,
	"Shell_TrayWnd":                         true,
	"Shell_SecondaryTrayWnd":                true,
	"Windows.UI.Core.CoreWindow":            true,
	"ApplicationManager_DesktopShellWindow": true,
	"MultitaskingViewFrame":                 true,
	"ForegroundStaging":                     true,
	"XamlExplorerHostIslandWindow":          true,
	"TopLevelWindowForOverflowXamlIsland":   true,
}

func (b *windowsBackend) Windows() ([]model.WindowInfo, error) {
	windowEnumState.mu.Lock()
	defer windowEnumState.mu.Unlock()
	windowEnumState.items = nil
	windowEnumState.hash = map[windows.HWND]struct{}{}
	ownPID := windows.GetCurrentProcessId()

	cb := syscall.NewCallback(func(hwnd uintptr, lparam uintptr) uintptr {
		h := windows.HWND(hwnd)
		if windowEnumState.hash == nil {
			windowEnumState.hash = map[windows.HWND]struct{}{}
		}
		if _, dup := windowEnumState.hash[h]; dup {
			return 1
		}
		windowEnumState.hash[h] = struct{}{}
		if info, ok := b.windowInfo(h, ownPID); ok {
			windowEnumState.items = append(windowEnumState.items, info)
		}
		return 1
	})
	procEnumWindows.Call(cb, 0)
	out := make([]model.WindowInfo, len(windowEnumState.items))
	copy(out, windowEnumState.items)
	return out, nil
}

func (b *windowsBackend) windowInfo(hwnd windows.HWND, ownPID uint32) (model.WindowInfo, bool) {
	if r, _, _ := procIsWindowVisible.Call(uintptr(hwnd)); r == 0 {
		return model.WindowInfo{}, false
	}
	style, _, _ := procGetWindowLongPtrW.Call(uintptr(hwnd), i32ToUintptr(gwlStyle))
	exStyle, _, _ := procGetWindowLongPtrW.Call(uintptr(hwnd), i32ToUintptr(gwlExStyle))
	if style&wsCaption == 0 {
		return model.WindowInfo{}, false
	}
	if exStyle&wsExToolWindow != 0 {
		return model.WindowInfo{}, false
	}
	var cloaked uint32
	if err := windows.DwmGetWindowAttribute(hwnd, dwmwaCloaked, unsafe.Pointer(&cloaked), 4); err == nil && cloaked != 0 {
		return model.WindowInfo{}, false
	}
	var clsBuf [64]uint16
	clsLen, _, _ := procGetClassNameW.Call(uintptr(hwnd), uintptr(unsafe.Pointer(&clsBuf[0])), uintptr(len(clsBuf)))
	className := windows.UTF16ToString(clsBuf[:clsLen])
	if skipWindowClasses[className] {
		return model.WindowInfo{}, false
	}
	var pid uint32
	r, _, _ := procGetWindowThreadPID.Call(uintptr(hwnd), uintptr(unsafe.Pointer(&pid)))
	if r == 0 || pid == 0 || pid == ownPID {
		return model.WindowInfo{}, false
	}
	titleLen, _, _ := procGetWindowTextLengthW.Call(uintptr(hwnd))
	title := ""
	if titleLen > 0 && titleLen < 1024 {
		buf := make([]uint16, titleLen+2)
		n, _, _ := procGetWindowTextW.Call(uintptr(hwnd), uintptr(unsafe.Pointer(&buf[0])), uintptr(len(buf)))
		title = windows.UTF16ToString(buf[:n])
	}
	title = strings.TrimSpace(title)

	var wr winRect
	if r, _, _ := procGetWindowRect.Call(uintptr(hwnd), uintptr(unsafe.Pointer(&wr))); r == 0 {
		return model.WindowInfo{}, false
	}
	rc := rectFromWin(wr)
	if rc.W < 40 || rc.H < 20 {
		return model.WindowInfo{}, false
	}

	pi := b.processInfo(pid)
	if title == "" && pi.app == "" {
		return model.WindowInfo{}, false
	}
	if title == "" {
		title = pi.app
	}

	minimized, _, _ := procIsIconic.Call(uintptr(hwnd))
	icon := b.windowIcon(hwnd, pi)
	return model.WindowInfo{
		ID:        strconv.FormatUint(uint64(hwnd), 16),
		Title:     title,
		App:       pi.app,
		Icon:      icon,
		PID:       pid,
		Rect:      rc,
		Minimized: minimized != 0,
	}, true
}

func (b *windowsBackend) processInfo(pid uint32) procInfo {
	key := strconv.FormatUint(uint64(pid), 10)
	b.iconMu.Lock()
	if pi, ok := b.appCache[key]; ok {
		b.iconMu.Unlock()
		return pi
	}
	b.iconMu.Unlock()

	pi := procInfo{}
	h, err := windows.OpenProcess(windows.PROCESS_QUERY_LIMITED_INFORMATION, false, pid)
	if err == nil {
		defer windows.CloseHandle(h)
		buf := make([]uint16, 1024)
		n := uint32(len(buf))
		if err := windows.QueryFullProcessImageName(h, 0, &buf[0], &n); err == nil {
			pi.exe = windows.UTF16ToString(buf[:n])
			base := filepath.Base(pi.exe)
			pi.app = strings.TrimSuffix(base, filepath.Ext(base))
		}
	}
	b.iconMu.Lock()
	if len(b.appCache) > 512 {
		b.appCache = map[string]procInfo{}
	}
	b.appCache[key] = pi
	b.iconMu.Unlock()
	return pi
}

func (b *windowsBackend) windowIcon(hwnd windows.HWND, pi procInfo) string {
	cacheKey := strings.ToLower(pi.exe)
	if cacheKey != "" {
		b.iconMu.Lock()
		if url, ok := b.iconCache[cacheKey]; ok {
			b.iconMu.Unlock()
			return url
		}
		b.iconMu.Unlock()
	}
	hicon := b.windowIconHandle(hwnd, pi)
	if hicon == 0 {
		return ""
	}
	pngBytes, err := hiconToPNG(hicon, 32)
	if err != nil {
		return ""
	}
	url := "data:image/png;base64," + base64.StdEncoding.EncodeToString(pngBytes)
	if cacheKey != "" {
		b.iconMu.Lock()
		if len(b.iconCache) > 256 {
			b.iconCache = map[string]string{}
		}
		b.iconCache[cacheKey] = url
		b.iconMu.Unlock()
	}
	return url
}

func (b *windowsBackend) windowIconHandle(hwnd windows.HWND, pi procInfo) uintptr {
	for _, kind := range []uintptr{iconSmall2, iconSmall, iconBig} {
		var res uintptr
		r, _, _ := procSendMessageTimeoutW.Call(uintptr(hwnd), wmGetIcon, kind, 0, smtoAbortIfHung, 200, uintptr(unsafe.Pointer(&res)))
		if r != 0 && res != 0 {
			return res
		}
	}
	if r, _, _ := procGetClassLongPtrW.Call(uintptr(hwnd), i32ToUintptr(gclpHIconS)); r != 0 {
		return r
	}
	if r, _, _ := procGetClassLongPtrW.Call(uintptr(hwnd), i32ToUintptr(gclpHIcon)); r != 0 {
		return r
	}
	if pi.exe != "" {
		exePtr, _ := syscall.UTF16PtrFromString(pi.exe)
		var large, small uintptr
		r, _, _ := procExtractIconExW.Call(uintptr(unsafe.Pointer(exePtr)), 0, uintptr(unsafe.Pointer(&large)), uintptr(unsafe.Pointer(&small)), 1)
		if r != 0 {
			if small != 0 {
				if large != 0 {
					procDestroyIcon.Call(large)
				}
				return small
			}
			return large
		}
	}
	return 0
}

func hiconToPNG(hicon uintptr, size int) ([]byte, error) {
	hdc, _, _ := procCreateCompatibleDC.Call(0)
	if hdc == 0 {
		return nil, errors.New("CreateCompatibleDC failed")
	}
	defer procDeleteDC.Call(hdc)
	var bi bitmapInfo
	bi.Header.BiSize = uint32(unsafe.Sizeof(bi.Header))
	bi.Header.BiWidth = int32(size)
	bi.Header.BiHeight = -int32(size) // top-down
	bi.Header.BiPlanes = 1
	bi.Header.BiBitCount = 32
	bi.Header.BiCompression = biRGB
	var bits unsafe.Pointer
	hbmp, _, _ := procCreateDIBSection.Call(hdc, uintptr(unsafe.Pointer(&bi)), dibRGBColors, uintptr(unsafe.Pointer(&bits)), 0, 0)
	if hbmp == 0 || bits == nil {
		return nil, errors.New("CreateDIBSection failed")
	}
	defer procDeleteObject.Call(hbmp)
	old, _, _ := procSelectObject.Call(hdc, hbmp)
	if r, _, _ := procDrawIconEx.Call(hdc, 0, 0, hicon, uintptr(size), uintptr(size), 0, 0, diNormal); r == 0 {
		procSelectObject.Call(hdc, old)
		return nil, errors.New("DrawIconEx failed")
	}
	img := image.NewNRGBA(image.Rect(0, 0, size, size))
	src := unsafe.Slice((*byte)(bits), size*size*4)
	for i := 0; i < size*size; i++ {
		img.Pix[i*4+0] = src[i*4+2]
		img.Pix[i*4+1] = src[i*4+1]
		img.Pix[i*4+2] = src[i*4+0]
		img.Pix[i*4+3] = src[i*4+3]
	}
	procSelectObject.Call(hdc, old)
	var buf bytes.Buffer
	if err := png.Encode(&buf, img); err != nil {
		return nil, err
	}
	return buf.Bytes(), nil
}

func (b *windowsBackend) Snap(windowID string, rect model.Rect) error {
	v, err := strconv.ParseUint(windowID, 16, 64)
	if err != nil || v == 0 {
		return fmt.Errorf("无效的窗口标识: %q", windowID)
	}
	hwnd := uintptr(v)
	if r, _, _ := procIsWindow.Call(hwnd); r == 0 {
		return errors.New("窗口已关闭")
	}
	if r, _, _ := procIsIconic.Call(hwnd); r != 0 {
		procShowWindow.Call(hwnd, swShowNoActivate)
	}
	if r, _, _ := procIsZoomed.Call(hwnd); r != 0 {
		procShowWindow.Call(hwnd, swRestore)
	}
	r, _, callErr := procSetWindowPos.Call(
		hwnd, 0, /* HWND_TOP */
		uintptr(rect.X), uintptr(rect.Y), uintptr(rect.W), uintptr(rect.H),
		swpNoActivate|swpShowWindow|swpAsyncWindowPos,
	)
	if r == 0 {
		return fmt.Errorf("SetWindowPos 失败: %v", callErr)
	}
	return nil
}

var (
	winDragMu   sync.Mutex
	winDragSink chan DragEvent
	winEventCB  = syscall.NewCallback(windowsWinEventProc)
)

func windowsWinEventProc(hook uintptr, event uint32, hwnd uintptr, idObject int32, idChild int32, idEventThread uint32, dwmsEventTime uint32) uintptr {
	if event != eventSystemMoveSizeEnd || hwnd == 0 || idObject != 0 {
		return 0
	}
	winDragMu.Lock()
	sink := winDragSink
	winDragMu.Unlock()
	if sink == nil {
		return 0
	}
	if r, _, _ := procIsWindow.Call(hwnd); r == 0 {
		return 0
	}
	if r, _, _ := procIsIconic.Call(hwnd); r != 0 {
		return 0
	}
	if r, _, _ := procIsZoomed.Call(hwnd); r != 0 {
		return 0
	}
	// Skip our own windows.
	var pid uint32
	procGetWindowThreadPID.Call(hwnd, uintptr(unsafe.Pointer(&pid)))
	if pid == windows.GetCurrentProcessId() {
		return 0
	}
	var wr winRect
	if r, _, _ := procGetWindowRect.Call(hwnd, uintptr(unsafe.Pointer(&wr))); r == 0 {
		return 0
	}
	rc := rectFromWin(wr)
	if rc.W < 100 || rc.H < 60 {
		return 0
	}
	select {
	case sink <- DragEvent{WindowID: strconv.FormatUint(uint64(hwnd), 16), Rect: rc}:
	default:
	}
	return 0
}

func (b *windowsBackend) WatchDrag(cb func(DragEvent)) {
	ch := make(chan DragEvent, 8)
	winDragMu.Lock()
	winDragSink = ch
	winDragMu.Unlock()

	go func() {
		for ev := range ch {
			cb(ev)
		}
	}()

	go func() {
		runtime.LockOSThread()
		hook, _, _ := procSetWinEventHook.Call(
			eventSystemMoveSizeStart, eventSystemMoveSizeEnd,
			0, winEventCB, 0, 0,
			wineventOutOfContext|wineventSkipOwnProcess,
		)
		if hook == 0 {
			return
		}
		defer procUnhookWinEvent.Call(hook)
		var msg winMSG
		for {
			r, _, _ := procGetMessageW.Call(uintptr(unsafe.Pointer(&msg)), 0, 0, 0)
			if int32(r) <= 0 {
				return
			}
			procTranslateMessage.Call(uintptr(unsafe.Pointer(&msg)))
			procDispatchMessageW.Call(uintptr(unsafe.Pointer(&msg)))
		}
	}()
}
