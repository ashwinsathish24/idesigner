use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use tracing::{info, warn};
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SavedDockGroup {
    pub tabs: Vec<String>,
    pub active_tab: i32,
    #[serde(default)]
    pub strip: i32,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SavedPaletteRole {
    pub role: String,
    pub active_color: [u8; 3],
    pub inactive_color: [u8; 3],
    pub disabled_color: [u8; 3],
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct DesignerSettings {
    pub left_dock_width: f32,
    pub right_dock_width: f32,
    pub top_dock_height: f32,
    pub bottom_dock_height: f32,
    pub show_bottom_dock: bool,
    pub workspace_preset: String,
    pub preview_theme: String,
    pub snap_to_grid: bool,
    pub zoom_percent: i32,
    pub grey_background_viewer: bool,
    pub left_groups: Vec<SavedDockGroup>,
    pub right_groups: Vec<SavedDockGroup>,
    pub top_groups: Vec<SavedDockGroup>,
    pub bottom_groups: Vec<SavedDockGroup>,
    pub palette_roles: Vec<SavedPaletteRole>,
    pub palette_dark_mode: bool,
}
const DEFAULT_PALETTE_ROLES: [(&str, [u8; 3], [u8; 3], [u8; 3]); 7] = [
    ("Window", [24, 24, 27], [27, 27, 30], [20, 20, 22]),
    ("WindowText", [234, 234, 239], [161, 161, 170], [98, 98, 107]),
    ("Base", [35, 35, 39], [31, 31, 35], [24, 24, 27]),
    ("Text", [234, 234, 239], [161, 161, 170], [98, 98, 107]),
    ("Button", [46, 46, 52], [38, 38, 43], [30, 30, 34]),
    ("ButtonText", [234, 234, 239], [161, 161, 170], [98, 98, 107]),
    ("Highlight", [58, 58, 66], [46, 46, 52], [35, 35, 39]),
];
fn default_palette_roles() -> Vec<SavedPaletteRole> {
    DEFAULT_PALETTE_ROLES
        .map(|(role, active, inactive, disabled)| SavedPaletteRole {
            role: role.into(),
            active_color: active,
            inactive_color: inactive,
            disabled_color: disabled,
        })
        .to_vec()
}
impl Default for DesignerSettings {
    fn default() -> Self {
        Self {
            left_dock_width: 260.0,
            right_dock_width: 300.0,
            top_dock_height: 180.0,
            bottom_dock_height: 200.0,
            show_bottom_dock: true,
            workspace_preset: "Split".into(),
            preview_theme: "fluent".into(),
            snap_to_grid: true,
            zoom_percent: 100,
            grey_background_viewer: false,
            left_groups: vec![
                SavedDockGroup { tabs: vec!["WIDGET BOX".into()], active_tab: 0, strip: 0 },
                SavedDockGroup { tabs: vec!["RESOURCE BROWSER".into()], active_tab: 0, strip: 0 },
            ],
            right_groups: vec![
                SavedDockGroup { tabs: vec!["OBJECT INSPECTOR".into()], active_tab: 0, strip: 0 },
                SavedDockGroup { tabs: vec!["PROPERTY EDITOR".into()], active_tab: 0, strip: 0 },
            ],
            top_groups: Vec::new(),
            bottom_groups: vec![
                SavedDockGroup {
                    tabs: vec![
                        "CODE EDITOR".into(),
                        "SLOTS & STATES".into(),
                        "DIAGNOSTICS".into(),
                    ],
                    active_tab: 0,
                    strip: 0,
                },
            ],
            palette_roles: default_palette_roles(),
            palette_dark_mode: true,
        }
    }
}
impl DesignerSettings {
    fn global_settings_path() -> PathBuf {
        std::env::current_dir()
            .unwrap_or_else(|_| PathBuf::from("."))
            .join(".slint-designer-settings.json")
    }
    pub fn project_settings_path(project_dir: &Path) -> PathBuf {
        project_dir.join(".settings")
    }
    pub fn load_for_project(project_dir: Option<&Path>) -> Self {
        let path = project_dir
            .map(Self::project_settings_path)
            .filter(|p| p.exists())
            .unwrap_or_else(Self::global_settings_path);
        let mut settings = match std::fs::read_to_string(&path) {
            Ok(data) => match serde_json::from_str(&data) {
                Ok(settings) => {
                    info!(?path, "Loaded designer settings");
                    settings
                }
                Err(err) => {
                    warn!(?err, "Invalid settings file, using defaults");
                    Self::default()
                }
            },
            Err(_) => Self::default(),
        };
        if settings.palette_roles.is_empty() {
            settings.palette_roles = default_palette_roles();
            settings.palette_dark_mode = true;
        }
        settings
    }
    pub fn save_for_project(&self, project_dir: Option<&Path>) {
        let path = project_dir
            .map(Self::project_settings_path)
            .unwrap_or_else(Self::global_settings_path);
        if let Ok(json) = serde_json::to_string_pretty(self) {
            if let Err(err) = std::fs::write(&path, json) {
                warn!(?err, ?path, "Failed to save settings");
            }
        }
    }
}
