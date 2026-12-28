use std::sync::{Arc, Mutex};

use crate::config::{self, Config, ConfigStore, MonitorConfig};
use crate::layout;
use crate::model::{
    ApplyAllResponse, Layout, Monitor, MonitorState, Rect, State, WindowsResponse, Zone,
};
use crate::platform::{Backend, DragEvent, PERM_OK};
use crate::VERSION;

type GuideHook = Box<dyn Fn(&str, usize) + Send + Sync>;

pub struct AppCore {
    cfg: ConfigStore,
    backend: Box<dyn Backend>,
    snap_lock: Mutex<()>,
    guide_hook: Mutex<Option<GuideHook>>,
}

impl AppCore {
    pub fn new(store: ConfigStore, backend: Box<dyn Backend>) -> Self {
        Self {
            cfg: store,
            backend,
            snap_lock: Mutex::new(()),
            guide_hook: Mutex::new(None),
        }
    }

    pub fn config_path(&self) -> String {
        self.cfg.path().display().to_string()
    }

    pub fn start_drag_watch(self: &Arc<Self>) -> Result<(), String> {
        let core = Arc::clone(self);
        self.backend
            .watch_drag(Box::new(move |ev| core.handle_drag(ev)));
        Ok(())
    }

    fn monitor_config(cfg: &Config, monitor: &Monitor) -> MonitorConfig {
        let fallback = layout::normalize(cfg.default_layout.clone())
            .unwrap_or_else(|_| layout::default_layout());
        let mut mc = cfg
            .monitors
            .get(&monitor.id)
            .cloned()
            .unwrap_or_else(|| MonitorConfig::new(fallback.clone()));
        mc.layout = layout::normalize(mc.layout).unwrap_or(fallback);
        mc
    }

    /// Split is enabled by default only on the primary monitor; other monitors
    /// stay disabled until the user turns them on. An explicit config value wins.
    fn monitor_enabled(mc: &MonitorConfig, monitor: &Monitor) -> bool {
        mc.enabled.unwrap_or(monitor.primary)
    }

    fn build_monitors(&self, cfg: &Config) -> Result<Vec<MonitorState>, String> {
        let monitors = self.backend.monitors()?;
        Ok(monitors
            .into_iter()
            .map(|m| {
                let mc = Self::monitor_config(cfg, &m);
                let enabled = Self::monitor_enabled(&mc, &m);
                let zones = if enabled {
                    layout::zones(&mc.layout, m.rect)
                } else {
                    Vec::new()
                };
                let guide_color = mc
                    .guide_color
                    .clone()
                    .unwrap_or_else(|| cfg.guide_color.clone());
                MonitorState {
                    monitor: m,
                    layout: mc.layout,
                    zones,
                    enabled,
                    show_guides: mc.show_guides,
                    guide_color,
                }
            })
            .collect())
    }

    fn upsert_monitor(cfg: &mut Config, monitor_id: &str) -> MonitorConfig {
        let def = layout::normalize(cfg.default_layout.clone())
            .unwrap_or_else(|_| layout::default_layout());
        cfg.monitors
            .entry(monitor_id.to_string())
            .or_insert_with(|| MonitorConfig::new(def))
            .clone()
    }

    pub fn state(&self) -> State {
        let cfg = self.cfg.snapshot();
        let mut st = State {
            version: VERSION.to_string(),
            platform: self.backend.name().to_string(),
            monitors: Vec::new(),
            windows: Vec::new(),
            snap_on_drag: cfg.snap_on_drag,
            default_layout: cfg.default_layout.clone(),
            permission: self.backend.permission().to_string(),
            notice: self.backend.notice(),
            can_drag_snap: self.backend.can_drag_snap(),
            show_guides: cfg.show_guides,
            language: cfg.language.clone(),
            theme: cfg.theme.clone(),
        };
        match self.build_monitors(&cfg) {
            Ok(ms) => st.monitors = ms,
            Err(e) => st.notice = join_notice(&st.notice, &e),
        }
        st
    }

    pub fn windows(&self) -> WindowsResponse {
        let permission = self.backend.permission().to_string();
        if permission != PERM_OK {
            return WindowsResponse {
                windows: Vec::new(),
                permission,
            };
        }
        match self.backend.windows() {
            Ok(windows) => WindowsResponse {
                windows,
                permission,
            },
            Err(_) => WindowsResponse {
                windows: Vec::new(),
                permission,
            },
        }
    }

