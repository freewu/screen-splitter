use std::collections::{HashMap, HashSet};
use std::ffi::c_void;
use std::mem::{size_of, zeroed};
use std::path::Path;
use std::ptr;
use std::sync::mpsc;
use std::sync::{Mutex, OnceLock};

use windows_sys::Win32::Foundation::{CloseHandle, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows_sys::Win32::Graphics::Dwm::{
    DwmGetWindowAttribute, DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS,
};
use windows_sys::Win32::Graphics::Gdi::{
    CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, EnumDisplayMonitors,
    GetMonitorInfoW, SelectObject, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS, HDC,
    HMONITOR, MONITORINFO, MONITORINFOEXW,
};
use windows_sys::Win32::System::Threading::{
    GetCurrentProcessId, OpenProcess, QueryFullProcessImageNameW, PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows_sys::Win32::UI::Accessibility::{SetWinEventHook, HWINEVENTHOOK};
use windows_sys::Win32::UI::HiDpi::{
    GetDpiForMonitor, SetProcessDpiAwarenessContext, MDT_EFFECTIVE_DPI,
};
use windows_sys::Win32::UI::Shell::ExtractIconExW;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    DispatchMessageW, DrawIconEx, EnumWindows, GetClassLongPtrW, GetClassNameW, GetCursorPos,
    GetMessageW, GetWindowLongPtrW, GetWindowRect, GetWindowTextLengthW, GetWindowTextW,
    GetWindowThreadProcessId, IsIconic, IsWindow, IsWindowVisible, IsZoomed, SendMessageTimeoutW,
    SetProcessDPIAware, SetWindowPos, ShowWindow, TranslateMessage, DI_NORMAL,
    EVENT_SYSTEM_MOVESIZEEND, GCLP_HICON, GCLP_HICONSM, GWL_EXSTYLE, GWL_STYLE, HICON, ICON_BIG,
    ICON_SMALL, ICON_SMALL2, MONITORINFOF_PRIMARY, MSG, SMTO_ABORTIFHUNG, SWP_ASYNCWINDOWPOS,
    SWP_NOACTIVATE, SWP_SHOWWINDOW, SW_RESTORE, SW_SHOWNOACTIVATE, WINEVENT_OUTOFCONTEXT,
    WINEVENT_SKIPOWNPROCESS, WM_GETICON, WS_CAPTION, WS_EX_TOOLWINDOW,
};

use super::{png_data_url, Backend, DragEvent, PERM_OK};
use crate::model::{Monitor, Rect, WindowInfo};

static DRAG_SINK: OnceLock<Mutex<Option<mpsc::Sender<DragEvent>>>> = OnceLock::new();

fn drag_sink() -> &'static Mutex<Option<mpsc::Sender<DragEvent>>> {
    DRAG_SINK.get_or_init(|| Mutex::new(None))
}

#[derive(Default)]
struct ProcMeta {
    app: String,
    icon: String,
}

#[derive(Default)]
struct WindowCtx {
    items: Vec<WindowInfo>,
    seen: HashSet<usize>,
    own_pid: u32,
    backend: *const WindowsBackend,
}

struct MonitorCtx {
    list: Vec<Monitor>,
}

pub struct WindowsBackend {
    meta_cache: Mutex<HashMap<String, ProcMeta>>,
}

impl Default for WindowsBackend {
    fn default() -> Self {
        Self::new()
    }
}

impl WindowsBackend {
    pub fn new() -> Self {
        unsafe {
            // PER_MONITOR_AWARE_V2 = -4
            if SetProcessDpiAwarenessContext((-4isize) as *mut c_void) == 0 {
                SetProcessDPIAware();
            }
        }
        Self {
            meta_cache: Mutex::new(HashMap::new()),
        }
    }

    fn proc_meta(&self, pid: u32, exe: &str) -> ProcMeta {
        let key = if exe.is_empty() {
            format!("pid:{pid}")
        } else {
            exe.to_string()
        };
        if let Ok(cache) = self.meta_cache.lock() {
            if let Some(meta) = cache.get(&key) {
                return ProcMeta {
                    app: meta.app.clone(),
                    icon: meta.icon.clone(),
                };
            }
        }
        let app = Path::new(exe)
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_string();
        let mut meta = ProcMeta {
            app,
            icon: String::new(),
        };
        if !exe.is_empty() {
            if let Some(hicon) = icon_from_exe(exe) {
                if let Some(url) = icon_to_data_url(hicon) {
                    meta.icon = url;
                }
                unsafe { windows_sys::Win32::UI::WindowsAndMessaging::DestroyIcon(hicon) };
            }
        }
        if let Ok(mut cache) = self.meta_cache.lock() {
            cache.insert(
                key,
                ProcMeta {
                    app: meta.app.clone(),
                    icon: meta.icon.clone(),
                },
            );
        }
        meta
    }

