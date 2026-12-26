use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use x11rb::connection::Connection;
use x11rb::protocol::randr::{self, ConnectionExt as RandrExt};
use x11rb::protocol::xproto::{
    Atom, AtomEnum, ClientMessageEvent, ConfigureWindowAux, ConnectionExt as XprotoExt, EventMask,
    KeyButMask, StackMode, Window,
};
use x11rb::rust_connection::RustConnection;

use super::{png_data_url, Backend, DragEvent, PERM_OK, PERM_UNSUPPORTED};
use crate::model::{Monitor, Rect, WindowInfo};

const ATOM_NAMES: &[&str] = &[
    "_NET_CLIENT_LIST_STACKING",
    "_NET_CLIENT_LIST",
    "_NET_WM_NAME",
    "UTF8_STRING",
    "_NET_WM_PID",
    "_NET_WM_ICON",
    "_NET_FRAME_EXTENTS",
    "_NET_WM_STATE",
    "_NET_WM_STATE_HIDDEN",
    "_NET_WM_STATE_MAXIMIZED_VERT",
    "_NET_WM_STATE_MAXIMIZED_HORZ",
    "_NET_WM_STATE_FULLSCREEN",
    "_NET_WORKAREA",
    "_NET_CURRENT_DESKTOP",
    "_NET_MOVERESIZE_WINDOW",
    "_NET_WM_WINDOW_TYPE",
    "_NET_WM_WINDOW_TYPE_NORMAL",
    "_NET_WM_WINDOW_TYPE_DIALOG",
    "_NET_WM_WINDOW_TYPE_DOCK",
    "_NET_WM_WINDOW_TYPE_DESKTOP",
    "_NET_WM_WINDOW_TYPE_TOOLBAR",
    "_NET_WM_WINDOW_TYPE_MENU",
    "_NET_WM_WINDOW_TYPE_UTILITY",
    "_NET_WM_WINDOW_TYPE_SPLASH",
    "_NET_WM_WINDOW_TYPE_POPUP_MENU",
    "_NET_WM_WINDOW_TYPE_DROPDOWN_MENU",
    "WM_NAME",
    "STRING",
];

const SKIPPED_TYPES: &[&str] = &[
    "_NET_WM_WINDOW_TYPE_DOCK",
    "_NET_WM_WINDOW_TYPE_DESKTOP",
    "_NET_WM_WINDOW_TYPE_TOOLBAR",
    "_NET_WM_WINDOW_TYPE_MENU",
    "_NET_WM_WINDOW_TYPE_UTILITY",
    "_NET_WM_WINDOW_TYPE_SPLASH",
    "_NET_WM_WINDOW_TYPE_POPUP_MENU",
    "_NET_WM_WINDOW_TYPE_DROPDOWN_MENU",
];

pub struct LinuxBackend {
    x11: Option<Arc<Mutex<X11State>>>,
    notice: String,
}

impl LinuxBackend {
    pub fn new() -> Self {
        let wayland = !std::env::var("WAYLAND_DISPLAY")
            .unwrap_or_default()
            .is_empty()
            || std::env::var("XDG_SESSION_TYPE")
                .map(|v| v.eq_ignore_ascii_case("wayland"))
                .unwrap_or(false);
        if std::env::var("DISPLAY").unwrap_or_default().is_empty() {
            let notice = if wayland {
                "当前为纯 Wayland 会话：系统协议不允许第三方程序移动其它应用的窗口，分屏拖放不可用。请改用 Xorg/X11 会话。"
            } else {
                "未检测到 X11 显示服务 (DISPLAY)。纯 Wayland 会话不允许移动其它应用的窗口，请使用 Xorg/X11 会话。"
            };
            return Self {
                x11: None,
                notice: notice.to_string(),
            };
        }
        let (conn, screen_num) = match x11rb::connect(None) {
            Ok(v) => v,
            Err(e) => {
                return Self {
                    x11: None,
                    notice: format!("无法连接 X11 显示服务: {e}"),
                }
            }
        };
        let setup = conn.setup();
        if setup.roots.is_empty() {
            return Self {
                x11: None,
                notice: "X11 显示服务未返回屏幕信息".into(),
            };
        }
        let root = setup.roots[screen_num].root;
        let screen_w = setup.roots[screen_num].width_in_pixels as i32;
        let screen_h = setup.roots[screen_num].height_in_pixels as i32;
        let mut atoms = HashMap::new();
        for name in ATOM_NAMES {
            match intern_atom(&conn, name) {
                Some(a) => {
                    atoms.insert((*name).to_string(), a);
                }
                None => {
                    return Self {
                        x11: None,
                        notice: format!("初始化 X11 原子失败: {name}"),
                    }
                }
            }
        }
        let notice = if wayland {
            "检测到 Wayland：仅能管理 X11/XWayland 窗口，原生 Wayland 窗口无法移动。完整支持请使用 Xorg 会话。"
        } else {
            ""
        };
        let state = X11State {
            conn,
            root,
            screen_w,
            screen_h,
            atoms,
            icon_cache: HashMap::new(),
            app_cache: HashMap::new(),
        };
        Self {
            x11: Some(Arc::new(Mutex::new(state))),
            notice: notice.to_string(),
        }
    }
}

