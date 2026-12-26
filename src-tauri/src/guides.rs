//! On-screen split guide overlay.
//!
//! For every monitor we keep a borderless, transparent, always-on-top and
//! click-through webview window that draws the current split zones as dashed
//! outlines. No window frame or focus stealing is involved: the overlays sit
//! directly on the desktop and ignore all mouse input.

use std::collections::BTreeMap;

use screen_splitter_core::app::AppCore;
use screen_splitter_core::model::MonitorState;
use serde::Serialize;
use tauri::{
    AppHandle, Emitter, Manager, Position, Size, WebviewUrl, WebviewWindow, WebviewWindowBuilder,
};

pub const UPDATE_EVENT: &str = "guides:update";
pub const FLASH_EVENT: &str = "guides:flash";

#[derive(Clone, Debug, Serialize)]
pub struct GuideZone {
    /// 1-based zone number shown in the overlay.
    pub i: usize,
    /// Zone rectangle in percent of the monitor bounds (0..100).
    pub l: f64,
    pub t: f64,
    pub w: f64,
    pub h: f64,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct GuideMonitor {
    pub monitor: String,
    pub color: String,
    pub zones: Vec<GuideZone>,
}

/// Emitted when a window snaps into a zone, so the overlay can pulse it.
#[derive(Clone, Debug, Serialize)]
pub struct GuideFlash {
    pub monitor: String,
    /// 0-based zone index.
    pub zone: usize,
}

/// Payload keyed by overlay window label (`guide-0`, `guide-1`, ...).
pub type GuidePayload = BTreeMap<String, GuideMonitor>;

pub fn label_for(index: usize) -> String {
    format!("guide-{index}")
}

fn pct(value: i32, base: i32) -> f64 {
    let base = if base <= 0 { 1 } else { base };
    ((value as f64 / base as f64) * 100_000.0).round() / 1000.0
}

pub fn payload_for(monitors: &[MonitorState], show: bool, color: &str) -> GuidePayload {
    let mut payload = BTreeMap::new();
    for (index, m) in monitors.iter().enumerate() {
        let mut entry = GuideMonitor {
            monitor: m.monitor.id.clone(),
            color: color.to_string(),
            zones: Vec::new(),
        };
        if show && m.enabled && m.show_guides {
            entry.zones = m
                .zones
                .iter()
                .map(|z| GuideZone {
                    i: z.index + 1,
                    l: pct(z.rect.x - m.monitor.bounds.x, m.monitor.bounds.w),
                    t: pct(z.rect.y - m.monitor.bounds.y, m.monitor.bounds.h),
                    w: pct(z.rect.w, m.monitor.bounds.w),
                    h: pct(z.rect.h, m.monitor.bounds.h),
                })
                .collect();
        }
        payload.insert(label_for(index), entry);
    }
    payload
}

fn ensure_window(app: &AppHandle, label: &str) -> Option<WebviewWindow> {
    if let Some(win) = app.get_webview_window(label) {
        return Some(win);
    }
    let win = WebviewWindowBuilder::new(app, label, WebviewUrl::App("guides.html".into()))
        .title("")
        .decorations(false)
        .transparent(true)
        .always_on_top(true)
        .skip_taskbar(true)
        .shadow(false)
        .resizable(false)
        .maximizable(false)
        .minimizable(false)
        .closable(false)
        .focused(false)
        .visible(false)
        .build()
        .ok()?;
    let _ = win.set_ignore_cursor_events(true);
    let _ = win.set_focusable(false);
    Some(win)
}

/// Create/move/hide the overlay windows and push the latest zone geometry.
pub fn sync(app: &AppHandle, core: &AppCore) {
    let show = core.show_guides();
    let monitors = core.monitor_states().unwrap_or_default();

    for (index, m) in monitors.iter().enumerate() {
        let Some(win) = ensure_window(app, &label_for(index)) else {
            continue;
        };
        let _ = win.set_position(Position::Physical(tauri::PhysicalPosition::new(
            m.monitor.bounds.x,
            m.monitor.bounds.y,
        )));
        let _ = win.set_size(Size::Physical(tauri::PhysicalSize::new(
            m.monitor.bounds.w.max(1) as u32,
            m.monitor.bounds.h.max(1) as u32,
        )));
        if show && m.enabled && m.show_guides {
            let _ = win.show();
        } else {
            let _ = win.hide();
        }
    }

    // Drop overlay windows for monitors that no longer exist.
    for (label, win) in app.webview_windows() {
        let Some(rest) = label.strip_prefix("guide-") else {
            continue;
        };
        let Ok(index) = rest.parse::<usize>() else {
            continue;
        };
        if index >= monitors.len() {
            let _ = win.destroy();
        }
    }

    let payload = payload_for(&monitors, show, &core.guide_color());
    let _ = app.emit(UPDATE_EVENT, payload);
}
