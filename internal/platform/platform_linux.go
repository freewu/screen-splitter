//go:build linux

package platform

import (
	"bytes"
	"encoding/base64"
	"encoding/binary"
	"errors"
	"fmt"
	"image"
	"image/png"
	"math"
	"os"
	"path/filepath"
	"strconv"
	"strings"
	"sync"
	"time"

	"github.com/BurntSushi/xgb"
	"github.com/BurntSushi/xgb/randr"
	"github.com/BurntSushi/xgb/xproto"

	"github.com/bluefrog/screen-splitter/internal/model"
)

// New returns the Linux backend. It requires an X11 (or XWayland) session;
// on pure Wayland sessions moving foreign windows is not permitted by the
// protocol, so the backend reports an unsupported notice.
func New() Backend {
	wayland := os.Getenv("WAYLAND_DISPLAY") != "" || strings.EqualFold(os.Getenv("XDG_SESSION_TYPE"), "wayland")
	display := os.Getenv("DISPLAY")
	if display == "" {
		notice := "未检测到 X11 显示服务 (DISPLAY)。纯 Wayland 会话不允许移动其它应用的窗口，请使用 Xorg/X11 会话。"
		if wayland {
			notice = "当前为纯 Wayland 会话：系统协议不允许第三方程序移动其它应用的窗口，分屏拖放不可用。请改用 Xorg/X11 会话。"
		}
		return &unsupportedBackend{name: "linux", notice: notice}
	}
	conn, err := xgb.NewConn()
	if err != nil {
		return &unsupportedBackend{name: "linux", notice: "无法连接 X11 显示服务: " + err.Error()}
	}
	notice := ""
	if wayland {
		notice = "检测到 Wayland：仅能管理 X11/XWayland 窗口，原生 Wayland 窗口无法移动。完整支持请使用 Xorg 会话。"
	}
	setup := xproto.Setup(conn)
	if len(setup.Roots) == 0 {
		conn.Close()
		return &unsupportedBackend{name: "linux", notice: "X11 显示服务未返回屏幕信息"}
	}
	b := &linuxBackend{
		conn:      conn,
		root:      setup.DefaultScreen(conn).Root,
		atoms:     map[string]xproto.Atom{},
		iconCache: map[xproto.Window]string{},
		appCache:  map[uint32]string{},
		notice:    notice,
	}
	if setup.ImageByteOrder == xproto.ImageOrderMSBFirst {
		b.order = binary.BigEndian
	} else {
		b.order = binary.LittleEndian
	}
	if setup.Roots[0].WidthInPixels > 0 {
		b.screenW = int(setup.Roots[0].WidthInPixels)
		b.screenH = int(setup.Roots[0].HeightInPixels)
	}
	if err := b.initAtoms(); err != nil {
		conn.Close()
		return &unsupportedBackend{name: "linux", notice: "初始化 X11 原子失败: " + err.Error()}
	}
	if err := randr.Init(conn); err == nil {
		b.hasRandr = true
	}
	return b
}

type unsupportedBackend struct {
	name   string
	notice string
}

func (u *unsupportedBackend) Name() string       { return u.name }
func (u *unsupportedBackend) Permission() string { return PermUnsupported }
func (u *unsupportedBackend) RequestPermission() {}
func (u *unsupportedBackend) Notice() string     { return u.notice }
func (u *unsupportedBackend) CanDragSnap() bool  { return false }
func (u *unsupportedBackend) Monitors() ([]model.Monitor, error) {
	return nil, errors.New(u.notice)
}
func (u *unsupportedBackend) Windows() ([]model.WindowInfo, error) { return nil, nil }
func (u *unsupportedBackend) Snap(string, model.Rect) error {
	return errors.New(u.notice)
}
func (u *unsupportedBackend) WatchDrag(func(DragEvent)) {}