    fn window_icon(&self, hwnd: HWND, exe: &str, pid: u32, fallback: &str) -> String {
        // Icons returned by WM_GETICON / GetClassLongPtrW are owned by the window or
        // its class, so they must not be destroyed here.
        if let Some(hicon) = icon_from_window(hwnd) {
            if let Some(url) = icon_to_data_url(hicon) {
                return url;
            }
        }
        if !exe.is_empty() {
            let meta = self.proc_meta(pid, exe);
            if !meta.icon.is_empty() {
                return meta.icon;
            }
        }
        fallback.to_string()
    }
}

impl Backend for WindowsBackend {
    fn name(&self) -> &'static str {
        "windows"
    }

    fn monitors(&self) -> Result<Vec<Monitor>, String> {
        let mut ctx = MonitorCtx { list: Vec::new() };
        unsafe {
            EnumDisplayMonitors(
                ptr::null_mut(),
                ptr::null(),
                Some(monitor_proc),
                &mut ctx as *mut MonitorCtx as LPARAM,
            );
        }
        if ctx.list.is_empty() {
            return Err("未检测到显示器".into());
        }
        ctx.list
            .sort_by_key(|m| (!m.primary, m.bounds.x, m.bounds.y));
        Ok(ctx.list)
    }

    fn windows(&self) -> Result<Vec<WindowInfo>, String> {
        let mut ctx = WindowCtx {
            items: Vec::new(),
            seen: HashSet::new(),
            own_pid: unsafe { GetCurrentProcessId() },
            backend: self as *const WindowsBackend,
        };
        unsafe {
            EnumWindows(Some(window_proc), &mut ctx as *mut WindowCtx as LPARAM);
        }
        Ok(ctx.items)
    }

    fn snap(&self, window_id: &str, rect: Rect) -> Result<(), String> {
        let raw = window_id.trim_start_matches("0x").trim_start_matches("0X");
        let value =
            usize::from_str_radix(raw, 16).map_err(|_| format!("无效的窗口标识: {window_id}"))?;
        let hwnd = value as HWND;
        if hwnd.is_null() || unsafe { IsWindow(hwnd) } == 0 {
            return Err("窗口已关闭".into());
        }
        unsafe {
            if IsIconic(hwnd) != 0 {
                ShowWindow(hwnd, SW_SHOWNOACTIVATE);
            } else if IsZoomed(hwnd) != 0 {
                ShowWindow(hwnd, SW_RESTORE);
            }
            // Windows 10/11 windows carry invisible resize borders; expand the raw
            // window rect so the visible frame fills the requested zone exactly.
            let (left, top, right, bottom) = frame_insets(hwnd);
            let ok = SetWindowPos(
                hwnd,
                ptr::null_mut(),
                rect.x - left,
                rect.y - top,
                (rect.w + left + right).max(1),
                (rect.h + top + bottom).max(1),
                SWP_NOACTIVATE | SWP_SHOWWINDOW | SWP_ASYNCWINDOWPOS,
            );
            if ok == 0 {
                return Err("移动窗口失败".into());
            }
        }
        Ok(())
    }

    fn watch_drag(&self, cb: Box<dyn Fn(DragEvent) + Send + Sync>) {
        let (tx, rx) = mpsc::channel::<DragEvent>();
        *drag_sink().lock().unwrap() = Some(tx);
        std::thread::spawn(move || {
            while let Ok(ev) = rx.recv() {
                cb(ev);
            }
        });
        std::thread::spawn(|| unsafe {
            let hook: HWINEVENTHOOK = SetWinEventHook(
                EVENT_SYSTEM_MOVESIZEEND,
                EVENT_SYSTEM_MOVESIZEEND,
                ptr::null_mut(),
                Some(win_event_proc),
                0,
                0,
                WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS,
            );
            if hook.is_null() {
                return;
            }
            let mut msg: MSG = zeroed();
            while GetMessageW(&mut msg, ptr::null_mut(), 0, 0) > 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        });
    }

    fn permission(&self) -> &'static str {
        PERM_OK
    }

    fn request_permission(&self) {}

    fn notice(&self) -> String {
        String::new()
    }

    fn can_drag_snap(&self) -> bool {
        true
    }
}