    pub fn set_layout(&self, monitor_id: &str, l: Layout) -> Result<MonitorState, String> {
        if monitor_id.is_empty() {
            return Err("缺少屏幕标识".into());
        }
        let nl = layout::normalize(l)?;
        self.cfg.update(|c| {
            let mut entry = Self::upsert_monitor(c, monitor_id);
            entry.layout = nl.clone();
            c.monitors.insert(monitor_id.to_string(), entry);
            Ok(())
        })?;
        let cfg = self.cfg.snapshot();
        self.build_monitors(&cfg)?
            .into_iter()
            .find(|m| m.monitor.id == monitor_id)
            .ok_or_else(|| format!("未找到屏幕: {monitor_id}"))
    }

    /// Enable/disable split zones on a single monitor.
    pub fn set_monitor_enabled(
        &self,
        monitor_id: &str,
        enabled: bool,
    ) -> Result<Vec<MonitorState>, String> {
        if monitor_id.is_empty() {
            return Err("缺少屏幕标识".into());
        }
        self.cfg.update(|c| {
            let mut entry = Self::upsert_monitor(c, monitor_id);
            entry.enabled = Some(enabled);
            c.monitors.insert(monitor_id.to_string(), entry);
            Ok(())
        })?;
        self.monitor_states()
    }

    /// Show/hide the dashed guides on a single monitor.
    pub fn set_monitor_guides(
        &self,
        monitor_id: &str,
        enabled: bool,
    ) -> Result<Vec<MonitorState>, String> {
        if monitor_id.is_empty() {
            return Err("缺少屏幕标识".into());
        }
        self.cfg.update(|c| {
            let mut entry = Self::upsert_monitor(c, monitor_id);
            entry.show_guides = enabled;
            c.monitors.insert(monitor_id.to_string(), entry);
            Ok(())
        })?;
        self.monitor_states()
    }

    pub fn apply_all(&self, l: Layout) -> Result<ApplyAllResponse, String> {
        let nl = layout::normalize(l)?;
        self.cfg.update(|c| {
            c.default_layout = nl.clone();
            // Keep per-monitor switches/color overrides while applying the layout to every monitor.
            c.monitors.retain(|_, mc| {
                mc.enabled.is_some() || !mc.show_guides || mc.guide_color.is_some()
            });
            for mc in c.monitors.values_mut() {
                mc.layout = nl.clone();
            }
            Ok(())
        })?;
        let monitors = self.build_monitors(&self.cfg.snapshot())?;
        Ok(ApplyAllResponse {
            monitors,
            default_layout: nl,
        })
    }

    pub fn set_snap_on_drag(&self, enabled: bool) -> Result<(), String> {
        self.cfg.update(|c| {
            c.snap_on_drag = enabled;
            Ok(())
        })
    }

    pub fn show_guides(&self) -> bool {
        self.cfg.snapshot().show_guides
    }

    pub fn set_show_guides(&self, enabled: bool) -> Result<(), String> {
        self.cfg.update(|c| {
            c.show_guides = enabled;
            Ok(())
        })
    }

    pub fn language(&self) -> String {
        self.cfg.snapshot().language
    }

    pub fn set_language(&self, language: &str) -> Result<(), String> {
        let lang = config::normalize_language(language);
        self.cfg.update(|c| {
            c.language = lang;
            Ok(())
        })
    }

    pub fn theme(&self) -> String {
        self.cfg.snapshot().theme
    }

    pub fn set_theme(&self, theme: &str) -> Result<(), String> {
        let theme = config::normalize_theme(theme);
        self.cfg.update(|c| {
            c.theme = theme;
            Ok(())
        })
    }

    /// Set the dashed guide color for a single monitor; other monitors stay untouched.
    pub fn set_monitor_guide_color(
        &self,
        monitor_id: &str,
        color: &str,
    ) -> Result<Vec<MonitorState>, String> {
        if monitor_id.is_empty() {
            return Err("缺少屏幕标识".into());
        }
        let color = config::normalize_guide_color(color);
        self.cfg.update(|c| {
            let mut entry = Self::upsert_monitor(c, monitor_id);
            entry.guide_color = Some(color);
            c.monitors.insert(monitor_id.to_string(), entry);
            Ok(())
        })?;
        self.monitor_states()
    }

    /// Current monitors with their resolved layout and zones (no window enumeration).
    pub fn monitor_states(&self) -> Result<Vec<MonitorState>, String> {
        let cfg = self.cfg.snapshot();
        self.build_monitors(&cfg)
    }

    pub fn request_permission(&self) {
        self.backend.request_permission();
    }

