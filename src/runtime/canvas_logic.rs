use crate::app_state::AppController;
use crate::ast::model::ComponentNode;
use crate::ast::{parser, serializer};
use crate::commands::SourceEditCommand;
use crate::runtime::WorkerCommand;
use crate::{CanvasElement, MainWindow, SlotConnectionRow};
use slint::{Model, ModelRc, VecModel};
pub fn find_element_at(elements: &ModelRc<CanvasElement>, mx: f32, my: f32) -> Option<i32> {
    find_element_at_for_mode(elements, mx, my, true)
}

pub fn find_element_at_for_mode(
    elements: &ModelRc<CanvasElement>,
    mx: f32,
    my: f32,
    prefer_touch_area: bool,
) -> Option<i32> {
    let mut best: Option<(i32, i32, f32)> = None;
    for i in 0..elements.row_count() {
        if let Some(el) = elements.row_data(i) {
            if el.width <= 0.0 || el.height <= 0.0 {
                continue;
            }
            if !prefer_touch_area && el.element_type == "TouchArea" {
                continue;
            }
            if mx >= el.x && mx <= el.x + el.width && my >= el.y && my <= el.y + el.height {
                let area = el.width * el.height;
                let replace = match best {
                    None => true,
                    Some((_, bd, ba)) => el.depth > bd || (el.depth == bd && area <= ba),
                };
                if replace {
                    best = Some((el.node_id, el.depth, area));
                }
            }
        }
    }
    if best.is_none() && !prefer_touch_area {
        return find_element_at_for_mode(elements, mx, my, true);
    }
    best.map(|(id, _, _)| id)
}
pub fn compute_layout_drop(
    elements: &ModelRc<CanvasElement>,
    container_id: i32,
    mx: f32,
    my: f32,
) -> Option<(usize, f32, f32, f32, f32)> {
    let count = elements.row_count();
    let mut parent_idx = None;
    for i in 0..count {
        if let Some(el) = elements.row_data(i) {
            if el.node_id == container_id {
                parent_idx = Some((i, el));
                break;
            }
        }
    }
    let (pidx, parent) = parent_idx?;
    let is_vertical = matches!(
        parent.element_type.as_str(),
        "VerticalBox" | "VerticalLayout"
    );
    let is_horizontal = matches!(
        parent.element_type.as_str(),
        "HorizontalBox" | "HorizontalLayout"
    );
    if !is_vertical && !is_horizontal {
        return None;
    }
    let mut children = Vec::new();
    for i in (pidx + 1)..count {
        if let Some(el) = elements.row_data(i) {
            if el.depth <= parent.depth {
                break;
            }
            if el.depth == parent.depth + 1 {
                children.push(el);
            }
        }
    }
    if is_vertical {
        let mut insert_idx = children.len();
        for (idx, child) in children.iter().enumerate() {
            if my < child.y + child.height * 0.5 {
                insert_idx = idx;
                break;
            }
        }
        let line_y = if children.is_empty() {
            parent.y + 8.0
        } else if insert_idx == 0 {
            (children[0].y - 3.0).max(parent.y + 2.0)
        } else if insert_idx >= children.len() {
            let last = &children[children.len() - 1];
            (last.y + last.height + 2.0).min(parent.y + parent.height - 4.0)
        } else {
            let prev = &children[insert_idx - 1];
            let next = &children[insert_idx];
            (prev.y + prev.height + next.y) * 0.5 - 1.5
        };
        let lx = parent.x + 6.0;
        let lw = (parent.width - 12.0).max(20.0);
        Some((insert_idx, lx, line_y, lw, 3.0))
    } else {
        let mut insert_idx = children.len();
        for (idx, child) in children.iter().enumerate() {
            if mx < child.x + child.width * 0.5 {
                insert_idx = idx;
                break;
            }
        }
        let line_x = if children.is_empty() {
            parent.x + 8.0
        } else if insert_idx == 0 {
            (children[0].x - 3.0).max(parent.x + 2.0)
        } else if insert_idx >= children.len() {
            let last = &children[children.len() - 1];
            (last.x + last.width + 2.0).min(parent.x + parent.width - 4.0)
        } else {
            let prev = &children[insert_idx - 1];
            let next = &children[insert_idx];
            (prev.x + prev.width + next.x) * 0.5 - 1.5
        };
        let ly = parent.y + 6.0;
        let lh = (parent.height - 12.0).max(20.0);
        Some((insert_idx, line_x, ly, 3.0, lh))
    }
}
pub fn find_container_for_drop(
    elements: &ModelRc<CanvasElement>,
    mx: f32,
    my: f32,
    exclude_node_id: Option<i32>,
) -> Option<i32> {
    let count = elements.row_count();
    let mut eligible: Vec<CanvasElement> = Vec::with_capacity(count);
    let mut skip_depth: Option<i32> = None;
    for i in 0..count {
        if let Some(el) = elements.row_data(i) {
            if let Some(sd) = skip_depth {
                if el.depth > sd {
                    continue;
                } else {
                    skip_depth = None;
                }
            }
            if exclude_node_id == Some(el.node_id) {
                skip_depth = Some(el.depth);
                continue;
            }
            eligible.push(el);
        }
    }
    const EDGE_THRESHOLD: f32 = 14.0;
    let mut edge_layout: Option<(i32, i32, f32)> = None;
    for (idx, el) in eligible.iter().enumerate() {
        let is_h = matches!(el.element_type.as_str(), "HorizontalBox" | "HorizontalLayout");
        let is_v = matches!(el.element_type.as_str(), "VerticalBox" | "VerticalLayout");
        if (!is_h && !is_v)
            || mx < el.x
            || mx > el.x + el.width
            || my < el.y
            || my > el.y + el.height
        {
            continue;
        }
        for child in eligible.iter().skip(idx + 1) {
            if child.depth <= el.depth {
                break;
            }
            if child.depth != el.depth + 1 {
                continue;
            }
            let dist = if is_h && my >= child.y && my <= child.y + child.height {
                Some((mx - child.x).abs().min((mx - (child.x + child.width)).abs()))
            } else if is_v && mx >= child.x && mx <= child.x + child.width {
                Some((my - child.y).abs().min((my - (child.y + child.height)).abs()))
            } else {
                None
            };
            if let Some(d) = dist {
                if d <= EDGE_THRESHOLD
                    && edge_layout.map_or(true, |(_, bd, best_d)| d < best_d - 0.5 || ((d - best_d).abs() <= 0.5 && el.depth >= bd))
                {
                    edge_layout = Some((el.node_id, el.depth, d));
                }
            }
        }
    }
    if let Some((id, _, _)) = edge_layout {
        return Some(id);
    }
    let mut best: Option<(i32, i32)> = None;
    for el in &eligible {
        if el.is_container
            && mx >= el.x
            && mx <= el.x + el.width
            && my >= el.y
            && my <= el.y + el.height
        {
            if best.map_or(true, |(_, d)| el.depth >= d) {
                best = Some((el.node_id, el.depth));
            }
        }
    }
    best.map(|(id, _)| id)
}
pub fn find_container_at_excluding(
    elements: &ModelRc<CanvasElement>,
    mx: f32,
    my: f32,
    exclude_node_id: i32,
) -> Option<i32> {
    find_container_for_drop(elements, mx, my, Some(exclude_node_id))
}
pub fn find_container_at(elements: &ModelRc<CanvasElement>, mx: f32, my: f32) -> Option<i32> {
    find_container_for_drop(elements, mx, my, None)
}
pub fn collect_active_mode_values(c: &AppController) -> Vec<(String, i32)> {
    let mut out = Vec::new();
    if c.active_mode == "Default" {
        return out;
    }
    if let Some(sel_id) = c.selected_node_id {
        if let Some(eid) = c.doc.find_node(sel_id).and_then(|n| n.element_id.as_ref()) {
            if let Some(idx) = c
                .object_modes
                .get(eid)
                .and_then(|v| v.iter().position(|m| m == &c.active_mode))
            {
                out.push((format!("{eid}_mode"), idx as i32));
            }
        }
    }
    out
}