unsafe extern "system" fn monitor_proc(
    hmon: HMONITOR,
    _hdc: HDC,
    _clip: *mut RECT,
    lparam: LPARAM,
) -> windows_sys::core::BOOL {
    let ctx = &mut *(lparam as *mut MonitorCtx);
    let mut mi: MONITORINFOEXW = zeroed();
    mi.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;
    if GetMonitorInfoW(hmon, &mut mi as *mut MONITORINFOEXW as *mut MONITORINFO) == 0 {
        return 1;
    }
    let device = String::from_utf16_lossy(
        &mi.szDevice[..mi.szDevice.iter().position(|&c| c == 0).unwrap_or(32)],
    );
    let id = device.trim_start_matches("\\\\.\\").to_string();
    let id = if id.is_empty() {
        format!(
            "mon-{}-{}",
            mi.monitorInfo.rcMonitor.left, mi.monitorInfo.rcMonitor.top
        )
    } else {
        id
    };
    let mut dpi_x = 96u32;
    let mut dpi_y = 96u32;
    let _ = GetDpiForMonitor(hmon, MDT_EFFECTIVE_DPI, &mut dpi_x, &mut dpi_y);
    let scale = if dpi_x >= 96 {
        dpi_x as f64 / 96.0
    } else {
        1.0
    };
    let primary = (mi.monitorInfo.dwFlags & MONITORINFOF_PRIMARY) != 0;
    let bounds = mi.monitorInfo.rcMonitor;
    let work = mi.monitorInfo.rcWork;
    ctx.list.push(Monitor {
        id: id.clone(),
        name: if primary {
            format!("主显示器 · {id}")
        } else {
            id
        },
        primary,
        rect: Rect {
            x: work.left,
            y: work.top,
            w: work.right - work.left,
            h: work.bottom - work.top,
        },
        bounds: Rect {
            x: bounds.left,
            y: bounds.top,
            w: bounds.right - bounds.left,
            h: bounds.bottom - bounds.top,
        },
        scale,
    });
    1
}

fn class_name(hwnd: HWND) -> String {
    let mut buf = [0u16; 256];
    let n = unsafe { GetClassNameW(hwnd, buf.as_mut_ptr(), buf.len() as i32) };
    if n <= 0 {
        return String::new();
    }
    String::from_utf16_lossy(&buf[..n as usize])
}

fn window_title(hwnd: HWND) -> String {
    let len = unsafe { GetWindowTextLengthW(hwnd) };
    if len <= 0 || len > 1024 {
        return String::new();
    }
    let mut buf = vec![0u16; len as usize + 2];
    let n = unsafe { GetWindowTextW(hwnd, buf.as_mut_ptr(), buf.len() as i32) };
    if n <= 0 {
        return String::new();
    }
    String::from_utf16_lossy(&buf[..n as usize])
}

fn process_exe(pid: u32) -> String {
    if pid == 0 {
        return String::new();
    }
    unsafe {
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if handle.is_null() {
            return String::new();
        }
        let mut buf = vec![0u16; 32768];
        let mut len = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(handle, 0, buf.as_mut_ptr(), &mut len);
        let _ = CloseHandle(handle);
        if ok == 0 {
            return String::new();
        }
        String::from_utf16_lossy(&buf[..len as usize])
    }
}

