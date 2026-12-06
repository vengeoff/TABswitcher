#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Settings {
    pub version: u32,
    pub enabled: bool,
    pub auto_switch: bool,
    pub early_switch: bool,
    pub fix_two_capitals: bool,
    pub fix_caps_lock: bool,
    pub learning: bool,
    pub sound: bool,
    /// Bundle ids.
    pub excluded_apps: Vec<String>,
    pub hotkey_convert_last: String,
    pub hotkey_convert_selection: String,
    pub hotkey_transliterate: String,
    pub hotkey_toggle_case: String,
    pub hotkey_pause: String,
    /// Per-event delay for synthetic events.
    pub key_delay_us: u32,
}

impl Default for Settings {
    fn default() -> Settings {
        Settings {
            version: 1,
            enabled: true,
            auto_switch: true,
            early_switch: true,
            fix_two_capitals: true,
            fix_caps_lock: true,
            learning: true,
            sound: false,
            excluded_apps: Vec::new(),
            hotkey_convert_last: "double:shift".into(),
            hotkey_convert_selection: "opt+shift+49".into(),
            hotkey_transliterate: "ctrl+opt+17".into(),
            hotkey_toggle_case: "ctrl+opt+8".into(),
            hotkey_pause: "ctrl+opt+35".into(),
            key_delay_us: 0,
        }
    }
}