impl Default for LinuxBackend {
    fn default() -> Self {
        Self::new()
    }
}

fn intern_atom(conn: &RustConnection, name: &str) -> Option<Atom> {
    conn.intern_atom(false, name.as_bytes())
        .ok()?
        .reply()
        .ok()
        .map(|r| r.atom)
}

struct X11State {
    conn: RustConnection,
    root: Window,
    screen_w: i32,
    screen_h: i32,
    atoms: HashMap<String, Atom>,
    icon_cache: HashMap<Window, String>,
    app_cache: HashMap<u32, String>,
}

impl X11State {
    fn atom(&mut self, name: &str) -> Atom {
        if let Some(a) = self.atoms.get(name) {
            return *a;
        }
        let a = intern_atom(&self.conn, name).unwrap_or(0);
        self.atoms.insert(name.to_string(), a);
        a
    }

    fn prop_u32s(&mut self, win: Window, name: &str, long_len: u32) -> Option<Vec<u32>> {
        let a = self.atom(name);
        if a == 0 {
            return None;
        }
        let reply = self
            .conn
            .get_property(false, win, a, AtomEnum::ANY, 0, long_len)
            .ok()?
            .reply()
            .ok()?;
        if reply.format != 32 {
            return None;
        }
        let values: Vec<u32> = reply.value32()?.collect();
        Some(values)
    }

    fn prop_bytes(&mut self, win: Window, name: &str, long_len: u32) -> Option<Vec<u8>> {
        let a = self.atom(name);
        if a == 0 {
            return None;
        }
        let reply = self
            .conn
            .get_property(false, win, a, AtomEnum::ANY, 0, long_len)
            .ok()?
            .reply()
            .ok()?;
        if reply.format != 8 {
            return None;
        }
        Some(reply.value)
    }

    fn window_list(&mut self) -> Vec<Window> {
        for prop in ["_NET_CLIENT_LIST_STACKING", "_NET_CLIENT_LIST"] {
            if let Some(vals) = self.prop_u32s(self.root, prop, 1 << 16) {
                return vals;
            }
        }
        Vec::new()
    }

    fn frame_extents(&mut self, win: Window) -> (i32, i32, i32, i32) {
        match self.prop_u32s(win, "_NET_FRAME_EXTENTS", 4) {
            Some(v) if v.len() >= 4 => (v[0] as i32, v[1] as i32, v[2] as i32, v[3] as i32),
            _ => (0, 0, 0, 0),
        }
    }

    fn frame_rect(&mut self, win: Window) -> Option<Rect> {
        let tr = self
            .conn
            .translate_coordinates(win, self.root, 0, 0)
            .ok()?
            .reply()
            .ok()?;
        let geo = self.conn.get_geometry(win).ok()?.reply().ok()?;
        if geo.width == 0 || geo.height == 0 {
            return None;
        }
        let (left, right, top, bottom) = self.frame_extents(win);
        Some(Rect {
            x: tr.dst_x as i32 - left,
            y: tr.dst_y as i32 - top,
            w: geo.width as i32 + left + right,
            h: geo.height as i32 + top + bottom,
        })
    }