unsafe extern "system" fn window_proc(hwnd: HWND, lparam: LPARAM) -> windows_sys::core::BOOL {
    let ctx = &mut *(lparam as *mut WindowCtx);
    if hwnd.is_null() {
        return 1;
    }
    if IsWindowVisible(hwnd) == 0 {
        return 1;
    }
    let style = GetWindowLongPtrW(hwnd, GWL_STYLE) as u32;
    if style & WS_CAPTION != WS_CAPTION {
        return 1;
    }
    let ex_style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as u32;
    if ex_style & WS_EX_TOOLWINDOW != 0 {
        return 1;
    }
    let mut cloaked: i32 = 0;
    if DwmGetWindowAttribute(
        hwnd,
        DWMWA_CLOAKED as u32,
        &mut cloaked as *mut i32 as *mut c_void,
        size_of::<i32>() as u32,
    ) == 0
        && cloaked != 0
    {
        return 1;
    }
    let class = class_name(hwnd);
    if matches!(
        class.as_str(),
        "Progman"
            | "WorkerW"
            | "Shell_TrayWnd"
            | "Shell_SecondaryTrayWnd"
            | "Windows.UI.Core.CoreWindow"
    ) {
        return 1;
    }
    let mut pid = 0u32;
    GetWindowThreadProcessId(hwnd, &mut pid);
    if pid == 0 || pid == ctx.own_pid {
        return 1;
    }
    let title = window_title(hwnd);
    if title.is_empty() {
        return 1;
    }
    let Some(r) = visible_window_rect(hwnd) else {
        return 1;
    };
    let w = r.right - r.left;
    let h = r.bottom - r.top;
    if w < 40 || h < 20 {
        return 1;
    }
    let key = hwnd as usize;
    if !ctx.seen.insert(key) {
        return 1;
    }
    let exe = process_exe(pid);
    let backend = &*ctx.backend;
    let meta = backend.proc_meta(pid, &exe);
    let app = if meta.app.is_empty() {
        if class.is_empty() {
            "window".to_string()
        } else {
            class
        }
    } else {
        meta.app
    };
    let icon = backend.window_icon(hwnd, &exe, pid, &meta.icon);
    ctx.items.push(WindowInfo {
        id: format!("{key:#x}"),
        title,
        app,
        icon,
        pid,
        rect: Rect {
            x: r.left,
            y: r.top,
            w,
            h,
        },
        minimized: IsIconic(hwnd) != 0,
    });
    1
}

fn icon_from_window(hwnd: HWND) -> Option<HICON> {
    unsafe {
        for kind in [ICON_BIG, ICON_SMALL, ICON_SMALL2] {
            let mut result: usize = 0;
            let ok: LRESULT = SendMessageTimeoutW(
                hwnd,
                WM_GETICON,
                kind as WPARAM,
                0,
                SMTO_ABORTIFHUNG,
                200,
                &mut result,
            );
            if ok != 0 && result != 0 {
                return Some(result as HICON);
            }
        }
        let class_icon = GetClassLongPtrW(hwnd, GCLP_HICONSM);
        if class_icon != 0 {
            return Some(class_icon as HICON);
        }
        let class_icon = GetClassLongPtrW(hwnd, GCLP_HICON);
        if class_icon != 0 {
            return Some(class_icon as HICON);
        }
        None
    }
}

fn icon_from_exe(exe: &str) -> Option<HICON> {
    if exe.is_empty() {
        return None;
    }
    let wide: Vec<u16> = exe.encode_utf16().chain(std::iter::once(0)).collect();
    let mut large: HICON = ptr::null_mut();
    let mut small: HICON = ptr::null_mut();
    unsafe {
        let count = ExtractIconExW(wide.as_ptr(), 0, &mut large, &mut small, 1);
        if count == 0 {
            return None;
        }
        if !large.is_null() {
            if !small.is_null() {
                windows_sys::Win32::UI::WindowsAndMessaging::DestroyIcon(small);
            }
            return Some(large);
        }
        if !small.is_null() {
            return Some(small);
        }
    }
    None
}

