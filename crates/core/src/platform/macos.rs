use std::ffi::{c_char, CStr, CString};
use std::ptr;
use std::sync::mpsc;
use std::sync::{Mutex, OnceLock};

use serde::Deserialize;

use super::{Backend, DragEvent, PERM_NEEDS_ACCESSIBILITY, PERM_OK};
use crate::model::{Monitor, Rect, WindowInfo};

extern "C" {
    fn ss_darwin_monitors_json() -> *mut c_char;
    fn ss_darwin_windows_json() -> *mut c_char;
    fn ss_darwin_snap(window_id: *const c_char, x: i32, y: i32, w: i32, h: i32) -> i32;
    fn ss_darwin_trusted() -> i32;
    fn ss_darwin_request_trusted();
    fn ss_darwin_start_drag_monitor();
    fn ss_darwin_free(p: *mut c_char);
}

static DRAG_SINK: OnceLock<Mutex<Option<mpsc::Sender<DragEvent>>>> = OnceLock::new();

fn drag_sink() -> &'static Mutex<Option<mpsc::Sender<DragEvent>>> {
    DRAG_SINK.get_or_init(|| Mutex::new(None))
}

#[derive(Deserialize)]
struct RawMonitor {
    id: String,
    name: String,
    primary: bool,
    rect: [i32; 4],
    bounds: [i32; 4],
    scale: f64,
}

#[derive(Deserialize)]
struct RawWindow {
    id: String,
    #[serde(default)]
    pid: u32,
    title: String,
    app: String,
    #[serde(default)]
    icon: String,
    rect: [i32; 4],
    #[serde(default)]
    minimized: bool,
}

#[derive(Deserialize)]
struct RawDrag {
    id: String,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    #[serde(default)]
    cx: Option<i32>,
    #[serde(default)]
    cy: Option<i32>,
}

fn rect_from(a: [i32; 4]) -> Rect {
    Rect {
        x: a[0],
        y: a[1],
        w: a[2],
        h: a[3],
    }
}

fn take_c_string(ptr: *mut c_char) -> String {
    if ptr.is_null() {
        return String::new();
    }
    let s = unsafe { CStr::from_ptr(ptr) }
        .to_string_lossy()
        .into_owned();
    unsafe { ss_darwin_free(ptr) };
    s
}

pub struct MacosBackend;

impl MacosBackend {
    pub fn new() -> Self {
        Self
    }
}

impl Backend for MacosBackend {
    fn name(&self) -> &'static str {
        "darwin"
    }

    fn monitors(&self) -> Result<Vec<Monitor>, String> {
        let data = take_c_string(unsafe { ss_darwin_monitors_json() });
        if data.is_empty() {
            return Err("读取显示器信息失败".into());
        }
        let raw: Vec<RawMonitor> =
            serde_json::from_str(&data).map_err(|e| format!("解析显示器信息失败: {e}"))?;
        let out: Vec<Monitor> = raw
            .into_iter()
            .map(|m| Monitor {
                id: m.id,
                name: m.name,
                primary: m.primary,
                rect: rect_from(m.rect),
                bounds: rect_from(m.bounds),
                scale: m.scale,
            })
            .collect();
        if out.is_empty() {
            return Err("未检测到显示器".into());
        }
        Ok(out)
    }

    fn windows(&self) -> Result<Vec<WindowInfo>, String> {
        let data = take_c_string(unsafe { ss_darwin_windows_json() });
        if data.is_empty() {
            return Ok(Vec::new());
        }
        let raw: Vec<RawWindow> =
            serde_json::from_str(&data).map_err(|e| format!("解析窗口列表失败: {e}"))?;
        Ok(raw
            .into_iter()
            .map(|w| WindowInfo {
                id: w.id,
                title: w.title,
                app: w.app,
                icon: w.icon,
                pid: w.pid,
                rect: rect_from(w.rect),
                minimized: w.minimized,
            })
            .collect())
    }

    fn snap(&self, window_id: &str, rect: Rect) -> Result<(), String> {
        let cid = CString::new(window_id).map_err(|_| "无效的窗口标识".to_string())?;
        let rc = unsafe { ss_darwin_snap(cid.as_ptr(), rect.x, rect.y, rect.w, rect.h) };
        if rc == 0 {
            return Ok(());
        }
        if unsafe { ss_darwin_trusted() } == 0 {
            return Err(
                "需要辅助功能权限：请在系统设置 → 隐私与安全性 → 辅助功能中允许本应用".into(),
            );
        }
        Err(format!(
            "无法调整该窗口（可能未授予辅助功能权限，或窗口不支持缩放） (code {rc})"
        ))
    }

    fn watch_drag(&self, cb: Box<dyn Fn(DragEvent) + Send + Sync>) {
        let (tx, rx) = mpsc::channel::<DragEvent>();
        *drag_sink().lock().unwrap() = Some(tx);
        std::thread::spawn(move || {
            while let Ok(ev) = rx.recv() {
                cb(ev);
            }
        });
        unsafe { ss_darwin_start_drag_monitor() };
    }

    fn permission(&self) -> &'static str {
        if unsafe { ss_darwin_trusted() } != 0 {
            PERM_OK
        } else {
            PERM_NEEDS_ACCESSIBILITY
        }
    }

    fn request_permission(&self) {
        unsafe { ss_darwin_request_trusted() };
    }

    fn notice(&self) -> String {
        String::new()
    }

    fn can_drag_snap(&self) -> bool {
        true
    }
}

#[no_mangle]
pub unsafe extern "C" fn ss_darwin_drag_event(payload: *mut c_char) {
    if payload.is_null() {
        return;
    }
    let data = CStr::from_ptr(payload).to_string_lossy().into_owned();
    ss_darwin_free(payload);
    let Ok(raw) = serde_json::from_str::<RawDrag>(&data) else {
        return;
    };
    if raw.id.is_empty() {
        return;
    }
    let ev = DragEvent {
        window_id: raw.id,
        rect: Rect {
            x: raw.x,
            y: raw.y,
            w: raw.w,
            h: raw.h,
        },
        cursor: raw.cx.zip(raw.cy),
    };
    if let Ok(guard) = drag_sink().lock() {
        if let Some(tx) = guard.as_ref() {
            let _ = tx.send(ev);
        }
    }
}
