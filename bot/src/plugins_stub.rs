//! No-op Lua plugin stub compiled when the `lua-plugins` feature is off
//! (the default for server/headless builds). Mirrors the public API of
//! `plugins/mod.rs` so callers compile unchanged; nothing is ever loaded.

use crate::Bot;
use crate::network::capture::{Interceptor, MessageInfo};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// `false`: the real Lua plugin system is not compiled into this build.
pub const ENABLED: bool = false;

/// Runtime kill-switch state (plugins are already disabled at compile time).
pub fn env_disabled() -> bool {
    true
}

const DISABLED_MSG: &str =
    "Lua plugins are disabled in this build (enable the `lua-plugins` feature)";

#[derive(Clone, Debug)]
pub struct PluginMeta {
    pub name: String,
    pub author: String,
    pub version: String,
    pub description: String,
    pub tick_ms: u64,
}

impl Default for PluginMeta {
    fn default() -> Self {
        Self {
            name: "Unnamed Plugin".to_string(),
            author: "Unknown".to_string(),
            version: "1.0.0".to_string(),
            description: String::new(),
            tick_ms: 500,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum UiValue {
    Text(String),
    Bool(bool),
    Number(f64),
}

#[derive(Clone, Debug)]
pub enum UiNode {
    Card {
        title: String,
        items: Vec<UiNode>,
    },
    Row {
        items: Vec<UiNode>,
    },
    List {
        id: String,
        height: Option<f32>,
        on_reorder: Option<String>,
        items: Vec<UiNode>,
    },
    Label {
        text: String,
        muted: bool,
        strong: bool,
        color: Option<[u8; 3]>,
    },
    Input {
        id: String,
        hint: String,
        width: Option<f32>,
    },
    Checkbox {
        id: String,
        label: String,
        on_change: Option<String>,
    },
    Toggle {
        id: String,
        label_off: String,
        label_on: String,
        on_change: Option<String>,
        full_width: bool,
    },
    Segmented {
        id: String,
        options: Vec<String>,
        bool_mode: bool,
        on_change: Option<String>,
        width: Option<f32>,
    },
    Button {
        label: String,
        primary: bool,
        danger: bool,
        on_click: String,
        width: Option<f32>,
    },
    Slider {
        id: String,
        label: String,
        min: f64,
        max: f64,
        on_change: Option<String>,
    },
    Separator,
}

#[derive(Clone, Debug)]
pub struct PluginUiSnapshot {
    pub meta: PluginMeta,
    pub nodes: Vec<UiNode>,
    pub values: HashMap<String, UiValue>,
    pub has_ui: bool,
    pub last_error: Option<String>,
}

#[derive(Clone, Debug)]
pub struct PluginListEntry {
    pub id: String,
    pub path: PathBuf,
    pub meta: PluginMeta,
    pub loaded: bool,
    pub window_open: bool,
    pub has_ui: bool,
    pub last_error: Option<String>,
}

#[derive(Default)]
pub struct PluginManager;

impl PluginManager {
    pub fn plugins_dir() -> PathBuf {
        crate::options::app_data_dir().join("plugins")
    }

    pub fn plugin_storage_path(id: &str) -> PathBuf {
        let safe_id: String = id
            .chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                    c
                } else {
                    '_'
                }
            })
            .collect();
        let file_stem = if safe_id.is_empty() {
            "plugin"
        } else {
            safe_id.as_str()
        };
        Self::plugins_dir()
            .join("data")
            .join(format!("{file_stem}.json"))
    }

    pub fn seed_default_plugins() {}

    pub fn load_all_installed(&self, _bot: Arc<Bot>) {}

    pub fn list_entries(&self) -> Vec<PluginListEntry> {
        Vec::new()
    }

    pub fn load_plugin(&self, _bot: Arc<Bot>, _path: PathBuf) -> Result<String, String> {
        Err(DISABLED_MSG.to_string())
    }

    pub fn install_and_load_plugin(
        &self,
        _bot: Arc<Bot>,
        _src_path: &Path,
    ) -> Result<String, String> {
        Err(DISABLED_MSG.to_string())
    }

    pub fn reload_plugin(&self, _bot: Arc<Bot>, _id: &str) -> Result<String, String> {
        Err(DISABLED_MSG.to_string())
    }

    pub fn unload_plugin(&self, _id: &str) {}

    pub fn unload_and_remove_plugin(&self, _id: &str) -> Result<(), String> {
        Err(DISABLED_MSG.to_string())
    }

    pub fn unload_all(&self) {}

    pub fn set_window_open(&self, _id: &str, _open: bool) {}

    pub fn any_loaded(&self) -> bool {
        false
    }

    pub fn any_window_open(&self) -> bool {
        false
    }

    pub fn open_ui_snapshots(&self) -> Vec<(String, PluginUiSnapshot)> {
        Vec::new()
    }

    pub fn send_click(&self, _id: &str, _callback: String) {}

    pub fn send_reorder(&self, _id: &str, _callback: String, _from_index: usize, _to_index: usize) {
    }

    pub fn send_change(
        &self,
        _id: &str,
        _field_id: String,
        _value: UiValue,
        _callback: Option<String>,
    ) {
    }
}

impl Interceptor for PluginManager {
    fn priority(&self) -> i32 {
        50
    }

    fn intercept(&self, _message: &mut MessageInfo, _outbound: bool) {}
}