type linuxBackend struct {
	mu        sync.Mutex
	conn      *xgb.Conn
	root      xproto.Window
	order     binary.ByteOrder
	hasRandr  bool
	screenW   int
	screenH   int
	notice    string
	atoms     map[string]xproto.Atom
	iconCache map[xproto.Window]string
	appCache  map[uint32]string
}

func (b *linuxBackend) Name() string       { return "linux" }
func (b *linuxBackend) Permission() string { return PermOK }
func (b *linuxBackend) RequestPermission() {}
func (b *linuxBackend) Notice() string     { return b.notice }
func (b *linuxBackend) CanDragSnap() bool  { return true }

var linuxAtoms = []string{
	"_NET_CLIENT_LIST_STACKING", "_NET_CLIENT_LIST",
	"_NET_WM_NAME", "UTF8_STRING", "_NET_WM_PID", "_NET_WM_ICON",
	"_NET_FRAME_EXTENTS", "_NET_WM_STATE", "_NET_WM_STATE_HIDDEN",
	"_NET_WM_STATE_MAXIMIZED_VERT", "_NET_WM_STATE_MAXIMIZED_HORZ",
	"_NET_WM_STATE_FULLSCREEN", "_NET_WORKAREA", "_NET_CURRENT_DESKTOP",
	"_NET_MOVERESIZE_WINDOW", "_NET_WM_WINDOW_TYPE",
	"_NET_WM_WINDOW_TYPE_NORMAL", "_NET_WM_WINDOW_TYPE_DIALOG",
	"_NET_WM_WINDOW_TYPE_DOCK", "_NET_WM_WINDOW_TYPE_DESKTOP",
	"_NET_WM_WINDOW_TYPE_TOOLBAR", "_NET_WM_WINDOW_TYPE_MENU",
	"_NET_WM_WINDOW_TYPE_UTILITY", "_NET_WM_WINDOW_TYPE_SPLASH",
	"_NET_WM_WINDOW_TYPE_POPUP_MENU", "_NET_WM_WINDOW_TYPE_DROPDOWN_MENU",
	"WM_NAME", "STRING",
}

func (b *linuxBackend) initAtoms() error {
	for _, name := range linuxAtoms {
		reply, err := xproto.InternAtom(b.conn, false, uint16(len(name)), name).Reply()
		if err != nil {
			return err
		}
		if reply == nil {
			return fmt.Errorf("atom %s not found", name)
		}
		b.atoms[name] = reply.Atom
	}
	return nil
}

// atom assumes b.mu is held.
func (b *linuxBackend) atom(name string) xproto.Atom {
	if a, ok := b.atoms[name]; ok {
		return a
	}
	reply, err := xproto.InternAtom(b.conn, false, uint16(len(name)), name).Reply()
	if err != nil || reply == nil {
		return 0
	}
	b.atoms[name] = reply.Atom
	return reply.Atom
}

// prop assumes b.mu is held.
func (b *linuxBackend) prop(win xproto.Window, name string, longLen uint32) (xproto.Atom, byte, []byte, error) {
	a := b.atom(name)
	if a == 0 {
		return 0, 0, nil, errors.New("missing atom " + name)
	}
	reply, err := xproto.GetProperty(b.conn, false, win, a, xproto.AtomAny, 0, longLen).Reply()
	if err != nil {
		return 0, 0, nil, err
	}
	if reply == nil {
		return 0, 0, nil, errors.New("empty reply")
	}
	return reply.Type, reply.Format, reply.Value, nil
}

func (b *linuxBackend) atomList(win xproto.Window, name string) []xproto.Atom {
	_, format, val, err := b.prop(win, name, 1<<16)
	if err != nil || format != 32 {
		return nil
	}
	n := len(val) / 4
	out := make([]xproto.Atom, 0, n)
	for i := 0; i < n; i++ {
		out = append(out, xproto.Atom(b.order.Uint32(val[i*4:])))
	}
	return out
}

