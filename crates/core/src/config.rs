use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::layout;
use crate::model::Layout;

/// Per-monitor overrides: split layout plus per-monitor switches.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MonitorConfig {
    #[serde(flatten)]
    pub layout: Layout,
    /// Explicit split on/off override. `None` follows the default:
    /// the primary monitor is enabled, other monitors are disabled.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    #[serde(default = "default_true")]
    pub show_guides: bool,
    /// Dashed guide color override for this monitor; `None` uses `Config::guide_color`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub guide_color: Option<String>,
}

impl MonitorConfig {
    pub fn new(layout: Layout) -> Self {
        Self {
            layout,
            enabled: None,
            show_guides: true,
            guide_color: None,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Config {
    #[serde(default)]
    pub version: u32,
    #[serde(default = "default_true")]
    pub snap_on_drag: bool,
    #[serde(default = "layout::default_layout")]
    pub default_layout: Layout,
    #[serde(default)]
    pub monitors: BTreeMap<String, MonitorConfig>,
    #[serde(default, skip_serializing_if = "bool_is_false")]
    pub hide_hint: bool,
    /// Draw the current split zones as dashed outlines directly on the screen.
    #[serde(default = "default_true")]
    pub show_guides: bool,
    /// UI language: zh-CN, zh-TW, en, ja, es.
    #[serde(default = "default_language")]
    pub language: String,
    /// UI theme: dark or light.
    #[serde(default = "default_theme")]
    pub theme: String,
    /// Default dashed guide color for monitors without an explicit override, as `#rrggbb`.
    #[serde(default = "default_guide_color")]
    pub guide_color: String,
}

pub const LANGUAGES: [&str; 5] = ["zh-CN", "zh-TW", "en", "ja", "es"];
pub const DEFAULT_GUIDE_COLOR: &str = "#3b82f6";

fn bool_is_false(v: &bool) -> bool {
    !*v
}

fn default_true() -> bool {
    true
}

fn default_language() -> String {
    "zh-CN".into()
}

fn default_theme() -> String {
    "dark".into()
}

fn default_guide_color() -> String {
    DEFAULT_GUIDE_COLOR.into()
}

/// Normalize a language tag to one of the supported UI languages.
pub fn normalize_language(value: &str) -> String {
    let v = value.trim().to_ascii_lowercase().replace('_', "-");
    match v.as_str() {
        "zh-tw" | "zh-hant" | "zh-hk" | "zh-mo" | "tw" => "zh-TW",
        "en" | "en-us" | "en-gb" => "en",
        "ja" | "ja-jp" | "jp" => "ja",
        "es" | "es-es" | "es-419" => "es",
        _ => "zh-CN",
    }
    .to_string()
}

/// Normalize a theme name to `dark` or `light`.
pub fn normalize_theme(value: &str) -> String {
    match value.trim().to_ascii_lowercase().as_str() {
        "light" | "l" | "bright" => "light",
        _ => "dark",
    }
    .to_string()
}

/// Normalize a dashed guide color to lowercase `#rrggbb`; invalid input falls
/// back to the default blue.
pub fn normalize_guide_color(value: &str) -> String {
    let raw = value.trim().to_ascii_lowercase();
    let hex = raw.strip_prefix('#').unwrap_or(&raw);
    let expanded = match hex.len() {
        3 if hex.chars().all(|c| c.is_ascii_hexdigit()) => {
            hex.chars().flat_map(|c| [c, c]).collect::<String>()
        }
        6 if hex.chars().all(|c| c.is_ascii_hexdigit()) => hex.to_string(),
        _ => return DEFAULT_GUIDE_COLOR.into(),
    };
    format!("#{expanded}")
}

impl Default for Config {
    fn default() -> Self {
        Self {
            version: 1,
            snap_on_drag: true,
            default_layout: layout::default_layout(),
            monitors: BTreeMap::new(),
            hide_hint: false,
            show_guides: true,
            language: default_language(),
            theme: default_theme(),
            guide_color: default_guide_color(),
        }
    }
}

impl Config {
    fn sanitize(mut self) -> Self {
        if self.version == 0 {
            self.version = 1;
        }
        self.default_layout =
            layout::normalize(self.default_layout).unwrap_or_else(|_| layout::default_layout());
        self.language = normalize_language(&self.language);
        self.theme = normalize_theme(&self.theme);
        self.guide_color = normalize_guide_color(&self.guide_color);
        self.monitors = self
            .monitors
            .into_iter()
            .filter_map(|(id, mut mc)| {
                layout::normalize(mc.layout.clone()).ok().map(|l| {
                    mc.layout = l;
                    mc.guide_color = mc.guide_color.as_deref().map(normalize_guide_color);
                    (id, mc)
                })
            })
            .collect();
        self
    }
}

/// Platform-specific config file location:
/// Windows %APPDATA%, Linux $XDG_CONFIG_HOME or ~/.config, macOS Application Support.
pub fn default_path() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("screen-splitter")
        .join("config.json")
}

pub struct ConfigStore {
    path: PathBuf,
    cfg: Mutex<Config>,
}

impl ConfigStore {
    pub fn load(path: PathBuf) -> Self {
        let cfg = match fs::read(&path) {
            Ok(data) => serde_json::from_slice::<Config>(&data)
                .map(Config::sanitize)
                .unwrap_or_default(),
            Err(_) => Config::default(),
        };
        Self {
            path,
            cfg: Mutex::new(cfg),
        }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn snapshot(&self) -> Config {
        self.cfg.lock().unwrap().clone()
    }

    pub fn update<F>(&self, f: F) -> Result<(), String>
    where
        F: FnOnce(&mut Config) -> Result<(), String>,
    {
        let mut guard = self.cfg.lock().unwrap();
        let mut next = guard.clone();
        f(&mut next)?;
        next.default_layout = layout::normalize(next.default_layout)?;
        next.guide_color = normalize_guide_color(&next.guide_color);
        for mc in next.monitors.values_mut() {
            mc.layout = layout::normalize(mc.layout.clone())?;
            mc.guide_color = mc.guide_color.as_deref().map(normalize_guide_color);
        }
        save(&self.path, &next)?;
        *guard = next;
        Ok(())
    }
}

fn save(path: &Path, cfg: &Config) -> Result<(), String> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|e| format!("创建配置目录失败: {e}"))?;
    }
    let mut data = serde_json::to_vec_pretty(cfg).map_err(|e| format!("序列化配置失败: {e}"))?;
    data.push(b'\n');
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let tmp = path.with_file_name(format!("config-{}-{}.json", std::process::id(), nanos));
    fs::write(&tmp, &data).map_err(|e| format!("写入配置失败: {e}"))?;
    if let Err(e) = fs::rename(&tmp, path) {
        let _ = fs::remove_file(&tmp);
        return Err(format!("保存配置失败: {e}"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Layout;

    #[test]
    fn load_default_and_update_roundtrip() {
        let dir = std::env::temp_dir().join(format!("ss-cfg-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let path = dir.join("config.json");
        let store = ConfigStore::load(path.clone());
        assert!(store.snapshot().snap_on_drag);
        assert!(store.snapshot().show_guides);
        assert_eq!(store.snapshot().default_layout.count, 4);
        assert_eq!(store.snapshot().language, "zh-CN");
        assert_eq!(store.snapshot().theme, "dark");
        assert_eq!(store.snapshot().guide_color, DEFAULT_GUIDE_COLOR);

        store
            .update(|cfg| {
                cfg.snap_on_drag = false;
                cfg.language = normalize_language("zh-TW");
                cfg.theme = normalize_theme("light");
                cfg.guide_color = normalize_guide_color("#F80");
                cfg.monitors.insert(
                    "mon-1".into(),
                    MonitorConfig {
                        layout: Layout {
                            kind: "columns".into(),
                            count: 3,
                            ratio: 0.55,
                            fill: Some("bottom-more".into()),
                        },
                        enabled: Some(true),
                        show_guides: false,
                        guide_color: Some("#22C55E".into()),
                    },
                );
                Ok(())
            })
            .unwrap();

        let reloaded = ConfigStore::load(path);
        assert!(!reloaded.snapshot().snap_on_drag);
        assert_eq!(reloaded.snapshot().language, "zh-TW");
        assert_eq!(reloaded.snapshot().theme, "light");
        assert_eq!(reloaded.snapshot().guide_color, "#ff8800");
        let mon = &reloaded.snapshot().monitors["mon-1"];
        assert_eq!(mon.layout.kind, "columns");
        assert_eq!(mon.layout.fill.as_deref(), Some("bottom-more"));
        assert_eq!(mon.layout.count, 3);
        assert_eq!(mon.enabled, Some(true));
        assert!(!mon.show_guides);
        assert_eq!(mon.guide_color.as_deref(), Some("#22c55e"));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn guide_color_normalizes_hex_values() {
        assert_eq!(normalize_guide_color("#3B82F6"), "#3b82f6");
        assert_eq!(normalize_guide_color("22c55e"), "#22c55e");
        assert_eq!(normalize_guide_color("#abc"), "#aabbcc");
        assert_eq!(normalize_guide_color("#12345"), DEFAULT_GUIDE_COLOR);
        assert_eq!(normalize_guide_color("red"), DEFAULT_GUIDE_COLOR);
        assert_eq!(normalize_guide_color(""), DEFAULT_GUIDE_COLOR);
    }

    #[test]
    fn corrupt_config_falls_back_to_defaults() {
        let dir = std::env::temp_dir().join(format!("ss-cfg-bad-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("config.json");
        fs::write(&path, b"{not json").unwrap();
        let store = ConfigStore::load(path);
        assert_eq!(store.snapshot().default_layout.kind, "grid");
        let _ = fs::remove_dir_all(&dir);
    }
}