    fn window_state(&mut self, win: Window) -> (bool, bool, bool, bool) {
        let (mut hidden, mut max_v, mut max_h, mut full) = (false, false, false, false);
        if let Some(atoms) = self.prop_u32s(win, "_NET_WM_STATE", 1 << 16) {
            for a in atoms {
                if a == self.atom("_NET_WM_STATE_HIDDEN") {
                    hidden = true;
                } else if a == self.atom("_NET_WM_STATE_MAXIMIZED_VERT") {
                    max_v = true;
                } else if a == self.atom("_NET_WM_STATE_MAXIMIZED_HORZ") {
                    max_h = true;
                } else if a == self.atom("_NET_WM_STATE_FULLSCREEN") {
                    full = true;
                }
            }
        }
        (hidden, max_v, max_h, full)
    }

    fn skip_type(&mut self, win: Window) -> bool {
        let Some(types) = self.prop_u32s(win, "_NET_WM_WINDOW_TYPE", 1 << 16) else {
            return false;
        };
        if types.is_empty() {
            return false;
        }
        let normal = self.atom("_NET_WM_WINDOW_TYPE_NORMAL");
        let dialog = self.atom("_NET_WM_WINDOW_TYPE_DIALOG");
        if types.iter().any(|&t| t == normal || t == dialog) {
            return false;
        }
        for t in types {
            for name in SKIPPED_TYPES {
                if t == self.atom(name) {
                    return true;
                }
            }
        }
        false
    }

    fn app_name(&mut self, pid: u32) -> String {
        if pid == 0 {
            return String::new();
        }
        if let Some(name) = self.app_cache.get(&pid) {
            return name.clone();
        }
        let mut name = std::fs::read_to_string(format!("/proc/{pid}/comm"))
            .map(|s| s.trim().to_string())
            .unwrap_or_default();
        if name.is_empty() {
            if let Ok(exe) = std::fs::read_link(format!("/proc/{pid}/exe")) {
                if let Some(stem) = exe.file_stem().and_then(|s| s.to_str()) {
                    name = stem.to_string();
                }
            }
        }
        if name.is_empty() {
            name = format!("PID {pid}");
        }
        if self.app_cache.len() > 512 {
            self.app_cache.clear();
        }
        self.app_cache.insert(pid, name.clone());
        name
    }

    fn icon(&mut self, win: Window) -> String {
        if let Some(url) = self.icon_cache.get(&win) {
            return url.clone();
        }
        let Some(vals) = self.prop_u32s(win, "_NET_WM_ICON", 1 << 18) else {
            return String::new();
        };
        let url = icon_from_argb_property(&vals);
        if !url.is_empty() {
            if self.icon_cache.len() > 256 {
                self.icon_cache.clear();
            }
            self.icon_cache.insert(win, url.clone());
        }
        url
    }

    fn work_areas(&mut self) -> Vec<Rect> {
        let Some(vals) = self.prop_u32s(self.root, "_NET_WORKAREA", 1 << 16) else {
            return Vec::new();
        };
        if vals.len() < 4 {
            return Vec::new();
        }
        let desktop = self
            .prop_u32s(self.root, "_NET_CURRENT_DESKTOP", 1)
            .and_then(|v| v.first().copied())
            .unwrap_or(0) as usize;
        let mut out = Vec::new();
        for chunk in vals.as_chunks::<4>().0 {
            let r = Rect {
                x: chunk[0] as i32,
                y: chunk[1] as i32,
                w: chunk[2] as i32,
                h: chunk[3] as i32,
            };
            if r.w > 0 && r.h > 0 {
                out.push(r);
            }
        }
        if out.is_empty() {
            return out;
        }
        if desktop < out.len() {
            vec![out[desktop]]
        } else {
            vec![out[0]]
        }
    }

