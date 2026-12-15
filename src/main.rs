slint::include_modules!();
mod ast;
mod catalog;
mod commands;
mod project;
mod runtime;
use crate::catalog::palette;
use crate::project::{launcher, resources};
use crate::runtime::{app_state, canvas_logic, docking, property_sync};
use std::cell::RefCell;
use std::rc::Rc;
use slint::{Color, ComponentHandle, ModelRc, VecModel};
use crate::app_state::{build_widget_entries, AppController};
use crate::ast::{parser, serializer};
use crate::canvas_logic::find_element_at;
use crate::commands::SourceEditCommand;
use crate::docking::{
    apply_saved_dock_groups, assign_panel_to_slot, clear_panel_from_slots,
    collect_saved_dock_groups, compute_pane_dock_target, place_panel_in_first_empty_slot,
    set_group_active_tab, sync_windows_menu_state,
};
use crate::launcher::run_start_screen;
use crate::palette::setup_palette_editor;
use crate::project::settings::{DesignerSettings, SavedPaletteRole};
use crate::runtime::{RuntimeHandle, WorkerCommand};
fn apply_persisted_palette(ui: &MainWindow, settings: &DesignerSettings) {
    ui.set_palette_dark_mode(settings.palette_dark_mode);
    if settings.palette_roles.is_empty() {
        return;
    }
    let mut rows: Vec<PaletteRoleRow> = Vec::with_capacity(settings.palette_roles.len());
    for pr in &settings.palette_roles {
        rows.push(PaletteRoleRow {
            role: pr.role.clone().into(),
            active_color: Color::from_rgb_u8(pr.active_color[0], pr.active_color[1], pr.active_color[2]),
            inactive_color: Color::from_rgb_u8(pr.inactive_color[0], pr.inactive_color[1], pr.inactive_color[2]),
            disabled_color: Color::from_rgb_u8(pr.disabled_color[0], pr.disabled_color[1], pr.disabled_color[2]),
        });
    }
    ui.set_palette_roles(ModelRc::new(VecModel::from(rows)));
}
fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--render-worker") {
        runtime::render_worker::run_render_worker();
        return;
    }
    if let Some(pos) = args.iter().position(|a| a == "--run-preview") {
        if let Some(path) = args.get(pos + 1) {
            let style = args.get(pos + 2).map(|s| s.as_str()).unwrap_or("fluent");
            let dark = args.get(pos + 3).map(|s| s == "dark").unwrap_or(true);
            let palette_json = args.get(pos + 4).and_then(|p| std::fs::read_to_string(p).ok());
            let source_path = args.get(pos + 5).cloned().unwrap_or_else(|| path.clone());
            let palette_colors: Vec<(String, [u8; 3])> = palette_json
                .and_then(|s| serde_json::from_str(&s).ok())
                .unwrap_or_default();
            let rt = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .expect("Failed to build tokio runtime");
            let mut compiler = slint_interpreter::Compiler::default();
            let effective_style = if style == "fluent" && dark {
                "fluent-dark".to_string()
            } else if style == "fluent" && !dark {
                "fluent-light".to_string()
            } else {
                style.to_string()
            };
            if !effective_style.is_empty() {
                compiler.set_style(effective_style);
            }
            let raw_src = std::fs::read_to_string(path).unwrap_or_default();
            let styled_src = runtime::apply_palette_to_source(&raw_src, &palette_colors);
            let result = rt.block_on(compiler.build_from_source(styled_src, std::path::PathBuf::from(source_path)));
            if let Some(comp) = result.components().next() {
                if let Ok(instance) = comp.create() {
                    let _ = instance.set_global_property(
                        "Palette",
                        "color-scheme",
                        slint_interpreter::Value::EnumerationValue(
                            "ColorScheme".into(),
                            if dark { "dark" } else { "light" }.into(),
                        ),
                    );
                    runtime::apply_palette_to_instance(&instance, &palette_colors);
                    let _ = slint_interpreter::ComponentHandle::run(&instance);
                }
            }
        }
        return;
    }
    tracing_subscriber::fmt::init();
    let Ok(Some(launch)) = run_start_screen() else {
        return;
    };
    let main_window = MainWindow::new().expect("Failed to create MainWindow");
    main_window.set_active_file(launch.file_path.to_string_lossy().as_ref().into());
    apply_saved_dock_groups(&main_window, &launch.settings);
    sync_windows_menu_state(&main_window, &[]);
    apply_persisted_palette(&main_window, &launch.settings);
    let rt_handle = Rc::new(RuntimeHandle::start(main_window.as_weak()));
    let controller = Rc::new(RefCell::new(AppController::new(&launch.source)));
    controller.borrow_mut().file_path = launch.file_path.clone();
    let all_widgets = catalog::all_widgets();
    main_window.set_widget_box_items(build_widget_entries(&all_widgets, ""));
    {
        let mut c = controller.borrow_mut();
        c.sync_ui(&main_window, &rt_handle.cmd_tx);
    }
    let _ = setup_palette_editor(&main_window);
    let resource_manifest = Rc::new(RefCell::new(resources::ResourceManifest::load_or_scan(
        &launch.project_dir,
    )));
    let collapsed_prefixes: Rc<RefCell<std::collections::HashSet<String>>> =
        Rc::new(RefCell::new(std::collections::HashSet::new()));
    let resource_filter = Rc::new(RefCell::new(String::new()));
    resources::sync_resource_browser(
        &main_window,
        &launch.project_dir,
        &resource_manifest.borrow(),
        &collapsed_prefixes.borrow(),
        "",
    );
    {
        let ui_w = main_window.as_weak();
        let proj = launch.project_dir.clone();
        let man = Rc::clone(&resource_manifest);
        let col = Rc::clone(&collapsed_prefixes);
        let flt = Rc::clone(&resource_filter);
        main_window.on_resource_prefix_toggled(move |pfx| {
            if let Some(ui) = ui_w.upgrade() {
                let mut c = col.borrow_mut();
                let s = pfx.to_string();
                if !c.remove(&s) {
                    c.insert(s);
                }
                resources::sync_resource_browser(&ui, &proj, &man.borrow(), &c, &flt.borrow());
            }
        });
    }
    {
        let ui_w = main_window.as_weak();
        let proj = launch.project_dir.clone();
        let man = Rc::clone(&resource_manifest);
        let col = Rc::clone(&collapsed_prefixes);
        let flt = Rc::clone(&resource_filter);
        main_window.on_resource_filter_changed(move |q| {
            if let Some(ui) = ui_w.upgrade() {
                *flt.borrow_mut() = q.to_string();
                resources::sync_resource_browser(&ui, &proj, &man.borrow(), &col.borrow(), q.as_str());
            }
        });
    }
    {
        let ui_w = main_window.as_weak();
        let proj = launch.project_dir.clone();
        let man = Rc::clone(&resource_manifest);
        let col = Rc::clone(&collapsed_prefixes);
        let flt = Rc::clone(&resource_filter);
        main_window.on_refresh_resources_requested(move || {
            if let Some(ui) = ui_w.upgrade() {
                let scanned = resources::scan_assets_as_manifest(&proj);
                let mut m = man.borrow_mut();
                for sg in scanned.prefixes {
                    if let Some(existing) = m.prefixes.iter_mut().find(|g| g.prefix == sg.prefix) {
                        for f in sg.files {
                            if !existing.files.contains(&f) {
                                existing.files.push(f);
                            }
                        }
                    } else {
                        m.prefixes.push(sg);
                    }
                }
                let _ = m.save_qrc(&proj);
                resources::sync_resource_browser(&ui, &proj, &m, &col.borrow(), &flt.borrow());
            }
        });
    }
    {
        let ui_w = main_window.as_weak();
        main_window.on_edit_resources_requested(move || {
            if let Some(ui) = ui_w.upgrade() {
                ui.set_resource_chooser_edit_mode(true);
                ui.set_show_resource_chooser(true);
            }
        });
    }
    {
        let ui_w = main_window.as_weak();
        main_window.on_open_resource_chooser(move |prop_name| {
            if let Some(ui) = ui_w.upgrade() {
                ui.set_resource_target_property(prop_name);
                ui.set_resource_chooser_edit_mode(false);
                ui.set_show_resource_chooser(true);
            }
        });
    }
    {
        let ui_w = main_window.as_weak();
        let c_rc = Rc::clone(&controller);
        let rt = Rc::clone(&rt_handle);
        main_window.on_resource_chosen(move |rel_path| {
            if let Some(ui) = ui_w.upgrade() {
                let prop = ui.get_resource_target_property().to_string();
                let mut c = c_rc.borrow_mut();
                if let Some(nid) = c.selected_node_id {
                    let before = ui.get_source_code().to_string();
                    let after = if rel_path.is_empty() {
                        serializer::remove_property(&c.doc, nid, &prop)
                    } else {
                        let val = format!("@image-url(\"{}\")", rel_path);
                        serializer::set_property(&c.doc, nid, &prop, &val)
                    };
                    if after != before {
                        let cmd = Box::new(SourceEditCommand {
                            description: format!("Set {}", prop),
                            before: before.clone(),
                            after,
                        });
                        let next = c.undo_stack.push_and_execute(cmd, &before);
                        c.doc = parser::parse_document(&next);
                        c.sync_ui(&ui, &rt.cmd_tx);
                    }
                }
            }
        });
    }
    {
        let ui_w = main_window.as_weak();
        let proj = launch.project_dir.clone();
        let man = Rc::clone(&resource_manifest);
        let col = Rc::clone(&collapsed_prefixes);
        let flt = Rc::clone(&resource_filter);
        main_window.on_resource_add_prefix(move |pfx| {
            if let Some(ui) = ui_w.upgrade() {
                let mut norm = pfx.trim().to_string();
                if norm.is_empty() {
                    norm = "/icons".to_string();
                } else if !norm.starts_with('/') {
                    norm = format!("/{norm}");
                }
                let mut m = man.borrow_mut();
                if !m.prefixes.iter().any(|g| g.prefix == norm) {
                    m.prefixes.push(resources::ResourcePrefix {
                        prefix: norm,
                        files: Vec::new(),
                    });
                    let _ = m.save_qrc(&proj);
                }
                resources::sync_resource_browser(&ui, &proj, &m, &col.borrow(), &flt.borrow());
            }
        });
    }
    {
        let ui_w = main_window.as_weak();
        let proj = launch.project_dir.clone();
        let man = Rc::clone(&resource_manifest);
        let col = Rc::clone(&collapsed_prefixes);
        let flt = Rc::clone(&resource_filter);
        main_window.on_resource_add_files(move |pfx| {
            if let Some(ui) = ui_w.upgrade() {
                let picked = resources::pick_resource_files_dialog(&proj);
                if picked.is_empty() {
                    return;
                }
                let clean_pfx = pfx.trim().trim_start_matches('/');
                let dest_dir = if clean_pfx.is_empty() {
                    proj.join("assets")
                } else if clean_pfx.starts_with("assets") {
                    proj.join(clean_pfx)
                } else {
                    proj.join("assets").join(clean_pfx)
                };
                let _ = std::fs::create_dir_all(&dest_dir);
                let mut m = man.borrow_mut();
                let target_prefix = if pfx.trim().is_empty() { "/".to_string() } else { pfx.to_string() };
                if !m.prefixes.iter().any(|g| g.prefix == target_prefix) {
                    m.prefixes.push(resources::ResourcePrefix {
                        prefix: target_prefix.clone(),
                        files: Vec::new(),
                    });
                }
                if let Some(grp) = m.prefixes.iter_mut().find(|g| g.prefix == target_prefix) {
                    for src in picked {
                        let rel = if let Ok(r) = src.strip_prefix(&proj) {
                            r.to_string_lossy().replace('\\', "/")
                        } else if let Some(fname) = src.file_name() {
                            let dst = dest_dir.join(fname);
                            let _ = std::fs::copy(&src, &dst);
                            dst.strip_prefix(&proj)
                                .map(|r| r.to_string_lossy().replace('\\', "/"))
                                .unwrap_or_default()
                        } else {
                            continue;
                        };
                        if !rel.is_empty() && !grp.files.contains(&rel) {
                            grp.files.push(rel);
                        }
                    }
                }
                let _ = m.save_qrc(&proj);
                resources::sync_resource_browser(&ui, &proj, &m, &col.borrow(), &flt.borrow());
            }
        });
    }
    {
        let ui_w = main_window.as_weak();
        let proj = launch.project_dir.clone();
        let man = Rc::clone(&resource_manifest);
        let col = Rc::clone(&collapsed_prefixes);
        let flt = Rc::clone(&resource_filter);
        main_window.on_resource_remove_item(move |rel| {
            if let Some(ui) = ui_w.upgrade() {
                let mut m = man.borrow_mut();
                for grp in &mut m.prefixes {
                    grp.files.retain(|f| f != rel.as_str());
                }
                m.prefixes.retain(|g| !g.files.is_empty() || g.prefix == "/");
                let _ = m.save_qrc(&proj);
                resources::sync_resource_browser(&ui, &proj, &m, &col.borrow(), &flt.borrow());
            }
        });
    }
    {
        let ui_w = main_window.as_weak();
        let widgets = all_widgets.clone();
        main_window.on_widget_search_changed(move |q| {
            if let Some(ui) = ui_w.upgrade() {
                ui.set_widget_box_items(build_widget_entries(&widgets, q.as_str()));
            }
        });
    }
    {
        let ui_w = main_window.as_weak();
        main_window.on_widget_activated(move |wname| {
            if let Some(ui) = ui_w.upgrade() {
                ui.set_status_text(format!("Selected widget: {}", wname).into());
            }
        });
    }
    {
        let ui_w = main_window.as_weak();
        let c_rc = Rc::clone(&controller);
        let rt = Rc::clone(&rt_handle);
        main_window.on_action_undo(move || {
            if let Some(ui) = ui_w.upgrade() {
                let mut c = c_rc.borrow_mut();
                let cur = ui.get_source_code().to_string();
                if let Some(prev) = c.undo_stack.undo(&cur) {
                    c.doc = parser::parse_document(&prev);
                    c.sync_ui(&ui, &rt.cmd_tx);
                }
            }
        });
    }
    {
        let ui_w = main_window.as_weak();
        let c_rc = Rc::clone(&controller);
        let rt = Rc::clone(&rt_handle);
        main_window.on_action_redo(move || {
            if let Some(ui) = ui_w.upgrade() {
                let mut c = c_rc.borrow_mut();
                let cur = ui.get_source_code().to_string();
                if let Some(next) = c.undo_stack.redo(&cur) {
                    c.doc = parser::parse_document(&next);
                    c.sync_ui(&ui, &rt.cmd_tx);
                }
            }
        });
    }
    {
        let ui_w = main_window.as_weak();
        let fpath = launch.file_path.clone();
        main_window.on_action_save(move || {
            if let Some(ui) = ui_w.upgrade() {
                let _ = std::fs::write(&fpath, ui.get_source_code().as_str());
                ui.set_status_text("Saved".into());
            }
        });
    }
    {
        let ui_w = main_window.as_weak();
        let c_rc = Rc::clone(&controller);
        main_window.on_node_selected(move |nid| {
            if let Some(ui) = ui_w.upgrade() {
                let mut c = c_rc.borrow_mut();
                c.selected_node_id = if nid >= 0 { Some(nid as usize) } else { None };
                c.active_mode = "Default".to_string();
                ui.set_selected_node_id(nid);
                let els = ui.get_canvas_elements();
                let mut updated = Vec::with_capacity(slint::Model::row_count(&els));
                for i in 0..slint::Model::row_count(&els) {
                    if let Some(mut el) = slint::Model::row_data(&els, i) {
                        el.selected = el.node_id == nid;
                        updated.push(el);
                    }
                }
                ui.set_canvas_elements(slint::ModelRc::new(slint::VecModel::from(updated)));
                let objs = ui.get_inspector_nodes();
                let mut updated_objs = Vec::with_capacity(slint::Model::row_count(&objs));
                for i in 0..slint::Model::row_count(&objs) {
                    if let Some(mut obj) = slint::Model::row_data(&objs, i) {
                        obj.selected = obj.node_id == nid;
                        updated_objs.push(obj);
                    }
                }
                ui.set_inspector_nodes(slint::ModelRc::new(slint::VecModel::from(updated_objs)));
                let palette_rows = ui.get_palette_roles();
                let mut palette_colors: Vec<(String, [u8; 3])> = Vec::new();
                for i in 0..slint::Model::row_count(&palette_rows) {
                    if let Some(r) = slint::Model::row_data(&palette_rows, i) {
                        let c = r.active_color;
                        palette_colors.push((r.role.to_string(), [c.red(), c.green(), c.blue()]));
                    }
                }
                let rows = property_sync::build_property_rows(
                    &c.doc,
                    c.selected_node_id,
                    &c.active_mode,
                    &c.object_modes,
                    &palette_colors,
                );
                ui.set_property_rows(slint::ModelRc::new(slint::VecModel::from(rows)));
                canvas_logic::sync_object_modes_ui(&c, &ui);
                canvas_logic::sync_slot_connections_ui(&c, &ui);
                if ui.get_designer_mode() == 1 && nid >= 0 {
                    if c.slots_step == 0 || c.slots_step == 1 {
                        c.slot_source = Some(nid as usize);
                        c.slots_step = 1;
                        ui.set_slots_step(1);
                        let etype = c
                            .doc
                            .find_node(nid as usize)
                            .map(|n| n.element_type.clone())
                            .unwrap_or_else(|| "Button".to_string());
                        let actions = canvas_logic::available_callbacks_for_widget(&etype);
                        let model: Vec<slint::SharedString> = actions.into_iter().map(Into::into).collect();
                        ui.set_slot_available_actions(slint::ModelRc::new(slint::VecModel::from(model)));
                        ui.set_slot_popover_x(120.0);
                        ui.set_slot_popover_y(120.0);
                        ui.set_slot_action_popover_visible(true);
                        ui.set_slot_popover_visible(false);
                        canvas_logic::sync_slot_roles_on_canvas(&c, &ui);
                    } else if c.slots_step == 2 {
                        c.slot_target = Some(nid as usize);
                        let modes: Vec<slint::SharedString> = c
                            .doc
                            .find_node(nid as usize)
                            .and_then(|n| n.element_id.as_ref())
                            .and_then(|eid| c.object_modes.get(eid))
                            .map(|v| v.iter().cloned().map(Into::into).collect())
                            .unwrap_or_else(|| vec!["Default".into()]);
                        ui.set_slot_target_modes(slint::ModelRc::new(slint::VecModel::from(modes)));
                        ui.set_slot_popover_x(120.0);
                        ui.set_slot_popover_y(120.0);
                        ui.set_slot_action_popover_visible(false);
                        ui.set_slot_popover_visible(true);
                        canvas_logic::sync_slot_roles_on_canvas(&c, &ui);
                    }
                }
            }
        });
    }
    {
        let ui_w = main_window.as_weak();
        main_window.on_canvas_pointer_pressed(move |mx, my| {
            if let Some(ui) = ui_w.upgrade() {
                let els = ui.get_canvas_elements();
                if let Some(nid) = canvas_logic::find_element_at_for_mode(&els, mx as f32, my as f32, false) {
                    ui.invoke_node_selected(nid);
                }
            }
        });
    }
    {
        let ui_w = main_window.as_weak();
        let c_rc = Rc::clone(&controller);
        let rt = Rc::clone(&rt_handle);
        main_window.on_property_edited(move |pname, pval| {
            if let Some(ui) = ui_w.upgrade() {
                let mut c = c_rc.borrow_mut();
                if let Some(nid) = c.selected_node_id {
                    let before = ui.get_source_code().to_string();
                    let is_layout = c
                        .doc
                        .find_node(nid)
                        .map(|n| app_state::is_layout_type(&n.element_type))
                        .unwrap_or(false);
                    let has_width = c
                        .doc
                        .find_node(nid)
                        .map(|n| n.properties.iter().any(|p| p.name == "width"))
                        .unwrap_or(false);
                    let has_height = c
                        .doc
                        .find_node(nid)
                        .map(|n| n.properties.iter().any(|p| p.name == "height"))
                        .unwrap_or(false);
                    let raw_val = pval.as_str().trim();
                    let normalized_val: String = if matches!(
                        pname.as_str(),
                        "text" | "title" | "placeholder-text" | "label" | "tooltip"
                    ) {
                        if raw_val.starts_with('"') || raw_val.contains(" ? ") || raw_val.starts_with("root.") {
                            raw_val.to_string()
                        } else {
                            format!("\"{}\"", raw_val.replace('"', "\\\""))
                        }
                    } else if matches!(
                        pname.as_str(),
                        "x" | "y"
                            | "width"
                            | "height"
                            | "min-width"
                            | "min-height"
                            | "max-width"
                            | "max-height"
                            | "padding"
                            | "padding-left"
                            | "padding-right"
                            | "padding-top"
                            | "padding-bottom"
                            | "spacing"
                            | "font-size"
                            | "border-radius"
                            | "border-width"
                            | "viewport-width"
                            | "viewport-height"
                            | "viewport-x"
                            | "viewport-y"
                    ) && raw_val.parse::<f32>().is_ok()
                    {
                        format!("{raw_val}px")
                    } else {
                        raw_val.to_string()
                    };
                    let pval = slint::SharedString::from(normalized_val.as_str());
                    let after = if pname == "Move window" {
                        serializer::set_frameless_move_support(&before, pval == "true")
                    } else if pname == "Resize window" {
                        serializer::set_frameless_resize_support(&before, pval == "true")
                    } else if pname == "options (CSV)" {
                        serializer::apply_csv_options(&c.doc, nid, pval.as_str())
                    } else if pname == "background" && is_layout {
                        let node = c.doc.find_node(nid).cloned().unwrap();
                        if pval.trim() == "transparent" {
                            if node.children.len() == 1 && node.children[0].element_type == "Rectangle" {
                                let rect = &node.children[0];
                                let inner_src = if rect.children.len() == 1
                                    && app_state::is_layout_type(&rect.children[0].element_type)
                                {
                                    let inner = &rect.children[0];
                                    before[inner.body_start..inner.body_end].to_string()
                                } else {
                                    before[rect.body_start..rect.body_end].to_string()
                                };
                                let mut raw = String::with_capacity(before.len());
                                raw.push_str(&before[..rect.span.start]);
                                raw.push_str(&inner_src);
                                raw.push_str(&before[rect.span.end..]);
                                serializer::format_slint_source(&raw)
                            } else {
                                before.clone()
                            }
                        } else if node.children.len() == 1 && node.children[0].element_type == "Rectangle" {
                            serializer::set_property(&c.doc, node.children[0].node_id, "background", pval.as_str())
                        } else {
                            let children_src = if let (Some(first), Some(last)) = (node.children.first(), node.children.last()) {
                                before[first.span.start..last.span.end].to_string()
                            } else {
                                String::new()
                            };
                            let wrapped = format!(
                                "Rectangle {{\nbackground: {};\n{} {{\n{}\n}}\n}}",
                                pval.as_str(),
                                node.element_type,
                                children_src
                            );
                            let mut raw = String::with_capacity(before.len() + wrapped.len());
                            if let (Some(first), Some(last)) = (node.children.first(), node.children.last()) {
                                raw.push_str(&before[..first.span.start]);
                                raw.push_str(&wrapped);
                                raw.push_str(&before[last.span.end..]);
                            } else {
                                raw.push_str(&before[..node.body_end]);
                                raw.push_str(&format!("\n{wrapped}\n"));
                                raw.push_str(&before[node.body_end..]);
                            }
                            let d1 = parser::parse_document(&serializer::format_slint_source(&raw));
                            serializer::set_property(&d1, nid, "padding", "0px")
                        }
                    } else if c.active_mode != "Default" {
                        if let Some((eid, mode_idx)) =
                            canvas_logic::selected_mode_index(&c)
                        {
                            let mut s = serializer::set_mode_property(
                                &before,
                                &eid,
                                mode_idx,
                                pname.as_str(),
                                pval.as_str(),
                            );
                            if pname == "visible" && is_layout {
                                fn collect_missing_eids(
                                    node: &ast::model::ComponentNode,
                                    out: &mut Vec<(usize, String)>,
                                ) {
                                    for ch in &node.children {
                                        if ch.element_id.is_none() {
                                            out.push((ch.node_id, ch.element_type.clone()));
                                        }
                                        collect_missing_eids(ch, out);
                                    }
                                }
                                let mut missing = Vec::new();
                                if let Some(n) = c.doc.find_node(nid) {
                                    collect_missing_eids(n, &mut missing);
                                }
                                for (cid, etype) in missing {
                                    let d = parser::parse_document(&s);
                                    let gen_id = serializer::next_unique_element_id(&d, &etype);
                                    s = serializer::rename_element_id(&d, cid, &gen_id);
                                }
                                let d_after_ids = parser::parse_document(&s);
                                fn collect_eids(node: &ast::model::ComponentNode, out: &mut Vec<String>) {
                                    for ch in &node.children {
                                        if let Some(id) = &ch.element_id {
                                            out.push(id.clone());
                                        }
                                        collect_eids(ch, out);
                                    }
                                }
                                let mut child_eids = Vec::new();
                                if let Some(n) = d_after_ids.find_node(nid) {
                                    collect_eids(n, &mut child_eids);
                                }
                                for ceid in child_eids {
                                    s = serializer::set_mode_property(&s, &eid, mode_idx, &format!("{ceid}.visible"), pval.as_str());
                                }
                                let lim = if pval == "false" { "0px" } else { "10000px" };
                                if has_width {
                                    if pval == "false" {
                                        s = serializer::set_mode_property(&s, &eid, mode_idx, "width", "0px");
                                    } else if c.doc.find_node(nid).and_then(|n| n.properties.iter().find(|p| p.name == "width")).map(|p| p.value.trim() == "0px").unwrap_or(false) {
                                        s = serializer::set_mode_property(&s, &eid, mode_idx, "width", "180px");
                                    }
                                } else {
                                    s = serializer::set_mode_property(&s, &eid, mode_idx, "max-width", lim);
                                }
                                if has_height {
                                    if pval == "false" {
                                        s = serializer::set_mode_property(&s, &eid, mode_idx, "height", "0px");
                                    } else if c.doc.find_node(nid).and_then(|n| n.properties.iter().find(|p| p.name == "height")).map(|p| p.value.trim() == "0px").unwrap_or(false) {
                                        s = serializer::set_mode_property(&s, &eid, mode_idx, "height", "180px");
                                    }
                                } else {
                                    s = serializer::set_mode_property(&s, &eid, mode_idx, "max-height", lim);
                                }
                            }
                            s
                        } else {
                            before.clone()
                        }
                    } else if pname == "visible" && is_layout {
                        fn collect_ids(node: &ast::model::ComponentNode, out: &mut Vec<usize>) {
                            out.push(node.node_id);
                            for ch in &node.children {
                                collect_ids(ch, out);
                            }
                        }
                        let mut ids = Vec::new();
                        if let Some(n) = c.doc.find_node(nid) {
                            collect_ids(n, &mut ids);
                        }
                        let mut s1 = c.doc.source.clone();
                        for id in ids {
                            let d = parser::parse_document(&s1);
                            s1 = serializer::set_property(&d, id, "visible", pval.as_str());
                        }
                        if pval == "false" {
                            let d1 = parser::parse_document(&s1);
                            if has_width {
                                s1 = serializer::set_property(&d1, nid, "width", "0px");
                            } else {
                                s1 = serializer::set_property(&d1, nid, "max-width", "0px");
                            }
                            let d2 = parser::parse_document(&s1);
                            if has_height {
                                s1 = serializer::set_property(&d2, nid, "height", "0px");
                            } else {
                                s1 = serializer::set_property(&d2, nid, "max-height", "0px");
                            }
                        } else {
                            let d1 = parser::parse_document(&s1);
                            s1 = serializer::remove_property(&d1, nid, "max-width");
                            let d2 = parser::parse_document(&s1);
                            s1 = serializer::remove_property(&d2, nid, "max-height");
                        }
                        s1
                    } else {
                        serializer::set_property(&c.doc, nid, pname.as_str(), pval.as_str())
                    };
                    if after != before {
                        let cmd = Box::new(SourceEditCommand {
                            description: format!("Edit {}", pname),
                            before: before.clone(),
                            after,
                        });
                        let next = c.undo_stack.push_and_execute(cmd, &before);
                        c.doc = parser::parse_document(&next);
                        c.sync_ui(&ui, &rt.cmd_tx);
                    }
                }
            }
        });
    }
    {
        let ui_w = main_window.as_weak();
        let c_rc = Rc::clone(&controller);
        let rt = Rc::clone(&rt_handle);
        main_window.on_action_delete_selected(move || {
            if let Some(ui) = ui_w.upgrade() {
                let mut c = c_rc.borrow_mut();
                if let Some(nid) = c.selected_node_id {
                    let before = ui.get_source_code().to_string();
                    let after = serializer::delete_node(&c.doc, nid);
                    if after != before {
                        let cmd = Box::new(SourceEditCommand {
                            description: "Delete node".to_string(),
                            before: before.clone(),
                            after,
                        });
                        let next = c.undo_stack.push_and_execute(cmd, &before);
                        c.selected_node_id = None;
                        c.doc = parser::parse_document(&next);
                        c.sync_ui(&ui, &rt.cmd_tx);
                    }
                }
            }
        });
    }
    let floating_panels: Rc<RefCell<Vec<FloatingPanel>>> = Rc::new(RefCell::new(Vec::new()));
    let spawn_floating = {
        let ui_w = main_window.as_weak();
        let fp_vec = Rc::clone(&floating_panels);
        Rc::new(move |panel_id: String| {
            let Some(ui) = ui_w.upgrade() else { return };
            let Ok(fp) = FloatingPanel::new() else { return };
            fp.set_panel_title(panel_id.clone().into());
            fp.set_widget_box_items(ui.get_widget_box_items());
            fp.set_asset_items(ui.get_asset_items());
            fp.set_inspector_nodes(ui.get_inspector_nodes());
            fp.set_property_rows(ui.get_property_rows());
            fp.set_source_code(ui.get_source_code());
            fp.set_diagnostic_items(ui.get_diagnostic_items());
            let fp_w = fp.as_weak();
            fp.on_move_window(move |dx, dy| {
                if let Some(f) = fp_w.upgrade() {
                    let pos = f.window().position();
                    f.window().set_position(slint::PhysicalPosition::new(
                        pos.x + dx as i32,
                        pos.y + dy as i32,
                    ));
                }
            });
            let ui_db = ui_w.clone();
            let fp_db = fp.as_weak();
            let fp_vec_db = Rc::clone(&fp_vec);
            let pid_db = panel_id.clone();
            fp.on_dock_back(move || {
                if let Some(f) = fp_db.upgrade() {
                    let _ = f.hide();
                }
                fp_vec_db.borrow_mut().retain(|x| x.get_panel_title().as_str() != pid_db);
                if let Some(u) = ui_db.upgrade() {
                    place_panel_in_first_empty_slot(&u, &pid_db);
                    sync_windows_menu_state(&u, &fp_vec_db.borrow());
                }
            });
            let ui_dr = ui_w.clone();
            let fp_dr = fp.as_weak();
            let fp_vec_dr = Rc::clone(&fp_vec);
            let pid_dr = panel_id.clone();
            fp.on_drag_released(move || {
                let (Some(u), Some(f)) = (ui_dr.upgrade(), fp_dr.upgrade()) else { return };
                let fpos = f.window().position();
                let mpos = u.window().position();
                let sf = u.window().scale_factor().max(1.0);
                let target = compute_pane_dock_target(
                    &u,
                    (fpos.x - mpos.x) as f32 / sf,
                    (fpos.y - mpos.y) as f32 / sf,
                    true,
                );
                if target.zone != "float" && !target.zone.is_empty() {
                    let _ = f.hide();
                    fp_vec_dr.borrow_mut().retain(|x| x.get_panel_title().as_str() != pid_dr);
                    assign_panel_to_slot(&u, &target.zone, &pid_dr);
                    sync_windows_menu_state(&u, &fp_vec_dr.borrow());
                }
            });
            let _ = fp.show();
            fp_vec.borrow_mut().push(fp);
            sync_windows_menu_state(&ui, &fp_vec.borrow());
        })
    };
    {
        let ui_w = main_window.as_weak();
        main_window.on_dock_tab_selected(move |side, gidx, tidx| {
            if let Some(ui) = ui_w.upgrade() {
                set_group_active_tab(&ui, side.as_str(), gidx as usize, tidx as usize);
            }
        });
    }
    {
        let ui_w = main_window.as_weak();
        let fp_vec = Rc::clone(&floating_panels);
        main_window.on_toggle_panel(move |panel_id| {
            if let Some(ui) = ui_w.upgrade() {
                clear_panel_from_slots(&ui, panel_id.as_str());
                place_panel_in_first_empty_slot(&ui, panel_id.as_str());
                sync_windows_menu_state(&ui, &fp_vec.borrow());
            }
        });
    }
    {
        let ui_w = main_window.as_weak();
        main_window.on_dock_panel_drag_moved(move |_panel_id, ax, ay| {
            if let Some(ui) = ui_w.upgrade() {
                let target = compute_pane_dock_target(&ui, ax, ay, true);
                ui.set_dock_drop_zone(target.zone.into());
                ui.set_dock_overlay_x(target.x);
                ui.set_dock_overlay_y(target.y);
                ui.set_dock_overlay_w(target.w);
                ui.set_dock_overlay_h(target.h);
                ui.set_dock_overlay_label(target.label.into());
            }
        });
    }
    {
        let ui_w = main_window.as_weak();
        let fp_vec = Rc::clone(&floating_panels);
        let spawner = Rc::clone(&spawn_floating);
        main_window.on_dock_panel_drag_released(move |panel_id, ax, ay| {
            if let Some(ui) = ui_w.upgrade() {
                ui.set_dock_drop_zone("".into());
                ui.set_dock_overlay_w(0.0);
                ui.set_dock_overlay_h(0.0);
                let target = compute_pane_dock_target(&ui, ax, ay, true);
                if target.zone == "float" {
                    clear_panel_from_slots(&ui, panel_id.as_str());
                    spawner(panel_id.to_string());
                } else if !target.zone.is_empty() {
                    assign_panel_to_slot(&ui, &target.zone, panel_id.as_str());
                    sync_windows_menu_state(&ui, &fp_vec.borrow());
                }
            }
        });
    }
    {
        let ui_w = main_window.as_weak();
        let c_rc = Rc::clone(&controller);
        let rt = Rc::clone(&rt_handle);
        main_window.on_source_edited(move |src| {
            if let Some(ui) = ui_w.upgrade() {
                let mut c = c_rc.borrow_mut();
                c.doc = parser::parse_document(src.as_str());
                c.sync_ui(&ui, &rt.cmd_tx);
            }
        });
    }
    {
        let ui_w = main_window.as_weak();
        let c_rc = Rc::clone(&controller);
        let rt = Rc::clone(&rt_handle);
        main_window.on_canvas_widget_dropped(move |wname, mx, my, ignore_layout| {
            if let Some(ui) = ui_w.upgrade() {
                let mut c = c_rc.borrow_mut();
                let els = ui.get_canvas_elements();
                let root_id = c.doc.root.as_ref().map(|r| r.node_id).unwrap_or(1);
                let pid = if ignore_layout {
                    root_id
                } else {
                    canvas_logic::find_container_for_drop(&els, mx as f32, my as f32, None)
                        .unwrap_or(root_id as i32) as usize
                };
                let widgets = catalog::all_widgets();
                if let Some(meta) = widgets.iter().find(|w| w.name == wname.as_str()) {
                    app_state::insert_widget_into_doc(
                        &mut c,
                        &ui,
                        &rt.cmd_tx,
                        meta,
                        pid,
                        None,
                        (mx as i32, my as i32),
                    );
                }
            }
        });
    }
    {
        let ui_w = main_window.as_weak();
        let c_rc = Rc::clone(&controller);
        let rt = Rc::clone(&rt_handle);
        main_window.on_node_renamed(move |nid, new_id| {
            if let Some(ui) = ui_w.upgrade() {
                let mut c = c_rc.borrow_mut();
                let before = ui.get_source_code().to_string();
                let after = serializer::rename_element_id(&c.doc, nid as usize, new_id.as_str());
                if after != before {
                    let cmd = Box::new(SourceEditCommand {
                        description: format!("Rename {}", new_id),
                        before: before.clone(),
                        after,
                    });
                    let next = c.undo_stack.push_and_execute(cmd, &before);
                    c.doc = parser::parse_document(&next);
                    c.sync_ui(&ui, &rt.cmd_tx);
                }
            }
        });
    }
    {
        let ui_w = main_window.as_weak();
        let c_rc = Rc::clone(&controller);
        let rt = Rc::clone(&rt_handle);
        main_window.on_node_reordered(move |dragged_id, target_id, mode| {
            if let Some(ui) = ui_w.upgrade() {
                let mut c = c_rc.borrow_mut();
                let before = ui.get_source_code().to_string();
                let after = serializer::move_node_to(&c.doc, dragged_id as usize, target_id as usize, mode as usize, None);
                if after != before {
                    let cmd = Box::new(SourceEditCommand {
                        description: "Reorder node".to_string(),
                        before: before.clone(),
                        after,
                    });
                    let next = c.undo_stack.push_and_execute(cmd, &before);
                    c.doc = parser::parse_document(&next);
                    c.sync_ui(&ui, &rt.cmd_tx);
                }
            }
        });
    }
    {
        let ui_w = main_window.as_weak();
        let c_rc = Rc::clone(&controller);
        main_window.on_designer_mode_changed(move |mode| {
            if let Some(ui) = ui_w.upgrade() {
                let mut c = c_rc.borrow_mut();
                c.slots_step = 0;
                c.slot_source = None;
                c.slot_action = None;
                c.slot_target = None;
                c.slot_chosen_mode = None;
                ui.set_slots_step(0);
                ui.set_slot_action_popover_visible(false);
                ui.set_slot_popover_visible(false);
                canvas_logic::sync_slot_roles_on_canvas(&c, &ui);
                if mode == 1 {
                    ui.set_status_text("Slots & States Mode: Ctrl+Click source element".into());
                } else {
                    ui.set_status_text("Design Mode".into());
                }
            }
        });
    }
    {
        let ui_w = main_window.as_weak();
        let c_rc = Rc::clone(&controller);
        main_window.on_action_cancel_slots(move || {
            if let Some(ui) = ui_w.upgrade() {
                let mut c = c_rc.borrow_mut();
                c.slots_step = 0;
                c.slot_source = None;
                c.slot_action = None;
                c.slot_target = None;
                c.slot_chosen_mode = None;
                ui.set_slots_step(0);
                ui.set_slot_action_popover_visible(false);
                ui.set_slot_popover_visible(false);
                canvas_logic::sync_slot_roles_on_canvas(&c, &ui);
                ui.set_status_text("Slots selection cleared".into());
            }
        });
    }
    {
        let ui_w = main_window.as_weak();
        let c_rc = Rc::clone(&controller);
        main_window.on_slot_element_clicked(move |mx, my| {
            if let Some(ui) = ui_w.upgrade() {
                let els = ui.get_canvas_elements();
                let Some(nid) = find_element_at(&els, mx as f32, my as f32) else {
                    return;
                };
                ui.invoke_node_selected(nid);
                let mut c = c_rc.borrow_mut();
                if c.slots_step == 0 || c.slots_step == 1 {
                    c.slot_source = Some(nid as usize);
                    c.slots_step = 1;
                    ui.set_slots_step(1);
                    let etype = c
                        .doc
                        .find_node(nid as usize)
                        .map(|n| n.element_type.clone())
                        .unwrap_or_else(|| "Button".to_string());
                    let actions = canvas_logic::available_callbacks_for_widget(&etype);
                    let model: Vec<slint::SharedString> = actions.into_iter().map(Into::into).collect();
                    ui.set_slot_available_actions(slint::ModelRc::new(slint::VecModel::from(model)));
                    ui.set_slot_popover_x(mx as f32);
                    ui.set_slot_popover_y(my as f32);
                    ui.set_slot_action_popover_visible(true);
                    ui.set_slot_popover_visible(false);
                    canvas_logic::sync_slot_roles_on_canvas(&c, &ui);
                } else if c.slots_step == 2 {
                    c.slot_target = Some(nid as usize);
                    let modes: Vec<slint::SharedString> = c
                        .doc
                        .find_node(nid as usize)
                        .and_then(|n| n.element_id.as_ref())
                        .and_then(|eid| c.object_modes.get(eid))
                        .map(|v| v.iter().cloned().map(Into::into).collect())
                        .unwrap_or_else(|| vec!["Default".into()]);
                    ui.set_slot_target_modes(slint::ModelRc::new(slint::VecModel::from(modes)));
                    ui.set_slot_popover_x(mx as f32);
                    ui.set_slot_popover_y(my as f32);
                    ui.set_slot_action_popover_visible(false);
                    ui.set_slot_popover_visible(true);
                    canvas_logic::sync_slot_roles_on_canvas(&c, &ui);
                }
            }
        });
    }
    {
        let ui_w = main_window.as_weak();
        let c_rc = Rc::clone(&controller);
        main_window.on_slot_action_picked(move |act| {
            if let Some(ui) = ui_w.upgrade() {
                let mut c = c_rc.borrow_mut();
                c.slot_action = Some(act.to_string());
                c.slots_step = 2;
                ui.set_slots_step(2);
                ui.set_slot_action_popover_visible(false);
                ui.set_status_text("Step 2: Ctrl+Click target element on canvas".into());
            }
        });
    }
    {
        let ui_w = main_window.as_weak();
        let c_rc = Rc::clone(&controller);
        let rt = Rc::clone(&rt_handle);
        main_window.on_slot_mode_picked(move |mname| {
            if let Some(ui) = ui_w.upgrade() {
                let mut c = c_rc.borrow_mut();
                c.slot_chosen_mode = Some(mname.to_string());
                canvas_logic::commit_slot_connections(&mut c, &ui, &rt.cmd_tx);
            }
        });
    }
    {
        let ui_w = main_window.as_weak();
        main_window.on_open_menubar_builder(move || {
            if let Some(ui) = ui_w.upgrade() {
                let menus = serializer::parse_menubar_from_source(ui.get_source_code().as_str());
                for m in &menus {
                    tracing::debug!("Menu {}: {}", m.id, m.shortcut);
                }
                ui.set_show_menubar_builder(true);
            }
        });
    }
    {
        let ui_w = main_window.as_weak();
        let c_rc = Rc::clone(&controller);
        main_window.on_canvas_double_clicked(move |_mx, _my| {
            if let Some(ui) = ui_w.upgrade() {
                let c = c_rc.borrow();
                if let Some(nid) = c.selected_node_id {
                    if let Some(node) = c.doc.find_node(nid) {
                        if let Some(prop) = app_state::editable_text_property(&node.element_type) {
                            ui.set_inline_edit_node_id(nid as i32);
                            ui.set_inline_edit_text(prop.into());
                            ui.set_inline_edit_active(true);
                        }
                    }
                }
            }
        });
    }
    {
        let ui_w = main_window.as_weak();
        let c_rc = Rc::clone(&controller);
        let rt = Rc::clone(&rt_handle);
        main_window.on_inline_edit_committed(move |nid, text| {
            if let Some(ui) = ui_w.upgrade() {
                let mut c = c_rc.borrow_mut();
                if let Some(node) = c.doc.find_node(nid as usize) {
                    if let Some(prop) = app_state::editable_text_property(&node.element_type) {
                        let quoted = format!("\"{}\"", text.as_str().replace('"', "\\\""));
                        let after = serializer::set_property(&c.doc, nid as usize, prop, &quoted);
                        c.doc = parser::parse_document(&after);
                        c.sync_ui(&ui, &rt.cmd_tx);
                    }
                }
                ui.set_inline_edit_active(false);
            }
        });
    }
    {
        let ui_w = main_window.as_weak();
        let c_rc = Rc::clone(&controller);
        let rt = Rc::clone(&rt_handle);
        main_window.on_add_object_mode(move |mname| {
            if let Some(ui) = ui_w.upgrade() {
                let mut c = c_rc.borrow_mut();
                let Some(nid) = c.selected_node_id else {
                    ui.set_status_text("Select a widget first to add a mode".into());
                    return;
                };
                let eid = if let Some(id) =
                    c.doc.find_node(nid).and_then(|n| n.element_id.clone())
                {
                    id
                } else {
                    let node = c.doc.find_node(nid).cloned().unwrap();
                    let generated =
                        serializer::next_unique_element_id(&c.doc, &node.element_type);
                    let before = c.doc.source.clone();
                    let after = serializer::rename_element_id(&c.doc, nid, &generated);
                    let next_src = c.undo_stack.push_and_execute(
                        Box::new(SourceEditCommand {
                            description: format!("Set element-id for {}", node.element_type),
                            before: before.clone(),
                            after,
                        }),
                        &before,
                    );
                    c.doc = parser::parse_document(&next_src);
                    generated
                };
                c.object_modes = serializer::parse_object_modes_from_source(&c.doc.source);
                let eid2 = c
                    .doc
                    .find_node(nid)
                    .and_then(|n| n.element_id.clone())
                    .unwrap_or(eid);
                let mode_idx = c.object_modes.get(&eid2).map(|v| v.len()).unwrap_or(1);
                let after =
                    serializer::add_object_mode(&c.doc, &eid2, mname.as_str(), mode_idx);
                c.doc = parser::parse_document(&after);
                c.object_modes = serializer::parse_object_modes_from_source(&c.doc.source);
                if let Some(modes) = c.object_modes.get(&eid2) {
                    c.active_mode = modes.last().cloned().unwrap_or_default();
                }
                c.sync_ui(&ui, &rt.cmd_tx);
                ui.set_status_text(format!("Added mode '{mname}'").into());
            }
        });
    }
    {
        let ui_w = main_window.as_weak();
        let c_rc = Rc::clone(&controller);
        let rt = Rc::clone(&rt_handle);
        main_window.on_delete_object_mode(move |mname| {
            if let Some(ui) = ui_w.upgrade() {
                let mut c = c_rc.borrow_mut();
                let was_active = mname == c.active_mode;
                if let Some((eid, mode_idx)) =
                    canvas_logic::selected_mode_index_by_name(&c, mname.as_str())
                {
                    let after =
                        serializer::delete_object_mode(ui.get_source_code().as_str(), &eid, mode_idx);
                    c.doc = parser::parse_document(&after);
                    if was_active {
                        c.active_mode = "Default".to_string();
                    }
                    c.sync_ui(&ui, &rt.cmd_tx);
                }
            }
        });
    }
    {
        let ui_w = main_window.as_weak();
        let c_rc = Rc::clone(&controller);
        let rt = Rc::clone(&rt_handle);
        main_window.on_object_mode_selected(move |mname| {
            if let Some(ui) = ui_w.upgrade() {
                let mut c = c_rc.borrow_mut();
                c.active_mode = mname.to_string();
                c.sync_ui(&ui, &rt.cmd_tx);
            }
        });
    }
    {
        let ui_w = main_window.as_weak();
        let c_rc = Rc::clone(&controller);
        let rt = Rc::clone(&rt_handle);
        main_window.on_add_touch_area(move || {
            if let Some(ui) = ui_w.upgrade() {
                let mut c = c_rc.borrow_mut();
                let Some(nid) = c.selected_node_id else {
                    ui.set_status_text("Select a widget first to add a TouchArea".into());
                    return;
                };
                let Some(node) = c.doc.find_node(nid).cloned() else {
                    return;
                };
                if node.element_type == "TouchArea" {
                    ui.set_status_text("Selected widget is already a TouchArea".into());
                    return;
                }
                if node.children.iter().any(|ch| ch.element_type == "TouchArea") {
                    ui.set_status_text("Widget already has a TouchArea".into());
                    return;
                }
                let touch_id = serializer::next_unique_element_id(&c.doc, "TouchArea");
                let touch_snippet = format!("{touch_id} := TouchArea {{ x: 0px; y: 0px; width: parent.width; height: parent.height; }}");
                let before = c.doc.source.clone();
                let is_container = matches!(
                    node.element_type.as_str(),
                    "Window"
                        | "Rectangle"
                        | "Clip"
                        | "FocusScope"
                        | "VerticalBox"
                        | "HorizontalBox"
                        | "GridBox"
                        | "VerticalLayout"
                        | "HorizontalLayout"
                        | "GridLayout"
                        | "ScrollView"
                        | "GroupBox"
                );
                let after = if is_container {
                    serializer::insert_child(&c.doc, nid, &touch_snippet)
                } else {
                    let widget_src = &before[node.span.start..node.span.end];
                    let wrapped = format!("Rectangle {{\n{widget_src}\n{touch_snippet}\n}}");
                    let mut raw = String::with_capacity(before.len() + touch_snippet.len() + 24);
                    raw.push_str(&before[..node.span.start]);
                    raw.push_str(&wrapped);
                    raw.push_str(&before[node.span.end..]);
                    serializer::format_slint_source(&raw)
                };
                let next_src = c.undo_stack.push_and_execute(
                    Box::new(SourceEditCommand {
                        description: format!("Add TouchArea to {}", node.element_type),
                        before: before.clone(),
                        after,
                    }),
                    &before,
                );
                c.doc = parser::parse_document(&next_src);
                c.sync_ui(&ui, &rt.cmd_tx);
                ui.set_status_text(format!("Added TouchArea '{touch_id}'").into());
            }
        });
    }
    {
        let ui_w = main_window.as_weak();
        let c_rc = Rc::clone(&controller);
        let rt = Rc::clone(&rt_handle);
        main_window.on_canvas_element_moved(move |nid, dx, dy, mx, my| {
            if let Some(ui) = ui_w.upgrade() {
                let mut c = c_rc.borrow_mut();
                let els = ui.get_canvas_elements();
                let _ = canvas_logic::compute_layout_drop(&els, nid, mx as f32, my as f32);
                let _ = canvas_logic::find_container_at_excluding(&els, mx as f32, my as f32, nid);
                let _ = canvas_logic::find_container_at(&els, mx as f32, my as f32);
                if let Some(root) = &c.doc.root {
                    let _ = app_state::is_child_of_layout(root, nid as usize);
                    let _ = app_state::find_parent_node_id(root, nid as usize);
                }
                let _ = app_state::ensure_parent_layout_stretch(&c.doc, nid as usize);
                let after = serializer::set_property(&c.doc, nid as usize, "x", &format!("{}px", dx as i32));
                let after2 = serializer::set_property(&parser::parse_document(&after), nid as usize, "y", &format!("{}px", dy as i32));
                c.doc = parser::parse_document(&after2);
                c.sync_ui(&ui, &rt.cmd_tx);
            }
        });
    }
    {
        let ui_w = main_window.as_weak();
        let c_rc = Rc::clone(&controller);
        let rt = Rc::clone(&rt_handle);
        main_window.on_menubar_apply(move || {
            if let Some(ui) = ui_w.upgrade() {
                let mut c = c_rc.borrow_mut();
                let menus = serializer::parse_menubar_from_source(ui.get_source_code().as_str());
                let after = serializer::upsert_menubar(&c.doc, &menus);
                c.doc = parser::parse_document(&after);
                c.sync_ui(&ui, &rt.cmd_tx);
                ui.set_show_menubar_builder(false);
            }
        });
    }
    {
        let ui_w = main_window.as_weak();
        main_window.on_action_zoom_in(move || {
            if let Some(ui) = ui_w.upgrade() {
                let next = (ui.get_zoom_percent() + 10).min(400);
                ui.set_zoom_percent(next);
            }
        });
    }
    {
        let ui_w = main_window.as_weak();
        main_window.on_action_zoom_out(move || {
            if let Some(ui) = ui_w.upgrade() {
                let next = (ui.get_zoom_percent() - 10).max(25);
                ui.set_zoom_percent(next);
            }
        });
    }
    {
        let ui_w = main_window.as_weak();
        main_window.on_action_zoom_reset(move || {
            if let Some(ui) = ui_w.upgrade() {
                ui.set_zoom_percent(100);
            }
        });
    }
    {
        let ui_w = main_window.as_weak();
        main_window.on_canvas_hover_moved(move |mx, my| {
            if let Some(ui) = ui_w.upgrade() {
                ui.set_cursor_x(mx);
                ui.set_cursor_y(my);
                let els = ui.get_canvas_elements();
                let hovered = find_element_at(&els, mx as f32, my as f32).unwrap_or(-1);
                ui.set_canvas_hovered_node_id(hovered);
            }
        });
    }
    {
        let ui_w = main_window.as_weak();
        let c_rc = Rc::clone(&controller);
        let rt = Rc::clone(&rt_handle);
        main_window.on_canvas_viewport_resized(move |w, h| {
            if let Some(ui) = ui_w.upgrade() {
                let mut c = c_rc.borrow_mut();
                c.vp_width = w.max(160) as u32;
                c.vp_height = h.max(120) as u32;
                c.sync_ui(&ui, &rt.cmd_tx);
            }
        });
    }
    {
        let ui_w = main_window.as_weak();
        let c_rc = Rc::clone(&controller);
        let rt = Rc::clone(&rt_handle);
        main_window.on_canvas_element_resized(move |nid, x, y, w, h| {
            if let Some(ui) = ui_w.upgrade() {
                let mut c = c_rc.borrow_mut();
                let mut src = serializer::set_property(&c.doc, nid as usize, "x", &format!("{}px", x as i32));
                src = serializer::set_property(&parser::parse_document(&src), nid as usize, "y", &format!("{}px", y as i32));
                src = serializer::set_property(&parser::parse_document(&src), nid as usize, "width", &format!("{}px", w as i32));
                src = serializer::set_property(&parser::parse_document(&src), nid as usize, "height", &format!("{}px", h as i32));
                c.doc = parser::parse_document(&src);
                c.sync_ui(&ui, &rt.cmd_tx);
            }
        });
    }
    {
        let ui_w = main_window.as_weak();
        let c_rc = Rc::clone(&controller);
        let rt = Rc::clone(&rt_handle);
        main_window.on_node_toggle_expand(move |nid| {
            if let Some(ui) = ui_w.upgrade() {
                let mut c = c_rc.borrow_mut();
                let id = nid as usize;
                if !c.collapsed_nodes.remove(&id) {
                    c.collapsed_nodes.insert(id);
                }
                c.sync_ui(&ui, &rt.cmd_tx);
            }
        });
    }
    {
        let ui_w = main_window.as_weak();
        let c_rc = Rc::clone(&controller);
        let rt = Rc::clone(&rt_handle);
        main_window.on_system_theme_changed(move |dark| {
            if let Some(ui) = ui_w.upgrade() {
                ui.set_palette_dark_mode(dark);
                c_rc.borrow_mut().sync_ui(&ui, &rt.cmd_tx);
                ui.set_status_text(
                    if dark {
                        "System theme: dark".into()
                    } else {
                        "System theme: light".into()
                    },
                );
            }
        });
    }
    {
        let ui_w = main_window.as_weak();
        let orig_file_path = launch.file_path.clone();
        main_window.on_action_preview(move || {
            if let Some(ui) = ui_w.upgrade() {
                let source = ui.get_source_code().to_string();
                let style = ui.get_preview_theme().to_string();
                let dark = if ui.get_palette_dark_mode() { "dark" } else { "light" };
                let tmp_path = std::env::temp_dir().join(".slint-designer-live-preview.slint");
                let pal_path = std::env::temp_dir().join(".slint-designer-live-palette.json");
                let pal_roles = ui.get_palette_roles();
                let mut pal_vec: Vec<(String, [u8; 3])> = Vec::new();
                for i in 0..slint::Model::row_count(&pal_roles) {
                    if let Some(r) = slint::Model::row_data(&pal_roles, i) {
                        let c = r.active_color;
                        pal_vec.push((r.role.to_string(), [c.red(), c.green(), c.blue()]));
                    }
                }
                let _ = serde_json::to_string(&pal_vec)
                    .ok()
                    .and_then(|j| std::fs::write(&pal_path, j).ok());
                if std::fs::write(&tmp_path, &source).is_ok() {
                    if let Ok(exe) = std::env::current_exe() {
                        let _ = std::process::Command::new(exe)
                            .arg("--run-preview")
                            .arg(&tmp_path)
                            .arg(&style)
                            .arg(dark)
                            .arg(&pal_path)
                            .arg(&orig_file_path)
                            .spawn();
                        ui.set_status_text("Launched live preview window".into());
                    }
                }
            }
        });
    }
    {
        let ui_w = main_window.as_weak();
        main_window.on_action_splash_screen(move || {
            if let Some(ui) = ui_w.upgrade() {
                ui.set_status_text("Use File -> Splash Screen to switch projects".into());
            }
        });
    }
    {
        let ui_w = main_window.as_weak();
        main_window.on_menu_action(move |act| {
            if let Some(ui) = ui_w.upgrade() {
                ui.set_status_text(format!("Menu: {}", act).into());
            }
        });
    }
    {
        let ui_w = main_window.as_weak();
        main_window.on_asset_selected(move |rel_path| {
            if let Some(ui) = ui_w.upgrade() {
                ui.set_status_text(format!("Selected asset: {}", rel_path).into());
            }
        });
    }
    {
        let ui_w = main_window.as_weak();
        let spawner = Rc::clone(&spawn_floating);
        main_window.on_undock_panel(move |panel_id| {
            if let Some(ui) = ui_w.upgrade() {
                clear_panel_from_slots(&ui, panel_id.as_str());
                spawner(panel_id.to_string());
                ui.set_status_text(format!("Undocked {}", panel_id).into());
            }
        });
    }
    let ui_weak = main_window.as_weak();
    let c_close = Rc::clone(&controller);
    let rt_close = Rc::clone(&rt_handle);
    let proj_dir = launch.project_dir.clone();
    main_window.window().on_close_requested(move || {
        if let Some(ui) = ui_weak.upgrade() {
            let mut settings = launch.settings.clone();
            settings.left_groups = collect_saved_dock_groups(&ui.get_left_groups());
            settings.right_groups = collect_saved_dock_groups(&ui.get_right_groups());
            settings.top_groups = collect_saved_dock_groups(&ui.get_top_groups());
            settings.bottom_groups = collect_saved_dock_groups(&ui.get_bottom_groups());
            let pal_roles = ui.get_palette_roles();
            let mut saved_roles: Vec<SavedPaletteRole> = Vec::with_capacity(slint::Model::row_count(&pal_roles));
            for i in 0..slint::Model::row_count(&pal_roles) {
                if let Some(r) = slint::Model::row_data(&pal_roles, i) {
                    let ac = r.active_color;
                    let ic = r.inactive_color;
                    let dc = r.disabled_color;
                    saved_roles.push(SavedPaletteRole {
                        role: r.role.to_string(),
                        active_color: [ac.red(), ac.green(), ac.blue()],
                        inactive_color: [ic.red(), ic.green(), ic.blue()],
                        disabled_color: [dc.red(), dc.green(), dc.blue()],
                    });
                }
            }
            settings.palette_roles = saved_roles;
            settings.palette_dark_mode = ui.get_palette_dark_mode();
            let _ = settings.save_for_project(Some(&proj_dir));
        }
        let _ = rt_close.cmd_tx.send(WorkerCommand::Shutdown);
        let _ = c_close.borrow();
        slint::CloseRequestResponse::HideWindow
    });
    main_window.run().expect("MainWindow run failed");
}
