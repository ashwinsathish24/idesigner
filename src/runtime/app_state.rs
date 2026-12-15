use crate::ast::model::{ComponentNode, PropertyBinding, SlintDocument};
use crate::ast::{parser, serializer};
use crate::canvas_logic::{
    collect_active_mode_values, sync_object_modes_ui, sync_slot_connections_ui,
};
use crate::catalog;
use crate::commands::{SourceEditCommand, UndoStack};
use crate::property_sync::build_property_rows;
use crate::runtime::WorkerCommand;
use crate::{CanvasElement, MainWindow, TreeNodeItem, WidgetEntry};
use slint::{ModelRc, VecModel};
pub struct AppController {
    pub doc: SlintDocument,
    pub undo_stack: UndoStack,
    pub selected_node_id: Option<usize>,
    pub vp_width: u32,
    pub vp_height: u32,
    pub object_modes: std::collections::HashMap<String, Vec<String>>,
    pub active_mode: String,
    pub slots_step: i32,
    pub slot_source: Option<usize>,
    pub slot_action: Option<String>,
    pub slot_target: Option<usize>,
    pub slot_chosen_mode: Option<String>,
    pub collapsed_nodes: std::collections::HashSet<usize>,
    pub file_path: std::path::PathBuf,
}
impl AppController {
    pub fn new(source: &str) -> Self {
        let doc = parser::parse_document(source);
        let selected_node_id = doc.root.as_ref().map(|r| r.node_id);
        let object_modes = serializer::parse_object_modes_from_source(source);
        Self {
            doc,
            undo_stack: UndoStack::new(),
            selected_node_id,
            vp_width: 480,
            vp_height: 360,
            object_modes,
            active_mode: "Default".into(),
            slots_step: 0,
            slot_source: None,
            slot_action: None,
            slot_target: None,
            slot_chosen_mode: None,
            collapsed_nodes: std::collections::HashSet::new(),
            file_path: std::path::PathBuf::from("untitled.slint"),
        }
    }
    pub fn sync_viewport_from_doc(&mut self, ui: &MainWindow) {
        if let Some(root) = &self.doc.root {
            let w = parse_px(&root.properties, "width")
                .or_else(|| parse_px(&root.properties, "min-width"))
                .map(|v| (v.round() as u32).clamp(160, 2560));
            let h = parse_px(&root.properties, "height")
                .or_else(|| parse_px(&root.properties, "min-height"))
                .map(|v| (v.round() as u32).clamp(120, 2560));
            if let Some(w) = w {
                self.vp_width = w;
                ui.set_preview_width(w as f32);
            }
            if let Some(h) = h {
                self.vp_height = h;
                ui.set_preview_height(h as f32);
            }
        }
    }
    pub fn sync_ui(&mut self, ui: &MainWindow, cmd_tx: &flume::Sender<WorkerCommand>) {
        self.object_modes = serializer::parse_object_modes_from_source(&self.doc.source);
        self.sync_viewport_from_doc(ui);
        ui.set_source_code(self.doc.source.clone().into());
        ui.set_can_undo(self.undo_stack.can_undo());
        ui.set_can_redo(self.undo_stack.can_redo());
        let mut tree_items = Vec::new();
        if let Some(root) = &self.doc.root {
            collect_tree_items(root, 0, self.selected_node_id, &self.collapsed_nodes, &mut tree_items);
        }
        ui.set_inspector_nodes(ModelRc::new(VecModel::from(tree_items)));
        let mut canvas_els = Vec::new();
        if let Some(root) = &self.doc.root {
            let win_title = root
                .properties
                .iter()
                .find(|p| p.name == "title")
                .map(|p| p.value.trim_matches('"').to_string())
                .unwrap_or_else(|| "My Slint App".into());
            let custom_tb = root
                .properties
                .iter()
                .find(|p| p.name == "custom-titlebar" || p.name == "no-frame")
                .map(|p| p.value == "true")
                .unwrap_or(false);
            ui.set_canvas_window_title(win_title.into());
            ui.set_canvas_custom_titlebar(custom_tb);
            for child in &root.children {
                collect_canvas_elements(
                    child,
                    0,
                    self.selected_node_id,
                    0.0,
                    0.0,
                    self.vp_width as f32,
                    self.vp_height as f32,
                    &mut canvas_els,
                );
            }
        }
        let prev_els = ui.get_canvas_elements();
        for new_el in &mut canvas_els {
            for i in 0..slint::Model::row_count(&prev_els) {
                if let Some(old_el) = slint::Model::row_data(&prev_els, i) {
                    if old_el.node_id == new_el.node_id && old_el.width > 0.0 && old_el.height > 0.0 {
                        new_el.x = old_el.x;
                        new_el.y = old_el.y;
                        new_el.width = old_el.width;
                        new_el.height = old_el.height;
                        break;
                    }
                }
            }
        }
        ui.set_canvas_elements(ModelRc::new(VecModel::from(canvas_els)));
        let palette_roles = ui.get_palette_roles();
        let mut palette_colors = Vec::new();
        for i in 0..slint::Model::row_count(&palette_roles) {
            if let Some(r) = slint::Model::row_data(&palette_roles, i) {
                let c = r.active_color;
                palette_colors.push((r.role.to_string(), [c.red(), c.green(), c.blue()]));
            }
        }
        let prop_rows = build_property_rows(
            &self.doc,
            self.selected_node_id,
            &self.active_mode,
            &self.object_modes,
            &palette_colors,
        );
        ui.set_property_rows(ModelRc::new(VecModel::from(prop_rows)));
        sync_object_modes_ui(self, ui);
        sync_slot_connections_ui(self, ui);
        ui.set_selected_node_id(self.selected_node_id.map(|id| id as i32).unwrap_or(-1));
        let _ = cmd_tx.send(WorkerCommand::CompileSource {
            source: self.doc.source.clone(),
            style: ui.get_preview_theme().to_string(),
            dark_mode: ui.get_palette_dark_mode(),
            vp_width: self.vp_width,
            vp_height: self.vp_height,
            zoom_percent: ui.get_zoom_percent(),
            mode_values: collect_active_mode_values(self),
            palette_colors,
            file_path: self.file_path.clone(),
        });
    }
}
pub fn collect_tree_items(
    node: &ComponentNode,
    depth: i32,
    selected_id: Option<usize>,
    collapsed: &std::collections::HashSet<usize>,
    out: &mut Vec<TreeNodeItem>,
) {
    let has_children = !node.children.is_empty();
    let expanded = !collapsed.contains(&node.node_id);
    out.push(TreeNodeItem {
        node_id: node.node_id as i32,
        depth,
        element_id: node.element_id.clone().unwrap_or_default().into(),
        element_type: node.element_type.clone().into(),
        selected: Some(node.node_id) == selected_id,
        has_children,
        expanded,
    });
    if expanded {
        for child in &node.children {
            collect_tree_items(child, depth + 1, selected_id, collapsed, out);
        }
    }
}
pub fn collect_canvas_elements(
    node: &ComponentNode,
    depth: i32,
    selected_id: Option<usize>,
    _parent_x: f32,
    _parent_y: f32,
    _parent_w: f32,
    _parent_h: f32,
    out: &mut Vec<CanvasElement>,
) {
    let is_layout = is_layout_type(&node.element_type);
    let is_container = is_container_node(&node.element_type, node.element_id.as_deref());
    let label = node
        .properties
        .iter()
        .find(|p| p.name == "text" || p.name == "title" || p.name == "placeholder-text")
        .map(|p| p.value.trim_matches('"').to_string())
        .unwrap_or_default();
    out.push(CanvasElement {
        node_id: node.node_id as i32,
        depth,
        element_type: node.element_type.clone().into(),
        label: label.into(),
        is_layout,
        is_container,
        selected: Some(node.node_id) == selected_id,
        slot_role: 0,
        x: 0.0,
        y: 0.0,
        width: 0.0,
        height: 0.0,
    });
    for child in node.children.iter() {
        collect_canvas_elements(
            child,
            depth + 1,
            selected_id,
            0.0,
            0.0,
            0.0,
            0.0,
            out,
        );
    }
}
pub fn build_widget_entries(widgets: &[catalog::WidgetMetadata], query: &str) -> ModelRc<WidgetEntry> {
    let q = query.trim().to_lowercase();
    let mut entries: Vec<WidgetEntry> = Vec::new();
    let mut last_cat: Option<catalog::WidgetCategory> = None;
    for w in widgets {
        if !q.is_empty() && !w.name.to_lowercase().contains(&q) {
            continue;
        }
        if last_cat != Some(w.category) {
            last_cat = Some(w.category);
            entries.push(WidgetEntry {
                name: "".into(),
                category: w.category.label().to_uppercase().into(),
                icon_tag: "".into(),
                is_header: true,
            });
        }
        entries.push(WidgetEntry {
            name: w.name.into(),
            category: w.category.label().into(),
            icon_tag: w.icon_tag.into(),
            is_header: false,
        });
    }
    ModelRc::new(VecModel::from(entries))
}
pub fn insert_widget_into_doc(
    c: &mut AppController,
    ui: &MainWindow,
    cmd_tx: &flume::Sender<WorkerCommand>,
    meta: &catalog::WidgetMetadata,
    pid: usize,
    insert_idx: Option<usize>,
    (lx, ly): (i32, i32),
) {
    let is_layout_parent = c
        .doc
        .find_node(pid)
        .map(|n| is_layout_type(&n.element_type))
        .unwrap_or(false);
    let new_id = serializer::next_unique_element_id(&c.doc, meta.name);
    let raw_snippet = if is_layout_parent {
        meta.default_snippet.to_string()
    } else {
        inject_xy_into_snippet(meta.default_snippet, lx, ly)
    };
    let snippet = format!("{new_id} := {raw_snippet}");
    let before = c.doc.source.clone();
    let mut after = if let Some(idx) = insert_idx {
        serializer::insert_child_at(&c.doc, pid, idx, &snippet)
    } else {
        serializer::insert_child(&c.doc, pid, &snippet)
    };
    if meta.import_source == Some("std-widgets.slint") {
        after = serializer::ensure_std_widget_import(&after, meta.name);
    }
    if meta.name == "Spacer" {
        let next_doc = parser::parse_document(&after);
        if let Some(pnode) = next_doc.find_node(pid) {
            if is_layout_type(&pnode.element_type)
                && pnode.properties.iter().any(|p| p.name == "alignment" && p.value.trim() != "stretch")
            {
                after = serializer::set_property(&next_doc, pid, "alignment", "stretch");
            }
        }
    }
    if is_layout_parent && is_layout_type(meta.name) {
        let next_doc = parser::parse_document(&after);
        if let Some(pnode) = next_doc.find_node(pid) {
            let mut next_src = after.clone();
            for child in &pnode.children {
                let cid = child.node_id;
                let d = parser::parse_document(&next_src);
                next_src = serializer::set_property(&d, cid, "horizontal-stretch", "1");
                let d2 = parser::parse_document(&next_src);
                next_src = serializer::set_property(&d2, cid, "vertical-stretch", "1");
            }
            after = next_src;
        }
    }
    let cmd = Box::new(SourceEditCommand {
        description: format!("Add {}", meta.name),
        before,
        after,
    });
    let src_snap = c.doc.source.clone();
    let next_src = c.undo_stack.push_and_execute(cmd, &src_snap);
    c.doc = parser::parse_document(&next_src);
    c.collapsed_nodes.remove(&pid);
    c.sync_ui(ui, cmd_tx);
    ui.set_status_text(
        if is_layout_parent {
            format!("Added {} into layout", meta.name)
        } else {
            format!("Placed {} at ({lx}px, {ly}px)", meta.name)
        }
        .into(),
    );
}
pub fn is_layout_type(ty: &str) -> bool {
    matches!(
        ty,
        "VerticalBox" | "HorizontalBox" | "GridBox" | "VerticalLayout" | "HorizontalLayout" | "GridLayout"
    )
}
pub fn is_container_node(ty: &str, id: Option<&str>) -> bool {
    if catalog::properties::is_spacer_node(ty, id) {
        return false;
    }
    is_layout_type(ty)
        || matches!(
            ty,
            "Rectangle"
                | "GroupBox"
                | "ScrollView"
                | "Flickable"
                | "Window"
                | "AppWindow"
                | "Dialog"
                | "PopupWindow"
                | "TouchArea"
                | "FocusScope"
                | "TabWidget"
        )
}
pub fn parse_px(props: &[PropertyBinding], name: &str) -> Option<f32> {
    props
        .iter()
        .find(|p| p.name == name)
        .and_then(|p| p.value.trim().trim_end_matches("px").parse::<f32>().ok())
}
pub fn inject_xy_into_snippet(snippet: &str, x: i32, y: i32) -> String {
    if let Some(pos) = snippet.find('{') {
        let (head, tail) = snippet.split_at(pos + 1);
        format!("{head} x: {x}px; y: {y}px;{tail}")
    } else {
        snippet.to_string()
    }
}
pub fn editable_text_property(element_type: &str) -> Option<&'static str> {
    match element_type {
        "Text" | "Button" | "CheckBox" | "Switch" | "TextEdit" => Some("text"),
        "LineEdit" => Some("placeholder-text"),
        "GroupBox" | "Window" => Some("title"),
        _ => None,
    }
}
pub fn is_child_of_layout(node: &ComponentNode, target_id: usize) -> bool {
    let is_lay = is_layout_type(&node.element_type);
    for child in &node.children {
        if child.node_id == target_id && is_lay {
            return true;
        }
        if is_child_of_layout(child, target_id) {
            return true;
        }
    }
    false
}
pub fn find_parent_node_id(node: &ComponentNode, target_id: usize) -> Option<usize> {
    for child in &node.children {
        if child.node_id == target_id {
            return Some(node.node_id);
        }
        if let Some(found) = find_parent_node_id(child, target_id) {
            return Some(found);
        }
    }
    None
}
pub fn ensure_parent_layout_stretch(doc: &SlintDocument, child_id: usize) -> String {
    let Some(root) = &doc.root else {
        return doc.source.clone();
    };
    let Some(pid) = find_parent_node_id(root, child_id) else {
        return doc.source.clone();
    };
    if let Some(parent) = doc.find_node(pid) {
        if is_layout_type(&parent.element_type)
            && parent
                .properties
                .iter()
                .any(|p| p.name == "alignment" && p.value.trim() != "stretch")
        {
            return serializer::set_property(doc, pid, "alignment", "stretch");
        }
    }
    doc.source.clone()
}
