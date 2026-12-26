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
}

impl MonitorConfig {
    pub fn new(layout: Layout) -> Self {
        Self {
            layout,
            enabled: None,
            show_guides: true,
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
}

fn bool_is_false(v: &bool) -> bool {
    !*v
}

fn default_true() -> bool {
    true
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
        self.monitors = self
            .monitors
            .into_iter()
            .filter_map(|(id, mut mc)| {
                layout::normalize(mc.layout.clone()).ok().map(|l| {
                    mc.layout = l;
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
        for mc in next.monitors.values_mut() {
            mc.layout = layout::normalize(mc.layout.clone())?;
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

        store
            .update(|cfg| {
                cfg.snap_on_drag = false;
                cfg.monitors.insert(
                    "mon-1".into(),
                    MonitorConfig {
                        layout: Layout {
                            kind: "columns".into(),
                            count: 3,
                            ratio: 0.55,
                        },
                        enabled: Some(true),
                        show_guides: false,
                    },
                );
                Ok(())
            })
            .unwrap();

        let reloaded = ConfigStore::load(path);
        assert!(!reloaded.snapshot().snap_on_drag);
        let mon = &reloaded.snapshot().monitors["mon-1"];
        assert_eq!(mon.layout.kind, "columns");
        assert_eq!(mon.layout.count, 3);
        assert_eq!(mon.enabled, Some(true));
        assert!(!mon.show_guides);
        let _ = fs::remove_dir_all(&dir);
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