func (b *linuxBackend) windowListLocked() []xproto.Window {
	for _, propName := range []string{"_NET_CLIENT_LIST_STACKING", "_NET_CLIENT_LIST"} {
		_, format, val, err := b.prop(b.root, propName, 1<<16)
		if err != nil || format != 32 {
			continue
		}
		n := len(val) / 4
		out := make([]xproto.Window, 0, n)
		for i := 0; i < n; i++ {
			out = append(out, xproto.Window(b.order.Uint32(val[i*4:])))
		}
		return out
	}
	return nil
}

type frameExtents struct{ left, right, top, bottom int }

func (b *linuxBackend) frameExtentsLocked(win xproto.Window) frameExtents {
	_, format, val, err := b.prop(win, "_NET_FRAME_EXTENTS", 4)
	if err != nil || format != 32 || len(val) < 16 {
		return frameExtents{}
	}
	return frameExtents{
		left:   int(int32(b.order.Uint32(val[0:]))),
		right:  int(int32(b.order.Uint32(val[4:]))),
		top:    int(int32(b.order.Uint32(val[8:]))),
		bottom: int(int32(b.order.Uint32(val[12:]))),
	}
}

func (b *linuxBackend) frameRectLocked(win xproto.Window) (model.Rect, bool) {
	tr, err := xproto.TranslateCoordinates(b.conn, win, b.root, 0, 0).Reply()
	if err != nil || tr == nil {
		return model.Rect{}, false
	}
	geo, err := xproto.GetGeometry(b.conn, xproto.Drawable(win)).Reply()
	if err != nil || geo == nil || geo.Width == 0 || geo.Height == 0 {
		return model.Rect{}, false
	}
	ext := b.frameExtentsLocked(win)
	return model.Rect{
		X: int(tr.DstX) - ext.left,
		Y: int(tr.DstY) - ext.top,
		W: int(geo.Width) + ext.left + ext.right,
		H: int(geo.Height) + ext.top + ext.bottom,
	}, true
}

func (b *linuxBackend) stateLocked(win xproto.Window) (hidden, maxV, maxH, full bool) {
	for _, a := range b.atomList(win, "_NET_WM_STATE") {
		switch a {
		case b.atom("_NET_WM_STATE_HIDDEN"):
			hidden = true
		case b.atom("_NET_WM_STATE_MAXIMIZED_VERT"):
			maxV = true
		case b.atom("_NET_WM_STATE_MAXIMIZED_HORZ"):
			maxH = true
		case b.atom("_NET_WM_STATE_FULLSCREEN"):
			full = true
		}
	}
	return
}

var linuxSkippedTypes = []string{
	"_NET_WM_WINDOW_TYPE_DOCK", "_NET_WM_WINDOW_TYPE_DESKTOP",
	"_NET_WM_WINDOW_TYPE_TOOLBAR", "_NET_WM_WINDOW_TYPE_MENU",
	"_NET_WM_WINDOW_TYPE_UTILITY", "_NET_WM_WINDOW_TYPE_SPLASH",
	"_NET_WM_WINDOW_TYPE_POPUP_MENU", "_NET_WM_WINDOW_TYPE_DROPDOWN_MENU",
}

func (b *linuxBackend) skipTypeLocked(win xproto.Window) bool {
	types := b.atomList(win, "_NET_WM_WINDOW_TYPE")
	if len(types) == 0 {
		return false
	}
	hasNormal := false
	for _, t := range types {
		if t == b.atom("_NET_WM_WINDOW_TYPE_NORMAL") || t == b.atom("_NET_WM_WINDOW_TYPE_DIALOG") {
			hasNormal = true
		}
	}
	if hasNormal {
		return false
	}
	for _, t := range types {
		for _, n := range linuxSkippedTypes {
			if t == b.atom(n) {
				return true
			}
		}
	}
	return false
}