    /// Register a callback invoked whenever a window snaps into a zone.
    /// Receives `(monitor_id, zone_index)` with a 0-based zone index.
    pub fn set_guide_hook(&self, hook: impl Fn(&str, usize) + Send + Sync + 'static) {
        *self.guide_hook.lock().unwrap() = Some(Box::new(hook));
    }

    fn notify_snap(&self, monitor_id: &str, zone_index: usize) {
        if let Some(hook) = self.guide_hook.lock().unwrap().as_ref() {
            hook(monitor_id, zone_index);
        }
    }

    fn animate_snap(&self, window_id: &str, from: Rect, to: Rect) -> Result<(), String> {
        if nearly_equal(from, to, 3) {
            return self.backend.snap(window_id, to);
        }
        const STEPS: u32 = 12;
        const FRAME_MS: u64 = 14;
        let mut last_err = None;
        for step in 1..=STEPS {
            let t = step as f64 / STEPS as f64;
            // ease-out cubic
            let e = 1.0 - (1.0 - t).powi(3);
            let lerp = |a: i32, b: i32| (a as f64 + (b as f64 - a as f64) * e).round() as i32;
            let frame = Rect {
                x: lerp(from.x, to.x),
                y: lerp(from.y, to.y),
                w: lerp(from.w, to.w).max(1),
                h: lerp(from.h, to.h).max(1),
            };
            if let Err(e) = self.backend.snap(window_id, frame) {
                last_err = Some(e);
                break;
            }
            if step < STEPS {
                std::thread::sleep(std::time::Duration::from_millis(FRAME_MS));
            }
        }
        if let Some(e) = last_err {
            // Ensure the window still lands on the final target if a frame failed.
            self.backend.snap(window_id, to).map_err(|_| e)
        } else {
            Ok(())
        }
    }

    pub fn snap_window(
        &self,
        window_id: &str,
        monitor_id: &str,
        zone_index: usize,
    ) -> Result<(), String> {
        if window_id.is_empty() {
            return Err("缺少窗口标识".into());
        }
        let _guard = self.snap_lock.lock().unwrap();
        let monitors = self.backend.monitors()?;
        let target: &Monitor = monitors
            .iter()
            .find(|m| m.id == monitor_id)
            .ok_or_else(|| format!("未找到屏幕: {monitor_id}"))?;
        let cfg = self.cfg.snapshot();
        let mc = Self::monitor_config(&cfg, target);
        if !Self::monitor_enabled(&mc, target) {
            return Err("该屏幕已关闭分屏".into());
        }
        let zones = layout::zones(&mc.layout, target.rect);
        let zone = zones
            .get(zone_index)
            .ok_or_else(|| format!("分屏序号超出范围: {zone_index}"))?;
        let from = self
            .backend
            .windows()
            .ok()
            .and_then(|ws| ws.into_iter().find(|w| w.id == window_id))
            .map(|w| w.rect);
        match from {
            Some(rect) => self.animate_snap(window_id, rect, zone.rect)?,
            None => self.backend.snap(window_id, zone.rect)?,
        }
        self.notify_snap(monitor_id, zone_index);
        Ok(())
    }

    pub fn handle_drag(&self, ev: DragEvent) {
        let cfg = self.cfg.snapshot();
        if !cfg.snap_on_drag {
            return;
        }
        let _guard = self.snap_lock.lock().unwrap();
        let monitors = match self.backend.monitors() {
            Ok(m) => m,
            Err(_) => return,
        };
        let targets: Vec<(&Monitor, Vec<Zone>)> = monitors
            .iter()
            .filter_map(|m| {
                let mc = Self::monitor_config(&cfg, m);
                Self::monitor_enabled(&mc, m).then(|| (m, layout::zones(&mc.layout, m.rect)))
            })
            .collect();
        if targets.is_empty() {
            return;
        }

        // 1. Prefer the pointer position: for windows larger than a zone (or even
        //    larger than the monitor) the window center can be far away from where
        //    the user dropped it, or even off every monitor.
        let mut pick = ev
            .cursor
            .and_then(|(px, py)| zone_at_point(&targets, px, py));
        // 2. Pointer outside every enabled monitor (e.g. over a disabled monitor or
        //    another screen): snap to the zone most covered by the dragged window.
        if pick.is_none() {
            let mut best: Option<(i64, String, Rect, usize)> = None;
            for (m, zones) in &targets {
                for z in zones {
                    let area = overlap_area(ev.rect, z.rect);
                    let better = match &best {
                        Some((best_area, _, _, _)) => area > *best_area,
                        None => true,
                    };
                    if area > 0 && better {
                        best = Some((area, m.id.clone(), z.rect, z.index));
                    }
                }
            }
            if let Some((_, monitor_id, rect, zone_index)) = best {
                pick = Some((monitor_id, rect, zone_index));
            }
        }
        // 3. Last fallback: the window center point.
        if pick.is_none() {
            let (cx, cy) = ev.rect.center();
            pick = zone_at_point(&targets, cx, cy);
        }
        let Some((monitor_id, target, zone_index)) = pick else {
            return;
        };
        // Even when the window is already within a few pixels of the zone, snap it
        // exactly and pulse the guide so every zone gives the same feedback.
        if self.animate_snap(&ev.window_id, ev.rect, target).is_ok() {
            self.notify_snap(&monitor_id, zone_index);
        }
    }
}

