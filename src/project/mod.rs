pub mod launcher;
pub mod resources;
pub mod settings;
use settings::DesignerSettings;
use std::path::{Path, PathBuf};
use std::process::Command;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProjectTemplate {
    SidebarTopbar,
    BlankSlate,
}
impl ProjectTemplate {
    pub fn from_index(idx: i32) -> Self {
        match idx {
            0 => Self::SidebarTopbar,
            _ => Self::BlankSlate,
        }
    }
    pub fn slint_source(self) -> &'static str {
        match self {
            Self::SidebarTopbar => {
                r#"import { Button, HorizontalBox, Palette, VerticalBox } from "std-widgets.slint";
export component AppWindow inherits Window {
    title: "My App";
    width: 640px;
    height: 420px;
    background: Palette.background;
    in-out property <bool> is-dark: Palette.color-scheme == ColorScheme.dark;
    verticalbox1 := VerticalBox {
        spacing: 0px;
        padding: 0px;
        topbar1 := Rectangle {
            height: 44px;
            background: Palette.alternate-background;
            horizontalbox1 := HorizontalBox {
                padding-left: 12px;
                padding-right: 12px;
                title1 := Text {
                    text: "My App";
                    color: Palette.foreground;
                    font-size: 15px;
                    font-weight: 700;
                    vertical-alignment: center;
                }
            }
        }
        body1 := HorizontalBox {
            spacing: 0px;
            padding: 0px;
            vertical-stretch: 1;
            sidebar1 := Rectangle {
                width: 180px;
                background: Palette.control-background;
                verticalbox2 := VerticalBox {
                    padding: 10px;
                    spacing: 8px;
                    alignment: start;
                    nav_btn1 := Button {
                        text: "Dashboard";
                    }
                    nav_btn2 := Button {
                        text: "Settings";
                    }
                }
            }
            content1 := Rectangle {
                horizontal-stretch: 1;
                background: Palette.background;
                verticalbox3 := VerticalBox {
                    padding: 16px;
                    spacing: 12px;
                    alignment: start;
                    heading1 := Text {
                        text: "Welcome";
                        color: Palette.foreground;
                        font-size: 18px;
                    }
                }
            }
        }
    }
}
"#
            }
            Self::BlankSlate => {
                r#"import { Palette } from "std-widgets.slint";
export component AppWindow inherits Window {
    title: "My App";
    width: 480px;
    height: 360px;
    background: Palette.background;
    in-out property <bool> is-dark: Palette.color-scheme == ColorScheme.dark;
}
"#
            }
        }
    }
}
pub fn create_project(
    base_dir: &Path,
    project_name: &str,
    template: ProjectTemplate,
) -> std::io::Result<(PathBuf, PathBuf, String, DesignerSettings)> {
    let clean_name = project_name
        .trim()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
        .collect::<String>();
    let folder_name = if clean_name.is_empty() {
        "slint_app".to_string()
    } else {
        clean_name
    };
    let project_dir = base_dir.join(&folder_name);
    std::fs::create_dir_all(&project_dir)?;
    let main_file = project_dir.join("main.slint");
    let source = template.slint_source().to_string();
    std::fs::write(&main_file, &source)?;
    let settings = DesignerSettings::default();
    settings.save_for_project(Some(&project_dir));
    Ok((project_dir, main_file, source, settings))
}
pub fn default_projects_dir() -> PathBuf {
    std::env::var_os("USERPROFILE")
        .map(PathBuf::from)
        .map(|p| p.join("Documents"))
        .filter(|p| p.exists())
        .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")))
}
pub fn pick_folder_dialog(initial: &Path) -> Option<PathBuf> {
    let init_str = initial.to_string_lossy().replace('\'', "''");
    let script = format!(
        "Add-Type -AssemblyName System.Windows.Forms; \
         $d = New-Object System.Windows.Forms.FolderBrowserDialog; \
         $d.SelectedPath = '{init_str}'; \
         if ($d.ShowDialog() -eq [System.Windows.Forms.DialogResult]::OK) {{ Write-Output $d.SelectedPath }}"
    );
    let out = Command::new("powershell")
        .args(["-NoProfile", "-STA", "-Command", &script])
        .output()
        .ok()?;
    let path = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if path.is_empty() {
        None
    } else {
        Some(PathBuf::from(path))
    }
}
pub fn pick_slint_file_dialog(initial: &Path) -> Option<PathBuf> {
    let init_str = initial.to_string_lossy().replace('\'', "''");
    let script = format!(
        "Add-Type -AssemblyName System.Windows.Forms; \
         $d = New-Object System.Windows.Forms.OpenFileDialog; \
         $d.InitialDirectory = '{init_str}'; \
         $d.Filter = 'Slint files (*.slint)|*.slint|All files (*.*)|*.*'; \
         if ($d.ShowDialog() -eq [System.Windows.Forms.DialogResult]::OK) {{ Write-Output $d.FileName }}"
    );
    let out = Command::new("powershell")
        .args(["-NoProfile", "-STA", "-Command", &script])
        .output()
        .ok()?;
    let path = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if path.is_empty() {
        None
    } else {
        Some(PathBuf::from(path))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_templates_and_settings_roundtrip() {
        assert!(ProjectTemplate::SidebarTopbar.slint_source().contains("sidebar1"));
        assert!(ProjectTemplate::BlankSlate.slint_source().contains("AppWindow"));
        let tmp = std::env::temp_dir().join("slint_designer_test_proj");
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();
        let (proj_dir, main_file, src, settings) =
            create_project(&tmp, "DemoApp", ProjectTemplate::SidebarTopbar).unwrap();
        assert!(main_file.exists());
        assert!(DesignerSettings::project_settings_path(&proj_dir).exists());
        assert!(src.contains("topbar1"));
        let mut mod_settings = settings.clone();
        mod_settings.grey_background_viewer = true;
        mod_settings.zoom_percent = 125;
        mod_settings.save_for_project(Some(&proj_dir));
        let loaded = DesignerSettings::load_for_project(Some(&proj_dir));
        assert!(loaded.grey_background_viewer);
        assert_eq!(loaded.zoom_percent, 125);
        assert_eq!(loaded.left_groups.len(), 2);
        let _ = std::fs::remove_dir_all(&tmp);
    }
}