func (b *linuxBackend) appName(pid uint32) string {
	if pid == 0 {
		return ""
	}
	b.mu.Lock()
	if name, ok := b.appCache[pid]; ok {
		b.mu.Unlock()
		return name
	}
	b.mu.Unlock()
	name := ""
	if data, err := os.ReadFile(fmt.Sprintf("/proc/%d/comm", pid)); err == nil {
		name = strings.TrimSpace(string(data))
	}
	if name == "" {
		if exe, err := os.Readlink(fmt.Sprintf("/proc/%d/exe", pid)); err == nil {
			name = strings.TrimSuffix(filepath.Base(exe), filepath.Ext(exe))
		}
	}
	if name == "" {
		name = "PID " + strconv.FormatUint(uint64(pid), 10)
	}
	b.mu.Lock()
	if len(b.appCache) > 512 {
		b.appCache = map[uint32]string{}
	}
	b.appCache[pid] = name
	b.mu.Unlock()
	return name
}

func (b *linuxBackend) Windows() ([]model.WindowInfo, error) {
	b.mu.Lock()
	defer b.mu.Unlock()
	ownPID := uint32(os.Getpid())
	wins := b.windowListLocked()
	// _NET_CLIENT_LIST_STACKING is bottom-to-top; present top-most first.
	out := make([]model.WindowInfo, 0, len(wins))
	for i := len(wins) - 1; i >= 0; i-- {
		win := wins[i]
		if win == 0 || b.skipTypeLocked(win) {
			continue
		}
		var pid uint32
		if _, format, val, err := b.prop(win, "_NET_WM_PID", 1); err == nil && format == 32 && len(val) >= 4 {
			pid = b.order.Uint32(val)
		}
		if pid == ownPID {
			continue
		}
		// Prefer _NET_WM_NAME, fall back to WM_NAME.
		title := ""
		if _, format, val, err := b.prop(win, "_NET_WM_NAME", 1<<16); err == nil && format == 8 {
			title = string(val)
		}
		if title == "" {
			if _, format, val, err := b.prop(win, "WM_NAME", 1<<16); err == nil && format == 8 {
				title = string(val)
			}
		}
		title = strings.TrimSpace(title)
		app := b.appName(pid)
		if title == "" && app == "" {
			continue
		}
		if title == "" {
			title = app
		}
		frame, ok := b.frameRectLocked(win)
		if !ok || frame.W < 40 || frame.H < 20 {
			continue
		}
		hidden, _, _, _ := b.stateLocked(win)
		out = append(out, model.WindowInfo{
			ID:        strconv.FormatUint(uint64(win), 16),
			Title:     title,
			App:       app,
			Icon:      b.iconLocked(win),
			PID:       pid,
			Rect:      frame,
			Minimized: hidden,
		})
	}
	return out, nil
}

func (b *linuxBackend) iconLocked(win xproto.Window) string {
	if url, ok := b.iconCache[win]; ok {
		return url
	}
	_, format, val, err := b.prop(win, "_NET_WM_ICON", 1<<18)
	if err != nil || format != 32 || len(val) < 8 {
		return ""
	}
	url := iconFromARGBProperty(val, b.order)
	if url != "" {
		if len(b.iconCache) > 256 {
			b.iconCache = map[xproto.Window]string{}
		}
		b.iconCache[win] = url
	}
	return url
}