    fn monitors(&mut self) -> Result<Vec<Monitor>, String> {
        let mut monitors: Vec<Monitor> = Vec::new();
        let mut primary_output: randr::Output = 0;
        if let Ok(reply) = self.conn.randr_get_output_primary(self.root) {
            if let Ok(r) = reply.reply() {
                primary_output = r.output;
            }
        }
        if let Ok(cookie) = self.conn.randr_get_screen_resources_current(self.root) {
            if let Ok(res) = cookie.reply() {
                let mut seen: HashMap<String, u32> = HashMap::new();
                for output in res.outputs {
                    let Ok(oi_cookie) = self
                        .conn
                        .randr_get_output_info(output, res.config_timestamp)
                    else {
                        continue;
                    };
                    let Ok(oi) = oi_cookie.reply() else {
                        continue;
                    };
                    if oi.connection != randr::Connection::CONNECTED || oi.crtc == 0 {
                        continue;
                    }
                    let Ok(ci_cookie) =
                        self.conn.randr_get_crtc_info(oi.crtc, res.config_timestamp)
                    else {
                        continue;
                    };
                    let Ok(ci) = ci_cookie.reply() else {
                        continue;
                    };
                    if ci.width == 0 || ci.height == 0 {
                        continue;
                    }
                    let mut name = String::from_utf8_lossy(&oi.name).trim().to_string();
                    if name.is_empty() {
                        name = format!("OUTPUT-{}", monitors.len() + 1);
                    }
                    let base = name.clone();
                    let cnt = seen.entry(base).or_insert(0);
                    *cnt += 1;
                    if *cnt > 1 {
                        name = format!("{name}-{}", *cnt);
                    }
                    monitors.push(Monitor {
                        id: name.clone(),
                        name,
                        primary: output == primary_output,
                        bounds: Rect {
                            x: ci.x as i32,
                            y: ci.y as i32,
                            w: ci.width as i32,
                            h: ci.height as i32,
                        },
                        rect: Rect::default(),
                        scale: 1.0,
                    });
                }
            }
        }
        if monitors.is_empty() {
            let w = if self.screen_w > 0 {
                self.screen_w
            } else {
                1920
            };
            let h = if self.screen_h > 0 {
                self.screen_h
            } else {
                1080
            };
            monitors.push(Monitor {
                id: "screen".into(),
                name: "screen".into(),
                primary: true,
                rect: Rect::default(),
                bounds: Rect { x: 0, y: 0, w, h },
                scale: 1.0,
            });
        }
        let work_areas = self.work_areas();
        for m in &mut monitors {
            m.rect = m.bounds;
            if let Some(wa) = work_areas.first() {
                if let Some(inter) = intersect_rect(*wa, m.bounds) {
                    m.rect = inter;
                }
            }
        }
        monitors.sort_by_key(|m| (!m.primary, m.bounds.x, m.bounds.y));
        Ok(monitors)
    }

    fn send_event(&self, dest: Window, mask: EventMask, ev: ClientMessageEvent) {
        let _ = self.conn.send_event(false, dest, mask, ev);
    }

    fn send_state(&mut self, win: Window, action: u32, a1: Atom, a2: Atom) {
        let type_atom = self.atom("_NET_WM_STATE");
        let data = [action, a1, a2, 2, 0];
        let ev = ClientMessageEvent::new(32, win, type_atom, data);
        self.send_event(
            self.root,
            EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY,
            ev,
        );
    }

    fn snap(&mut self, win: Window, rect: Rect) -> Result<(), String> {
        if rect.w < 1 || rect.h < 1 {
            return Err("无效的分屏区域".into());
        }
        let (hidden, max_v, max_h, full) = self.window_state(win);
        if hidden {
            let _ = self.conn.map_window(win).map(|c| c.check());
        }
        if max_v || max_h {
            let v = self.atom("_NET_WM_STATE_MAXIMIZED_VERT");
            let h = self.atom("_NET_WM_STATE_MAXIMIZED_HORZ");
            self.send_state(win, 0, v, h);
        }
        if full {
            let f = self.atom("_NET_WM_STATE_FULLSCREEN");
            self.send_state(win, 0, f, 0);
        }
        let (left, right, top, bottom) = self.frame_extents(win);
        let mut cx = rect.x + left;
        let mut cy = rect.y + top;
        let mut cw = rect.w - left - right;
        let mut ch = rect.h - top - bottom;
        if cw < 1 {
            cx = rect.x;
            cw = rect.w;
        }
        if ch < 1 {
            cy = rect.y;
            ch = rect.h;
        }
        // gravity=Static(0) | flags all (0x0F<<8) | source=pager (2<<12)
        let data0: u32 = (0x0F << 8) | (2 << 12);
        let data = [data0, cx as u32, cy as u32, cw as u32, ch as u32];
        let type_atom = self.atom("_NET_MOVERESIZE_WINDOW");
        let ev = ClientMessageEvent::new(32, win, type_atom, data);
        self.send_event(
            self.root,
            EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY,
            ev,
        );
        let aux = ConfigureWindowAux::new().stack_mode(StackMode::ABOVE);
        let _ = self.conn.configure_window(win, &aux);
        Ok(())
    }