fn zone_at_point(
    targets: &[(&Monitor, Vec<Zone>)],
    px: i32,
    py: i32,
) -> Option<(String, Rect, usize)> {
    for (m, zones) in targets {
        if !m.bounds.contains(px, py) && !m.rect.contains(px, py) {
            continue;
        }
        let zi = layout::zone_at(zones, px, py).or_else(|| {
            // Pointer over taskbar / outside work area: clamp into the work area.
            let cx = px.clamp(m.rect.x, m.rect.x + m.rect.w - 1);
            let cy = py.clamp(m.rect.y, m.rect.y + m.rect.h - 1);
            layout::zone_at(zones, cx, cy)
        });
        if let Some(zi) = zi {
            if let Some(z) = zones.get(zi) {
                return Some((m.id.clone(), z.rect, zi));
            }
        }
    }
    None
}

fn overlap_area(a: Rect, b: Rect) -> i64 {
    let ax2 = a.x as i64 + a.w as i64;
    let ay2 = a.y as i64 + a.h as i64;
    let bx2 = b.x as i64 + b.w as i64;
    let by2 = b.y as i64 + b.h as i64;
    let w = ax2.min(bx2) - (a.x as i64).max(b.x as i64);
    let h = ay2.min(by2) - (a.y as i64).max(b.y as i64);
    if w > 0 && h > 0 {
        w * h
    } else {
        0
    }
}

fn nearly_equal(a: Rect, b: Rect, tol: i32) -> bool {
    let d = (a.x - b.x).abs() + (a.y - b.y).abs() + (a.w - b.w).abs() + (a.h - b.h).abs();
    d <= tol * 4
}