// iconFromARGBProperty decodes the _NET_WM_ICON format: a sequence of
// (width, height, ARGB pixels) images. It picks the image closest to 32px.
func iconFromARGBProperty(val []byte, order binary.ByteOrder) string {
	off := 0
	bestW, bestH := 0, 0
	bestScore := math.Inf(1)
	var bestPix []byte
	for off+8 <= len(val) {
		w := int(order.Uint32(val[off:]))
		h := int(order.Uint32(val[off+4:]))
		off += 8
		if w <= 0 || h <= 0 || w > 512 || h > 512 {
			break
		}
		size := w * h * 4
		if off+size > len(val) {
			break
		}
		score := math.Abs(math.Log(float64(w) / 32.0))
		if w < 16 || h < 16 {
			score += 2
		}
		if score < bestScore {
			bestScore = score
			bestW, bestH = w, h
			bestPix = val[off : off+size]
		}
		off += size
	}
	if bestW == 0 || bestPix == nil {
		return ""
	}
	img := image.NewNRGBA(image.Rect(0, 0, bestW, bestH))
	for i := 0; i < bestW*bestH; i++ {
		px := order.Uint32(bestPix[i*4:])
		a := uint8(px >> 24)
		r := uint8(px >> 16)
		g := uint8(px >> 8)
		bl := uint8(px)
		if a == 0 && (r|g|bl) != 0 {
			a = 255
		}
		img.Pix[i*4+0] = r
		img.Pix[i*4+1] = g
		img.Pix[i*4+2] = bl
		img.Pix[i*4+3] = a
	}
	var buf bytes.Buffer
	if err := png.Encode(&buf, img); err != nil {
		return ""
	}
	return "data:image/png;base64," + base64.StdEncoding.EncodeToString(buf.Bytes())
}

func (b *linuxBackend) workAreasLocked() ([]model.Rect, error) {
	_, format, val, err := b.prop(b.root, "_NET_WORKAREA", 1<<16)
	if err != nil || format != 32 || len(val) < 16 {
		return nil, nil
	}
	desktop := uint32(0)
	if _, f, v, err := b.prop(b.root, "_NET_CURRENT_DESKTOP", 1); err == nil && f == 32 && len(v) >= 4 {
		desktop = b.order.Uint32(v)
	}
	n := len(val) / 16
	var out []model.Rect
	for i := 0; i < n; i++ {
		off := i * 16
		r := model.Rect{
			X: int(int32(b.order.Uint32(val[off:]))),
			Y: int(int32(b.order.Uint32(val[off+4:]))),
			W: int(int32(b.order.Uint32(val[off+8:]))),
			H: int(int32(b.order.Uint32(val[off+12:]))),
		}
		if r.W > 0 && r.H > 0 {
			out = append(out, r)
		}
	}
	if len(out) == 0 {
		return nil, nil
	}
	if int(desktop) < len(out) {
		return []model.Rect{out[desktop]}, nil
	}
	return []model.Rect{out[0]}, nil
}

func intersectRect(a, b model.Rect) model.Rect {
	x1 := maxInt(a.X, b.X)
	y1 := maxInt(a.Y, b.Y)
	x2 := minInt(a.X+a.W, b.X+b.W)
	y2 := minInt(a.Y+a.H, b.Y+b.H)
	if x2 <= x1 || y2 <= y1 {
		return model.Rect{}
	}
	return model.Rect{X: x1, Y: y1, W: x2 - x1, H: y2 - y1}
}

func maxInt(a, b int) int {
	if a > b {
		return a
	}
	return b
}

func minInt(a, b int) int {
	if a < b {
		return a
	}
	return b
}

