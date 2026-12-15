use crate::project::settings::DesignerSettings;
use crate::project::{
    create_project, default_projects_dir, pick_folder_dialog, pick_slint_file_dialog, ProjectTemplate,
};
use crate::StartScreen;
use slint::ComponentHandle;
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
pub struct LaunchSelection {
    pub project_dir: PathBuf,
    pub file_path: PathBuf,
    pub source: String,
    pub settings: DesignerSettings,
}
pub fn run_start_screen() -> Result<Option<LaunchSelection>, slint::PlatformError> {
    let start = StartScreen::new()?;
    let default_dir = default_projects_dir();
    start.set_project_location(default_dir.to_string_lossy().as_ref().into());
    let result: Rc<RefCell<Option<LaunchSelection>>> = Rc::new(RefCell::new(None));
    let s_weak = start.as_weak();
    start.on_drag_window(move |dx, dy| {
        if let Some(s) = s_weak.upgrade() {
            let pos = s.window().position();
            let sf = s.window().scale_factor();
            s.window().set_position(slint::PhysicalPosition::new(
                pos.x + (dx * sf).round() as i32,
                pos.y + (dy * sf).round() as i32,
            ));
        }
    });
    let s_weak = start.as_weak();
    start.on_browse_location_requested(move || {
        if let Some(s) = s_weak.upgrade() {
            let cur = PathBuf::from(s.get_project_location().as_str());
            let base = if cur.exists() { cur } else { default_projects_dir() };
            if let Some(picked) = pick_folder_dialog(&base) {
                s.set_project_location(picked.to_string_lossy().as_ref().into());
            }
        }
    });
    let s_weak = start.as_weak();
    let res_clone = result.clone();
    start.on_create_project_requested(move |name, location, tmpl_idx| {
        let Some(s) = s_weak.upgrade() else { return };
        let base_dir = PathBuf::from(location.as_str().trim());
        if base_dir.as_os_str().is_empty() {
            s.set_error_message("Please enter a valid location.".into());
            return;
        }
        let template = ProjectTemplate::from_index(tmpl_idx);
        match create_project(&base_dir, name.as_str(), template) {
            Ok((project_dir, file_path, source, settings)) => {
                *res_clone.borrow_mut() = Some(LaunchSelection {
                    project_dir,
                    file_path,
                    source,
                    settings,
                });
                let _ = s.hide();
            }
            Err(err) => {
                s.set_error_message(format!("Failed to create project: {err}").into());
            }
        }
    });
    let s_weak = start.as_weak();
    let res_clone = result.clone();
    start.on_open_project_requested(move || {
        let Some(s) = s_weak.upgrade() else { return };
        let cur = PathBuf::from(s.get_project_location().as_str());
        let base = if cur.exists() { cur } else { default_projects_dir() };
        if let Some(file_path) = pick_slint_file_dialog(&base) {
            match std::fs::read_to_string(&file_path) {
                Ok(source) => {
                    let project_dir = file_path
                        .parent()
                        .map(PathBuf::from)
                        .unwrap_or_else(default_projects_dir);
                    let settings = DesignerSettings::load_for_project(Some(&project_dir));
                    *res_clone.borrow_mut() = Some(LaunchSelection {
                        project_dir,
                        file_path,
                        source,
                        settings,
                    });
                    let _ = s.hide();
                }
                Err(err) => {
                    s.set_error_message(format!("Failed to open file: {err}").into());
                }
            }
        }
    });
    let s_weak = start.as_weak();
    start.on_cancel_requested(move || {
        if let Some(s) = s_weak.upgrade() {
            let _ = s.hide();
        }
    });
    start.run()?;
    let selection = result.borrow_mut().take();
    Ok(selection)
}