    fn window_at(&mut self, x: i32, y: i32) -> Option<(Window, Rect)> {
        let wins = self.window_list();
        for &win in wins.iter().rev() {
            if win == 0 || self.skip_type(win) {
                continue;
            }
            let (hidden, _, _, _) = self.window_state(win);
            if hidden {
                continue;
            }
            if let Some(frame) = self.frame_rect(win) {
                if frame.contains(x, y) {
                    return Some((win, frame));
                }
            }
        }
        None
    }

    fn drag_tick(&mut self, press: &mut Option<Press>, moved: &mut bool) -> Option<DragEvent> {
        let qp = self.conn.query_pointer(self.root).ok()?.reply().ok()?;
        let x = qp.root_x as i32;
        let y = qp.root_y as i32;
        let down = qp.mask.contains(KeyButMask::BUTTON1);
        if press.is_none() {
            if down {
                let (win, frame) = self.window_at(x, y).unwrap_or((0, Rect::default()));
                *press = Some(Press { x, y, win, frame });
                *moved = false;
            }
            return None;
        }
        let p = press.as_mut().unwrap();
        if (x - p.x).abs() > 6 || (y - p.y).abs() > 6 {
            *moved = true;
        }
        if down {
            return None;
        }
        let mut out = None;
        if *moved && p.win != 0 {
            if let Some(cur) = self.frame_rect(p.win) {
                if rect_diff(cur, p.frame) > 4 {
                    out = Some(DragEvent {
                        window_id: format!("{:x}", p.win),
                        rect: cur,
                        cursor: Some((x, y)),
                    });
                }
            }
        }
        *press = None;
        *moved = false;
        out
    }
}

struct Press {
    x: i32,
    y: i32,
    win: Window,
    frame: Rect,
}

fn intersect_rect(a: Rect, b: Rect) -> Option<Rect> {
    let x1 = a.x.max(b.x);
    let y1 = a.y.max(b.y);
    let x2 = (a.x + a.w).min(b.x + b.w);
    let y2 = (a.y + a.h).min(b.y + b.h);
    if x2 <= x1 || y2 <= y1 {
        None
    } else {
        Some(Rect {
            x: x1,
            y: y1,
            w: x2 - x1,
            h: y2 - y1,
        })
    }
}

fn rect_diff(a: Rect, b: Rect) -> i32 {
    (a.x - b.x).abs() + (a.y - b.y).abs() + (a.w - b.w).abs() + (a.h - b.h).abs()
}

fn icon_from_argb_property(vals: &[u32]) -> String {
    let mut off = 0usize;
    let mut best: Option<(i32, i32, &[u32])> = None;
    let mut best_score = f64::INFINITY;
    while off + 2 <= vals.len() {
        let w = vals[off] as i32;
        let h = vals[off + 1] as i32;
        off += 2;
        if w <= 0 || h <= 0 || w > 512 || h > 512 {
            break;
        }
        let size = w as usize * h as usize;
        if off + size > vals.len() {
            break;
        }
        let mut score = (w as f64 / 32.0).ln().abs();
        if w < 16 || h < 16 {
            score += 2.0;
        }
        if score < best_score {
            best_score = score;
            best = Some((w, h, &vals[off..off + size]));
        }
        off += size;
    }
    let Some((w, h, pix)) = best else {
        return String::new();
    };
    let mut rgba = vec![0u8; w as usize * h as usize * 4];
    for (i, &px) in pix.iter().enumerate() {
        let mut a = (px >> 24) as u8;
        let r = (px >> 16) as u8;
        let g = (px >> 8) as u8;
        let b = px as u8;
        if a == 0 && (r | g | b) != 0 {
            a = 255;
        }
        rgba[i * 4] = r;
        rgba[i * 4 + 1] = g;
        rgba[i * 4 + 2] = b;
        rgba[i * 4 + 3] = a;
    }
    png_data_url(w as u32, h as u32, &rgba)
}