func (b *linuxBackend) Monitors() ([]model.Monitor, error) {
	b.mu.Lock()
	defer b.mu.Unlock()
	var monitors []model.Monitor
	var primaryOutput randr.Output
	if b.hasRandr {
		if p, err := randr.GetOutputPrimary(b.conn, b.root).Reply(); err == nil && p != nil {
			primaryOutput = p.Output
		}
		res, err := randr.GetScreenResourcesCurrent(b.conn, b.root).Reply()
		if err == nil && res != nil {
			seen := map[string]int{}
			for _, output := range res.Outputs {
				oi, err := randr.GetOutputInfo(b.conn, output, res.ConfigTimestamp).Reply()
				if err != nil || oi == nil || oi.Connection != randr.ConnectionConnected || oi.Crtc == 0 {
					continue
				}
				ci, err := randr.GetCrtcInfo(b.conn, oi.Crtc, res.ConfigTimestamp).Reply()
				if err != nil || ci == nil || ci.Width == 0 || ci.Height == 0 {
					continue
				}
				name := strings.TrimSpace(string(oi.Name))
				if name == "" {
					name = fmt.Sprintf("OUTPUT-%d", len(monitors)+1)
				}
				base := name
				if seen[base] > 0 {
					name = fmt.Sprintf("%s-%d", base, seen[base]+1)
				}
				seen[base]++
				monitors = append(monitors, model.Monitor{
					ID:      name,
					Name:    name,
					Primary: output == primaryOutput,
					Bounds:  model.Rect{X: int(ci.X), Y: int(ci.Y), W: int(ci.Width), H: int(ci.Height)},
					Scale:   1,
				})
			}
		}
	}
	if len(monitors) == 0 {
		// Fallback: single screen using the root geometry.
		w, h := b.screenW, b.screenH
		if w == 0 {
			w = 1920
		}
		if h == 0 {
			h = 1080
		}
		monitors = append(monitors, model.Monitor{
			ID: "screen", Name: "screen", Primary: true,
			Bounds: model.Rect{W: w, H: h}, Scale: 1,
		})
	}
	workAreas, _ := b.workAreasLocked()
	for i := range monitors {
		m := &monitors[i]
		m.Rect = m.Bounds
		if len(workAreas) > 0 {
			if wa := intersectRect(workAreas[0], m.Bounds); wa.W > 0 && wa.H > 0 {
				m.Rect = wa
			}
		}
	}
	// Primary first, then left-to-right.
	for i := 0; i < len(monitors); i++ {
		for j := i + 1; j < len(monitors); j++ {
			a, c := monitors[i], monitors[j]
			if (c.Primary && !a.Primary) || (a.Primary == c.Primary && (c.Bounds.X < a.Bounds.X || (c.Bounds.X == a.Bounds.X && c.Bounds.Y < a.Bounds.Y))) {
				monitors[i], monitors[j] = monitors[j], monitors[i]
			}
		}
	}
	return monitors, nil
}

func (b *linuxBackend) sendEventLocked(dest xproto.Window, mask uint32, ev xproto.ClientMessageEvent) {
	ev.Sequence = 0
	ev.Format = 32
	xproto.SendEvent(b.conn, false, dest, mask, string(ev.Bytes()))
}

func (b *linuxBackend) stateMessageLocked(win xproto.Window, action uint32, atoms ...xproto.Atom) {
	var data [5]uint32
	data[0] = action
	if len(atoms) > 0 {
		data[1] = uint32(atoms[0])
	}
	if len(atoms) > 1 {
		data[2] = uint32(atoms[1])
	}
	data[3] = 2 // source indication: pager
	ev := xproto.ClientMessageEvent{
		Window: win,
		Type:   b.atom("_NET_WM_STATE"),
		Data:   xproto.ClientMessageDataUnionData32New(data[:]),
	}
	b.sendEventLocked(b.root, xproto.EventMaskSubstructureRedirect|xproto.EventMaskSubstructureNotify, ev)
}

