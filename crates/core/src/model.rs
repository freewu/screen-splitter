use serde::{Deserialize, Serialize};

/// Rectangle in virtual-screen pixel coordinates (top-left origin).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl Rect {
    pub fn center(&self) -> (i32, i32) {
        (self.x + self.w / 2, self.y + self.h / 2)
    }

    pub fn contains(&self, x: i32, y: i32) -> bool {
        x >= self.x && x < self.x + self.w && y >= self.y && y < self.y + self.h
    }
}

/// How a monitor is split into zones.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Layout {
    #[serde(rename = "type")]
    pub kind: String,
    pub count: u32,
    #[serde(default = "default_ratio")]
    pub ratio: f64,
    /// Grid-only row distribution when rows hold an uneven number of zones:
    /// `Some("top-more")` (default) puts the larger rows on top,
    /// `Some("bottom-more")` puts them at the bottom.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fill: Option<String>,
}

pub fn default_ratio() -> f64 {
    0.6
}

impl Default for Layout {
    fn default() -> Self {
        Self {
            kind: "grid".into(),
            count: 4,
            ratio: 0.6,
            fill: None,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Zone {
    pub index: usize,
    pub rect: Rect,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Monitor {
    pub id: String,
    pub name: String,
    pub primary: bool,
    /// Usable work area (excludes taskbars, docks, menu bars).
    pub rect: Rect,
    /// Full monitor bounds.
    pub bounds: Rect,
    pub scale: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WindowInfo {
    pub id: String,
    pub title: String,
    pub app: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub icon: String,
    pub pid: u32,
    pub rect: Rect,
    pub minimized: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MonitorState {
    #[serde(flatten)]
    pub monitor: Monitor,
    pub layout: Layout,
    pub zones: Vec<Zone>,
    /// Whether split zones are enabled on this monitor.
    #[serde(default = "default_true")]
    pub enabled: bool,
    /// Whether the dashed guides are shown on this monitor (global switch still applies).
    #[serde(default = "default_true")]
    pub show_guides: bool,
    /// Resolved dashed guide color for this monitor as `#rrggbb`.
    #[serde(default = "default_guide_color")]
    pub guide_color: String,
}

fn default_true() -> bool {
    true
}

fn default_guide_color() -> String {
    crate::config::DEFAULT_GUIDE_COLOR.to_string()
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct State {
    pub version: String,
    pub platform: String,
    pub monitors: Vec<MonitorState>,
    pub windows: Vec<WindowInfo>,
    pub snap_on_drag: bool,
    pub default_layout: Layout,
    pub permission: String,
    pub notice: String,
    pub can_drag_snap: bool,
    pub show_guides: bool,
    pub language: String,
    pub theme: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WindowsResponse {
    pub windows: Vec<WindowInfo>,
    pub permission: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ApplyAllResponse {
    pub monitors: Vec<MonitorState>,
    pub default_layout: Layout,
}