pub fn selected_mode_index(c: &AppController) -> Option<(String, usize)> {
    let eid = c
        .selected_node_id
        .and_then(|id| c.doc.find_node(id))
        .and_then(|n| n.element_id.clone())?;
    let mode_idx = c
        .object_modes
        .get(&eid)
        .and_then(|v| v.iter().position(|m| m == &c.active_mode))?;
    Some((eid, mode_idx))
}

pub fn selected_mode_index_by_name(c: &AppController, mode_name: &str) -> Option<(String, usize)> {
    let eid = c
        .selected_node_id
        .and_then(|id| c.doc.find_node(id))
        .and_then(|n| n.element_id.clone())?;
    let mode_idx = c
        .object_modes
        .get(&eid)
        .and_then(|v| v.iter().position(|m| m == mode_name))?;
    Some((eid, mode_idx))
}
pub fn sync_object_modes_ui(c: &AppController, ui: &MainWindow) {
    let modes: Vec<slint::SharedString> = c
        .selected_node_id
        .and_then(|id| c.doc.find_node(id))
        .and_then(|n| n.element_id.as_ref())
        .and_then(|eid| c.object_modes.get(eid))
        .map(|v| v.iter().map(|m| m.as_str().into()).collect())
        .unwrap_or_default();
    ui.set_object_modes(ModelRc::new(VecModel::from(modes)));
    ui.set_active_mode(c.active_mode.clone().into());
}
pub fn available_callbacks_for_widget(element_type: &str) -> Vec<String> {
    use std::sync::{Mutex, OnceLock};
    static CACHE: OnceLock<Mutex<std::collections::HashMap<String, Vec<String>>>> = OnceLock::new();
    let cache = CACHE.get_or_init(|| Mutex::new(std::collections::HashMap::new()));
    if let Ok(guard) = cache.lock() {
        if let Some(cached) = guard.get(element_type) {
            return cached.clone();
        }
    }
    let builtins: Vec<&str> = match element_type {
        "TouchArea" => vec!["clicked", "double-clicked", "moved", "pointer-event", "scroll-event"],
        "TextInput" => vec!["accepted", "edited", "cursor-position-changed"],
        "FocusScope" => vec!["key-pressed", "key-released"],
        "Flickable" => vec!["flicked"],
        _ => Vec::new(),
    };
    let mut result_cbs: Vec<String> = if !builtins.is_empty() {
        builtins.into_iter().map(String::from).collect()
    } else {
        let probe_src = format!(
            "export {{ {element_type} }} from \"std-widgets.slint\";"
        );
        let compiler = slint_interpreter::Compiler::default();
        if let Ok(rt) = tokio::runtime::Builder::new_current_thread().build() {
            let compiled = rt.block_on(
                compiler.build_from_source(probe_src, std::path::PathBuf::from("_probe.slint")),
            );
            compiled
                .component(element_type)
                .map(|c| c.callbacks().collect())
                .unwrap_or_default()
        } else {
            Vec::new()
        }
    };
    result_cbs.sort();
    result_cbs.dedup();
    if let Ok(mut guard) = cache.lock() {
        guard.insert(element_type.to_string(), result_cbs.clone());
    }
    result_cbs
}
pub fn sync_slot_connections_ui(c: &AppController, ui: &MainWindow) {
    let mut rows = Vec::new();
    let selected_eid = c
        .selected_node_id
        .and_then(|id| c.doc.find_node(id))
        .and_then(|n| n.element_id.clone());
    let is_root = c.selected_node_id == c.doc.root.as_ref().map(|r| r.node_id);
    fn emit_connection(
        after_root: &str,
        mode_pos: usize,
        object_modes: &std::collections::HashMap<String, Vec<String>>,
        filter_eid: Option<&str>,
        source_id: &str,
        action: &str,
        out: &mut Vec<SlotConnectionRow>,
    ) {
        let target_eid = after_root[..mode_pos].trim();
        let idx_str: String = after_root[mode_pos + "_mode =".len()..]
            .trim()
            .chars()
            .take_while(|ch| ch.is_ascii_digit())
            .collect();
        let Ok(idx) = idx_str.parse::<usize>() else { return };
        let mode_label = object_modes
            .get(target_eid)
            .and_then(|m| m.get(idx))
            .cloned()
            .unwrap_or_else(|| format!("mode{idx}"));
        if filter_eid.map_or(true, |fe| fe == source_id || fe == target_eid) {
            out.push(SlotConnectionRow {
                source_id: source_id.into(),
                action: action.into(),
                target_state: format!("{target_eid}: {mode_label}").into(),
            });
        }
    }
    fn walk(
        node: &ComponentNode,
        source: &str,
        object_modes: &std::collections::HashMap<String, Vec<String>>,
        filter_eid: Option<&str>,
        out: &mut Vec<SlotConnectionRow>,
    ) {
        let node_label = node
            .element_id
            .clone()
            .unwrap_or_else(|| node.element_type.clone());
        let body = &source[node.body_start..node.body_end];
        let mut depth: i32 = 0;
        let mut pending_action: Option<String> = None;
        for line in body.lines() {
            let t = line.trim();
            let open_count = t.chars().filter(|&c| c == '{').count() as i32;
            let close_count = t.chars().filter(|&c| c == '}').count() as i32;
            if depth == 0 {
                if let Some(arrow) = t.find("=>") {
                    let action = t[..arrow].trim();
                    let rhs = t[arrow + 2..].trim();
                    if let Some(root_pos) = rhs.find("root.") {
                        let after_root = &rhs[root_pos + "root.".len()..];
                        if let Some(mode_pos) = after_root.find("_mode =") {
                            emit_connection(
                                after_root,
                                mode_pos,
                                object_modes,
                                filter_eid,
                                &node_label,
                                action,
                                out,
                            );
                        }
                    }
                    if open_count > close_count {
                        pending_action = Some(action.to_string());
                    }
                }
            }
            if pending_action.is_some() && depth > 0 {
                if let Some(root_pos) = t.find("root.") {
                    let after_root = &t[root_pos + "root.".len()..];
                    if let Some(mode_pos) = after_root.find("_mode =") {
                        emit_connection(
                            after_root,
                            mode_pos,
                            object_modes,
                            filter_eid,
                            &node_label,
                            pending_action.as_deref().unwrap(),
                            out,
                        );
                    }
                }
            }
            depth += open_count - close_count;
            if depth <= 0 {
                pending_action = None;
                depth = 0;
            }
        }
        for child in &node.children {
            walk(child, source, object_modes, filter_eid, out);
        }
    }
    if let Some(root) = &c.doc.root {
        let filter = if is_root { None } else { selected_eid.as_deref() };
        walk(root, &c.doc.source, &c.object_modes, filter, &mut rows);
    }
    ui.set_slot_selected_label(
        if is_root {
            "All".into()
        } else {
            selected_eid.unwrap_or_default().into()
        },
    );
    ui.set_slot_connections(ModelRc::new(VecModel::from(rows)));
}
pub fn sync_slot_roles_on_canvas(c: &AppController, ui: &MainWindow) {
    let els = ui.get_canvas_elements();
    let updated: Vec<CanvasElement> = (0..els.row_count())
        .filter_map(|i| els.row_data(i))
        .map(|mut el| {
            let nid = el.node_id as usize;
            el.slot_role = if c.slot_source == Some(nid) {
                1
            } else if c.slot_target == Some(nid) {
                2
            } else {
                0
            };
            el
        })
        .collect();
    ui.set_canvas_elements(ModelRc::new(VecModel::from(updated)));
}
pub fn commit_slot_connections(
    c: &mut AppController,
    ui: &MainWindow,
    cmd_tx: &flume::Sender<WorkerCommand>,
) {
    let (Some(s_id), Some(action), Some(t_id), Some(mode_name)) = (
        c.slot_source,
        c.slot_action.clone(),
        c.slot_target,
        c.slot_chosen_mode.clone(),
    ) else {
        return;
    };
    let before = c.doc.source.clone();
    if let Some(t_elem_id) = c.doc.find_node(t_id).and_then(|n| n.element_id.clone()) {
        let mode_idx = c
            .object_modes
            .get(&t_elem_id)
            .and_then(|v| v.iter().position(|m| m == &mode_name))
            .unwrap_or(0);
        let after = serializer::wire_slot_connection_with_action(
            &c.doc,
            s_id,
            &action,
            &t_elem_id,
            mode_idx,
        );
        if before != after {
            let cmd = Box::new(SourceEditCommand {
                description: format!("Connect {action} -> {t_elem_id}.{mode_name}"),
                before,
                after,
            });
            let src_snap = c.doc.source.clone();
            let next_src = c.undo_stack.push_and_execute(cmd, &src_snap);
            c.doc = parser::parse_document(&next_src);
            c.sync_ui(ui, cmd_tx);
            ui.set_status_text(format!("Connected {action} → {t_elem_id}: {mode_name}").into());
        }
    }
    c.slots_step = 0;
    c.slot_source = None;
    c.slot_action = None;
    c.slot_target = None;
    c.slot_chosen_mode = None;
    ui.set_slots_step(0);
    ui.set_slot_action_popover_visible(false);
    ui.set_slot_popover_visible(false);
    sync_slot_roles_on_canvas(c, ui);
}