func (b *linuxBackend) Snap(windowID string, rect model.Rect) error {
	xid, err := strconv.ParseUint(windowID, 16, 32)
	if err != nil || xid == 0 {
		return fmt.Errorf("无效的窗口标识: %q", windowID)
	}
	win := xproto.Window(xid)
	if rect.W < 1 || rect.H < 1 {
		return errors.New("无效的分屏区域")
	}
	b.mu.Lock()
	defer b.mu.Unlock()

	hidden, maxV, maxH, full := b.stateLocked(win)
	if hidden {
		xproto.MapWindow(b.conn, win).Check()
	}
	if maxV || maxH {
		b.stateMessageLocked(win, 0, b.atom("_NET_WM_STATE_MAXIMIZED_VERT"), b.atom("_NET_WM_STATE_MAXIMIZED_HORZ"))
	}
	if full {
		b.stateMessageLocked(win, 0, b.atom("_NET_WM_STATE_FULLSCREEN"), 0)
	}
	ext := b.frameExtentsLocked(win)
	cx := rect.X + ext.left
	cy := rect.Y + ext.top
	cw := rect.W - ext.left - ext.right
	ch := rect.H - ext.top - ext.bottom
	if cw < 1 {
		cw = rect.W
	}
	if ch < 1 {
		ch = rect.H
	}
	// _NET_MOVERESIZE_WINDOW: gravity in low byte, flags in bits 8-11 (all),
	// source indication in bits 12-15 (2 = pager).
	data0 := uint32(xproto.GravityStatic) | (0x0F << 8) | (2 << 12)
	data := [5]uint32{data0, uint32(int32(cx)), uint32(int32(cy)), uint32(int32(cw)), uint32(int32(ch))}
	ev := xproto.ClientMessageEvent{
		Window: win,
		Type:   b.atom("_NET_MOVERESIZE_WINDOW"),
		Data:   xproto.ClientMessageDataUnionData32New(data[:]),
	}
	b.sendEventLocked(b.root, xproto.EventMaskSubstructureRedirect|xproto.EventMaskSubstructureNotify, ev)
	// Raise without requiring focus.
	xproto.ConfigureWindow(b.conn, win, xproto.ConfigWindowStackMode, []uint32{xproto.StackModeAbove})
	return nil
}

// windowAtLocked finds the top-most visible client window whose frame contains
// the given root coordinates. b.mu must be held.
func (b *linuxBackend) windowAtLocked(x, y int) (xproto.Window, model.Rect) {
	wins := b.windowListLocked()
	for i := len(wins) - 1; i >= 0; i-- {
		win := wins[i]
		if win == 0 || b.skipTypeLocked(win) {
			continue
		}
		if hidden, _, _, _ := b.stateLocked(win); hidden {
			continue
		}
		frame, ok := b.frameRectLocked(win)
		if !ok {
			continue
		}
		if frame.Contains(x, y) {
			return win, frame
		}
	}
	return 0, model.Rect{}
}

// WatchDrag polls the pointer on a low-frequency timer and switches to a fast
// timer while button 1 is held. This uses no extra X extensions and keeps the
// idle cost negligible.
func (b *linuxBackend) WatchDrag(cb func(DragEvent)) {
	go func() {
		type pressState struct {
			x, y  int
			win   xproto.Window
			frame model.Rect
		}
		var press *pressState
		moved := false
		const idlePoll = 80 * time.Millisecond
		const activePoll = 16 * time.Millisecond
		for {
			interval := idlePoll
			b.mu.Lock()
			qp, err := xproto.QueryPointer(b.conn, b.root).Reply()
			b.mu.Unlock()
			if err != nil || qp == nil {
				time.Sleep(500 * time.Millisecond)
				continue
			}
			x, y := int(qp.RootX), int(qp.RootY)
			down := qp.Mask&xproto.KeyButMaskButton1 != 0
			if press == nil {
				if down {
					press = &pressState{x: x, y: y}
					b.mu.Lock()
					press.win, press.frame = b.windowAtLocked(x, y)
					b.mu.Unlock()
					moved = false
					interval = activePoll
				}
			} else {
				interval = activePoll
				if absInt(x-press.x) > 6 || absInt(y-press.y) > 6 {
					moved = true
				}
				if !down {
					if moved && press.win != 0 {
						b.mu.Lock()
						cur, ok := b.frameRectLocked(press.win)
						b.mu.Unlock()
						if ok && rectDiff(cur, press.frame) > 4 {
							cb(DragEvent{
								WindowID: strconv.FormatUint(uint64(press.win), 16),
								Rect:     cur,
							})
						}
					}
					press = nil
					moved = false
					interval = idlePoll
				}
			}
			time.Sleep(interval)
		}
	}()
}

func absInt(v int) int {
	if v < 0 {
		return -v
	}
	return v
}

func rectDiff(a, b model.Rect) int {
	d := absInt(a.X-b.X) + absInt(a.Y-b.Y) + absInt(a.W-b.W) + absInt(a.H-b.H)
	return d
}