impl Backend for LinuxBackend {
    fn name(&self) -> &'static str {
        "linux"
    }

    fn monitors(&self) -> Result<Vec<Monitor>, String> {
        match &self.x11 {
            Some(x) => x.lock().unwrap().monitors(),
            None => Err(self.notice.clone()),
        }
    }

    fn windows(&self) -> Result<Vec<WindowInfo>, String> {
        let Some(x) = &self.x11 else {
            return Ok(Vec::new());
        };
        let mut st = x.lock().unwrap();
        let own_pid = std::process::id();
        let wins = st.window_list();
        let mut out = Vec::new();
        for &win in wins.iter().rev() {
            if win == 0 || st.skip_type(win) {
                continue;
            }
            let mut pid = 0u32;
            if let Some(vals) = st.prop_u32s(win, "_NET_WM_PID", 1) {
                if let Some(&v) = vals.first() {
                    pid = v;
                }
            }
            if pid == own_pid {
                continue;
            }
            let mut title = st
                .prop_bytes(win, "_NET_WM_NAME", 1 << 16)
                .map(|v| String::from_utf8_lossy(&v).trim().to_string())
                .unwrap_or_default();
            if title.is_empty() {
                title = st
                    .prop_bytes(win, "WM_NAME", 1 << 16)
                    .map(|v| String::from_utf8_lossy(&v).trim().to_string())
                    .unwrap_or_default();
            }
            let app = st.app_name(pid);
            if title.is_empty() && app.is_empty() {
                continue;
            }
            if title.is_empty() {
                title = app.clone();
            }
            let Some(frame) = st.frame_rect(win) else {
                continue;
            };
            if frame.w < 40 || frame.h < 20 {
                continue;
            }
            let (hidden, _, _, _) = st.window_state(win);
            let icon = st.icon(win);
            out.push(WindowInfo {
                id: format!("{win:x}"),
                title,
                app,
                icon,
                pid,
                rect: frame,
                minimized: hidden,
            });
        }
        Ok(out)
    }

    fn snap(&self, window_id: &str, rect: Rect) -> Result<(), String> {
        let Some(x) = &self.x11 else {
            return Err(self.notice.clone());
        };
        let win = u32::from_str_radix(window_id, 16)
            .map_err(|_| format!("无效的窗口标识: {window_id}"))?;
        if win == 0 {
            return Err(format!("无效的窗口标识: {window_id}"));
        }
        x.lock().unwrap().snap(win, rect)
    }

    fn watch_drag(&self, cb: Box<dyn Fn(DragEvent) + Send + Sync>) {
        let Some(x) = &self.x11 else {
            return;
        };
        let state = Arc::clone(x);
        std::thread::spawn(move || {
            let mut press: Option<Press> = None;
            let mut moved = false;
            loop {
                let interval = if press.is_some() {
                    Duration::from_millis(16)
                } else {
                    Duration::from_millis(80)
                };
                let ev = {
                    let mut st = state.lock().unwrap();
                    st.drag_tick(&mut press, &mut moved)
                };
                if let Some(ev) = ev {
                    cb(ev);
                }
                std::thread::sleep(interval);
            }
        });
    }

    fn permission(&self) -> &'static str {
        if self.x11.is_some() {
            PERM_OK
        } else {
            PERM_UNSUPPORTED
        }
    }

    fn request_permission(&self) {}

    fn notice(&self) -> String {
        self.notice.clone()
    }

    fn can_drag_snap(&self) -> bool {
        self.x11.is_some()
    }
}