fn icon_to_data_url(hicon: HICON) -> Option<String> {
    if hicon.is_null() {
        return None;
    }
    unsafe {
        let hdc = CreateCompatibleDC(ptr::null_mut());
        if hdc.is_null() {
            return None;
        }
        let size = 32i32;
        let mut bmi: BITMAPINFO = zeroed();
        bmi.bmiHeader = BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: size,
            biHeight: -size,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB,
            biSizeImage: 0,
            biXPelsPerMeter: 0,
            biYPelsPerMeter: 0,
            biClrUsed: 0,
            biClrImportant: 0,
        };
        let mut bits: *mut c_void = ptr::null_mut();
        let hbmp = CreateDIBSection(hdc, &bmi, DIB_RGB_COLORS, &mut bits, ptr::null_mut(), 0);
        if hbmp.is_null() || bits.is_null() {
            DeleteDC(hdc);
            return None;
        }
        let old = SelectObject(hdc, hbmp);
        let ok = DrawIconEx(hdc, 0, 0, hicon, size, size, 0, ptr::null_mut(), DI_NORMAL);
        // Copy the pixels while the DIB section is still alive: `bits` becomes
        // dangling as soon as the bitmap is deleted.
        let mut raw = vec![0u8; (size * size * 4) as usize];
        if ok != 0 {
            ptr::copy_nonoverlapping(bits as *const u8, raw.as_mut_ptr(), raw.len());
        }
        SelectObject(hdc, old);
        DeleteObject(hbmp);
        DeleteDC(hdc);
        if ok == 0 {
            return None;
        }
        let mut rgba = vec![0u8; raw.len()];
        let mut any = false;
        for i in 0..(size * size) as usize {
            let b = raw[i * 4];
            let g = raw[i * 4 + 1];
            let r = raw[i * 4 + 2];
            let mut a = raw[i * 4 + 3];
            if a == 0 && (r != 0 || g != 0 || b != 0) {
                a = 255;
            }
            if a != 0 {
                any = true;
            }
            rgba[i * 4] = r;
            rgba[i * 4 + 1] = g;
            rgba[i * 4 + 2] = b;
            rgba[i * 4 + 3] = a;
        }
        if !any {
            return None;
        }
        Some(png_data_url(size as u32, size as u32, &rgba))
    }
}

/// Returns the DWM visible frame bounds of a window (falls back to the raw rect).
fn visible_window_rect(hwnd: HWND) -> Option<RECT> {
    let mut raw = RECT::default();
    if unsafe { GetWindowRect(hwnd, &mut raw) } == 0 {
        return None;
    }
    let mut vis = RECT::default();
    let hr = unsafe {
        DwmGetWindowAttribute(
            hwnd,
            DWMWA_EXTENDED_FRAME_BOUNDS as u32,
            &mut vis as *mut RECT as *mut c_void,
            size_of::<RECT>() as u32,
        )
    };
    if hr == 0 && vis.right > vis.left && vis.bottom > vis.top {
        Some(vis)
    } else {
        Some(raw)
    }
}

/// Invisible border thickness between the raw window rect and its visible frame:
/// `(left, top, right, bottom)`.
fn frame_insets(hwnd: HWND) -> (i32, i32, i32, i32) {
    let mut raw = RECT::default();
    if unsafe { GetWindowRect(hwnd, &mut raw) } == 0 {
        return (0, 0, 0, 0);
    }
    let mut vis = RECT::default();
    let hr = unsafe {
        DwmGetWindowAttribute(
            hwnd,
            DWMWA_EXTENDED_FRAME_BOUNDS as u32,
            &mut vis as *mut RECT as *mut c_void,
            size_of::<RECT>() as u32,
        )
    };
    if hr != 0 || vis.right <= vis.left || vis.bottom <= vis.top {
        return (0, 0, 0, 0);
    }
    let clamp = |v: i32| v.clamp(0, 32);
    (
        clamp(vis.left - raw.left),
        clamp(vis.top - raw.top),
        clamp(raw.right - vis.right),
        clamp(raw.bottom - vis.bottom),
    )
}

unsafe extern "system" fn win_event_proc(
    _hook: HWINEVENTHOOK,
    event: u32,
    hwnd: HWND,
    _idobject: i32,
    _idchild: i32,
    _thread: u32,
    _time: u32,
) {
    if event != EVENT_SYSTEM_MOVESIZEEND || hwnd.is_null() {
        return;
    }
    let mut pid = 0u32;
    GetWindowThreadProcessId(hwnd, &mut pid);
    if pid == GetCurrentProcessId() {
        return;
    }
    let Some(r) = visible_window_rect(hwnd) else {
        return;
    };
    let mut pt = POINT::default();
    let cursor = if GetCursorPos(&mut pt) != 0 {
        Some((pt.x, pt.y))
    } else {
        None
    };
    let ev = DragEvent {
        window_id: format!("{:#x}", hwnd as usize),
        rect: Rect {
            x: r.left,
            y: r.top,
            w: r.right - r.left,
            h: r.bottom - r.top,
        },
        cursor,
    };
    if let Ok(guard) = drag_sink().lock() {
        if let Some(tx) = guard.as_ref() {
            let _ = tx.send(ev);
        }
    }
}