fn join_notice(a: &str, b: &str) -> String {
    if a.is_empty() {
        b.to_string()
    } else if b.is_empty() || a == b {
        a.to_string()
    } else {
        format!("{a}；{b}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::ConfigStore;
    use crate::model::WindowInfo;
    use crate::platform::{Backend, PERM_OK};
    use std::fs;
    use std::sync::{Arc, Mutex};

    type SnapLog = Arc<Mutex<Vec<(String, Rect)>>>;

    struct MockBackend {
        snaps: SnapLog,
    }

    impl Backend for MockBackend {
        fn name(&self) -> &'static str {
            "mock"
        }
        fn monitors(&self) -> Result<Vec<Monitor>, String> {
            Ok(vec![Monitor {
                id: "m1".into(),
                name: "M1".into(),
                primary: true,
                rect: Rect {
                    x: 0,
                    y: 0,
                    w: 1000,
                    h: 500,
                },
                bounds: Rect {
                    x: 0,
                    y: 0,
                    w: 1000,
                    h: 500,
                },
                scale: 1.0,
            }])
        }
        fn windows(&self) -> Result<Vec<WindowInfo>, String> {
            Ok(Vec::new())
        }
        fn snap(&self, window_id: &str, rect: Rect) -> Result<(), String> {
            self.snaps
                .lock()
                .unwrap()
                .push((window_id.to_string(), rect));
            Ok(())
        }
        fn watch_drag(&self, _cb: Box<dyn Fn(DragEvent) + Send + Sync>) {}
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

    fn temp_store(tag: &str) -> (ConfigStore, std::path::PathBuf) {
        let dir = std::env::temp_dir().join(format!("ss-app-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        (ConfigStore::load(dir.join("config.json")), dir)
    }

    #[test]
    fn applies_and_snaps_window() {
        let (store, dir) = temp_store("snap");
        let snaps: SnapLog = Arc::new(Mutex::new(Vec::new()));
        let app = AppCore::new(
            store,
            Box::new(MockBackend {
                snaps: snaps.clone(),
            }),
        );
        let st = app.state();
        assert_eq!(st.monitors.len(), 1);
        assert_eq!(st.monitors[0].zones.len(), 4);

        app.set_layout(
            "m1",
            Layout {
                kind: "columns".into(),
                count: 2,
                ratio: 0.6,
                fill: None,
            },
        )
        .unwrap();
        app.snap_window("abc", "m1", 1).unwrap();
        {
            let log = snaps.lock().unwrap();
            assert_eq!(log.len(), 1);
            assert_eq!(log[0].0, "abc");
            assert_eq!(
                log[0].1,
                Rect {
                    x: 500,
                    y: 0,
                    w: 500,
                    h: 500
                }
            );
        }
        let res = app.apply_all(Layout {
            kind: "rows".into(),
            count: 3,
            ratio: 0.5,
            fill: None,
        });
        assert_eq!(res.unwrap().monitors[0].zones.len(), 3);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn drag_snap_uses_center_point_and_respects_toggle() {
        let (store, dir) = temp_store("drag");
        let snaps: SnapLog = Arc::new(Mutex::new(Vec::new()));
        let app = AppCore::new(
            store,
            Box::new(MockBackend {
                snaps: snaps.clone(),
            }),
        );
        let flashes: Arc<Mutex<Vec<(String, usize)>>> = Arc::new(Mutex::new(Vec::new()));
        let flash_sink = flashes.clone();
        app.set_guide_hook(move |monitor_id, zone_index| {
            flash_sink
                .lock()
                .unwrap()
                .push((monitor_id.to_string(), zone_index));
        });
        app.handle_drag(DragEvent {
            window_id: "w1".into(),
            rect: Rect {
                x: 900,
                y: 0,
                w: 100,
                h: 100,
            },
            cursor: None,
        });
        let first_len;
        {
            let log = snaps.lock().unwrap();
            first_len = log.len();
            assert!(first_len > 0);
            // grid/4 on 1000x500 is four columns; center x=950 -> last zone.
            assert_eq!(
                log.last().unwrap().1,
                Rect {
                    x: 750,
                    y: 0,
                    w: 250,
                    h: 500
                }
            );
        }
        assert_eq!(*flashes.lock().unwrap(), vec![("m1".to_string(), 3)]);
        app.set_snap_on_drag(false).unwrap();
        app.handle_drag(DragEvent {
            window_id: "w2".into(),
            rect: Rect {
                x: 900,
                y: 0,
                w: 100,
                h: 100,
            },
            cursor: None,
        });
        assert_eq!(snaps.lock().unwrap().len(), first_len);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn large_window_snaps_to_zone_under_pointer() {
        let (store, dir) = temp_store("large");
        let snaps: SnapLog = Arc::new(Mutex::new(Vec::new()));
        let app = AppCore::new(
            store,
            Box::new(MockBackend {
                snaps: snaps.clone(),
            }),
        );
        // Window larger than the monitor, centered off-screen; pointer dropped in the
        // right-most zone (grid/4 on 1000x500 -> x 750..1000).
        app.handle_drag(DragEvent {
            window_id: "big".into(),
            rect: Rect {
                x: -1500,
                y: -800,
                w: 3000,
                h: 2000,
            },
            cursor: Some((900, 250)),
        });
        let log = snaps.lock().unwrap();
        assert!(!log.is_empty());
        assert_eq!(log.last().unwrap().0, "big");
        assert_eq!(
            log.last().unwrap().1,
            Rect {
                x: 750,
                y: 0,
                w: 250,
                h: 500
            }
        );
        let _ = fs::remove_dir_all(&dir);
    }

    struct TwoMonitors {
        snaps: SnapLog,
    }

    impl Backend for TwoMonitors {
        fn name(&self) -> &'static str {
            "mock-two"
        }
        fn monitors(&self) -> Result<Vec<Monitor>, String> {
            Ok(vec![
                Monitor {
                    id: "m1".into(),
                    name: "M1".into(),
                    primary: true,
                    rect: Rect {
                        x: 0,
                        y: 0,
                        w: 1000,
                        h: 500,
                    },
                    bounds: Rect {
                        x: 0,
                        y: 0,
                        w: 1000,
                        h: 500,
                    },
                    scale: 1.0,
                },
                Monitor {
                    id: "m2".into(),
                    name: "M2".into(),
                    primary: false,
                    rect: Rect {
                        x: 1000,
                        y: 0,
                        w: 1280,
                        h: 720,
                    },
                    bounds: Rect {
                        x: 1000,
                        y: 0,
                        w: 1280,
                        h: 720,
                    },
                    scale: 1.0,
                },
            ])
        }
        fn windows(&self) -> Result<Vec<WindowInfo>, String> {
            Ok(Vec::new())
        }
        fn snap(&self, window_id: &str, rect: Rect) -> Result<(), String> {
            self.snaps
                .lock()
                .unwrap()
                .push((window_id.to_string(), rect));
            Ok(())
        }
        fn watch_drag(&self, _cb: Box<dyn Fn(DragEvent) + Send + Sync>) {}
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

    #[test]
    fn per_monitor_layouts_are_independent() {
        let (store, dir) = temp_store("two-monitors");
        let cfg_path = dir.join("config.json");
        let snaps: SnapLog = Arc::new(Mutex::new(Vec::new()));
        {
            let app = AppCore::new(
                store,
                Box::new(TwoMonitors {
                    snaps: snaps.clone(),
                }),
            );
            let st = app.monitor_states().unwrap();
            assert_eq!(st.len(), 2);
            assert!(st[0].monitor.primary);
            // 主屏默认开启分屏，其他屏幕默认关闭。
            assert!(st[0].enabled);
            assert!(!st[1].enabled);
            assert!(st[1].zones.is_empty());
            // Default layout is shared by both monitors until overridden.
            assert_eq!(st[0].layout, st[1].layout);

            app.set_monitor_enabled("m2", true).unwrap();
            app.set_layout(
                "m2",
                Layout {
                    kind: "rows".into(),
                    count: 3,
                    ratio: 0.7,
                    fill: None,
                },
            )
            .unwrap();
            let st = app.monitor_states().unwrap();
            assert_eq!(st[0].layout.count, 4);
            assert_eq!(st[0].zones.len(), 4);
            assert_eq!(st[1].layout.kind, "rows");
            assert_eq!(st[1].layout.count, 3);
            assert_eq!(st[1].zones.len(), 3);
        }
        // Per-monitor overrides survive a restart.
        let app = AppCore::new(
            ConfigStore::load(cfg_path),
            Box::new(TwoMonitors {
                snaps: snaps.clone(),
            }),
        );
        let st = app.monitor_states().unwrap();
        assert_eq!(st[0].layout.count, 4);
        assert_eq!(st[1].layout.kind, "rows");
        assert_eq!(st[1].layout.count, 3);
        assert_eq!(st[1].layout.ratio, 0.7);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn monitor_toggles_control_zones_guides_and_drag() {
        let (store, dir) = temp_store("monitor-toggles");
        let cfg_path = dir.join("config.json");
        let snaps: SnapLog = Arc::new(Mutex::new(Vec::new()));
        {
            let app = AppCore::new(
                store,
                Box::new(TwoMonitors {
                    snaps: snaps.clone(),
                }),
            );
            // 主屏默认开启分屏，副屏默认关闭。
            let st = app.monitor_states().unwrap();
            assert!(st[0].enabled);
            assert!(!st[1].enabled);
            assert!(st[1].zones.is_empty());

            let st = app.set_monitor_enabled("m2", true).unwrap();
            assert!(st[1].enabled);
            app.set_layout(
                "m2",
                Layout {
                    kind: "rows".into(),
                    count: 3,
                    ratio: 0.6,
                    fill: None,
                },
            )
            .unwrap();

            // Per-monitor guides switch only affects that monitor.
            let st = app.set_monitor_guides("m2", false).unwrap();
            assert!(st[0].show_guides);
            assert!(!st[1].show_guides);
            assert_eq!(st[1].zones.len(), 3);

            // Disabling split clears zones but keeps layout settings.
            let st = app.set_monitor_enabled("m2", false).unwrap();
            assert!(st[0].enabled);
            assert!(!st[1].enabled);
            assert!(st[1].zones.is_empty());
            assert_eq!(st[1].layout.count, 3);

            // Dragging over a disabled monitor does not snap.
            app.handle_drag(DragEvent {
                window_id: "w-m2".into(),
                rect: Rect {
                    x: 1200,
                    y: 100,
                    w: 200,
                    h: 100,
                },
                cursor: Some((1200, 100)),
            });
            assert!(snaps.lock().unwrap().is_empty());

            // Dragging over the enabled monitor still snaps.
            app.handle_drag(DragEvent {
                window_id: "w-m1".into(),
                rect: Rect {
                    x: 250,
                    y: 100,
                    w: 100,
                    h: 100,
                },
                cursor: Some((300, 150)),
            });
            assert!(!snaps.lock().unwrap().is_empty());

            // Re-enabling resumes snapping on that monitor using its own layout.
            app.set_monitor_enabled("m2", true).unwrap();
            app.handle_drag(DragEvent {
                window_id: "w-m2b".into(),
                rect: Rect {
                    x: 1200,
                    y: 100,
                    w: 200,
                    h: 100,
                },
                cursor: Some((1200, 100)),
            });
            let log = snaps.lock().unwrap();
            let (_, rect) = log.last().unwrap();
            assert_eq!(
                *rect,
                Rect {
                    x: 1000,
                    y: 0,
                    w: 1280,
                    h: 240
                }
            );
        }

        // Disable/guides flags persist across restarts.
        {
            let app = AppCore::new(
                ConfigStore::load(cfg_path.clone()),
                Box::new(TwoMonitors {
                    snaps: snaps.clone(),
                }),
            );
            app.set_monitor_enabled("m2", false).unwrap();
        }
        let app = AppCore::new(
            ConfigStore::load(cfg_path),
            Box::new(TwoMonitors {
                snaps: snaps.clone(),
            }),
        );
        let st = app.monitor_states().unwrap();
        assert!(!st[1].enabled);
        assert!(!st[1].show_guides);
        assert!(st[1].zones.is_empty());
        assert_eq!(st[1].layout.count, 3);
        assert!(st[0].enabled && st[0].show_guides);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn drag_snaps_to_every_zone_by_pointer() {
        let (store, dir) = temp_store("all-zones");
        let snaps: SnapLog = Arc::new(Mutex::new(Vec::new()));
        let app = AppCore::new(
            store,
            Box::new(MockBackend {
                snaps: snaps.clone(),
            }),
        );
        let flashes: Arc<Mutex<Vec<(String, usize)>>> = Arc::new(Mutex::new(Vec::new()));
        let flash_sink = flashes.clone();
        app.set_guide_hook(move |monitor_id, zone_index| {
            flash_sink
                .lock()
                .unwrap()
                .push((monitor_id.to_string(), zone_index));
        });
        app.set_layout(
            "m1",
            Layout {
                kind: "grid".into(),
                count: 5,
                ratio: 0.5,
                fill: None,
            },
        )
        .unwrap();
        let zones = app.monitor_states().unwrap()[0].zones.clone();
        assert_eq!(zones.len(), 5);
        for (index, zone) in zones.iter().enumerate() {
            snaps.lock().unwrap().clear();
            flashes.lock().unwrap().clear();
            let cx = zone.rect.x + zone.rect.w / 2;
            let cy = zone.rect.y + zone.rect.h / 2;
            app.handle_drag(DragEvent {
                window_id: format!("w{index}"),
                rect: Rect {
                    x: 10,
                    y: 10,
                    w: 300,
                    h: 200,
                },
                cursor: Some((cx, cy)),
            });
            let log = snaps.lock().unwrap();
            assert!(!log.is_empty(), "zone {index} did not snap");
            let last = log.last().unwrap();
            assert_eq!(last.0, format!("w{index}"));
            assert_eq!(last.1, zone.rect, "zone {index} wrong target");
            assert_eq!(
                *flashes.lock().unwrap(),
                vec![("m1".to_string(), index)],
                "zone {index} did not flash"
            );
        }
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn drag_with_pointer_off_enabled_monitor_uses_window_overlap() {
        let (store, dir) = temp_store("overlap");
        let snaps: SnapLog = Arc::new(Mutex::new(Vec::new()));
        let app = AppCore::new(
            store,
            Box::new(TwoMonitors {
                snaps: snaps.clone(),
            }),
        );
        let flashes: Arc<Mutex<Vec<(String, usize)>>> = Arc::new(Mutex::new(Vec::new()));
        let flash_sink = flashes.clone();
        app.set_guide_hook(move |monitor_id, zone_index| {
            flash_sink
                .lock()
                .unwrap()
                .push((monitor_id.to_string(), zone_index));
        });
        // m2 is disabled by default; pointer and window center sit over it while the
        // window body covers m1's right-most zone (grid/4 columns -> x 750..1000).
        app.handle_drag(DragEvent {
            window_id: "wide".into(),
            rect: Rect {
                x: 650,
                y: 0,
                w: 1250,
                h: 500,
            },
            cursor: Some((1800, 100)),
        });
        let log = snaps.lock().unwrap();
        assert!(!log.is_empty());
        let last = log.last().unwrap();
        assert_eq!(last.0, "wide");
        assert_eq!(
            last.1,
            Rect {
                x: 750,
                y: 0,
                w: 250,
                h: 500
            }
        );
        assert_eq!(*flashes.lock().unwrap(), vec![("m1".to_string(), 3)]);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn near_aligned_drop_still_snaps_and_flashes() {
        let (store, dir) = temp_store("near-aligned");
        let snaps: SnapLog = Arc::new(Mutex::new(Vec::new()));
        let app = AppCore::new(
            store,
            Box::new(MockBackend {
                snaps: snaps.clone(),
            }),
        );
        let flashes: Arc<Mutex<Vec<(String, usize)>>> = Arc::new(Mutex::new(Vec::new()));
        let flash_sink = flashes.clone();
        app.set_guide_hook(move |monitor_id, zone_index| {
            flash_sink
                .lock()
                .unwrap()
                .push((monitor_id.to_string(), zone_index));
        });
        // Released 2 px off the exact zone geometry (inside the old early-return
        // tolerance): must still be corrected exactly and pulse the guide.
        app.handle_drag(DragEvent {
            window_id: "near".into(),
            rect: Rect {
                x: 752,
                y: 1,
                w: 248,
                h: 499,
            },
            cursor: Some((900, 250)),
        });
        let log = snaps.lock().unwrap();
        assert_eq!(log.len(), 1);
        assert_eq!(
            log[0].1,
            Rect {
                x: 750,
                y: 0,
                w: 250,
                h: 500
            }
        );
        assert_eq!(*flashes.lock().unwrap(), vec![("m1".to_string(), 3)]);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn guides_toggle_persists_and_reports_state() {
        let (store, dir) = temp_store("guides");
        let app = AppCore::new(
            store,
            Box::new(MockBackend {
                snaps: Arc::new(Mutex::new(Vec::new())),
            }),
        );
        assert!(app.show_guides());
        assert!(app.state().show_guides);

        app.set_show_guides(false).unwrap();
        assert!(!app.show_guides());
        assert!(!app.state().show_guides);

        let reloaded = ConfigStore::load(dir.join("config.json"));
        assert!(!reloaded.snapshot().show_guides);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn guide_colors_are_per_monitor_and_persist() {
        let (store, dir) = temp_store("color");
        let cfg_path = dir.join("config.json");
        let snaps: SnapLog = Arc::new(Mutex::new(Vec::new()));
        {
            let app = AppCore::new(
                store,
                Box::new(TwoMonitors {
                    snaps: snaps.clone(),
                }),
            );
            let st = app.monitor_states().unwrap();
            assert_eq!(st[0].guide_color, config::DEFAULT_GUIDE_COLOR);
            assert_eq!(st[1].guide_color, config::DEFAULT_GUIDE_COLOR);

            // Changing one monitor's color must not affect the other.
            let st = app.set_monitor_guide_color("m1", "#22C55E").unwrap();
            assert_eq!(st[0].guide_color, "#22c55e");
            assert_eq!(st[1].guide_color, config::DEFAULT_GUIDE_COLOR);

            let st = app.set_monitor_guide_color("m2", "#F80").unwrap();
            assert_eq!(st[0].guide_color, "#22c55e");
            assert_eq!(st[1].guide_color, "#ff8800");

            // Invalid input falls back to the default only for that monitor.
            let st = app.set_monitor_guide_color("m1", "bogus").unwrap();
            assert_eq!(st[0].guide_color, config::DEFAULT_GUIDE_COLOR);
            assert_eq!(st[1].guide_color, "#ff8800");

            // Applying a layout to all monitors preserves per-monitor colors.
            app.set_monitor_guide_color("m1", "#3b82f6").unwrap();
            let res = app
                .apply_all(Layout {
                    kind: "rows".into(),
                    count: 2,
                    ratio: 0.5,
                    fill: None,
                })
                .unwrap();
            assert_eq!(res.monitors[0].guide_color, config::DEFAULT_GUIDE_COLOR);
            assert_eq!(res.monitors[1].guide_color, "#ff8800");
        }
        let reloaded = ConfigStore::load(cfg_path).snapshot();
        assert_eq!(
            reloaded.monitors["m1"].guide_color.as_deref(),
            Some(config::DEFAULT_GUIDE_COLOR)
        );
        assert_eq!(
            reloaded.monitors["m2"].guide_color.as_deref(),
            Some("#ff8800")
        );
        let _ = fs::remove_dir_all(&dir);
    }
}
