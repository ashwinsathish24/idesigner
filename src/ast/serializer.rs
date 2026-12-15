use super::model::SlintDocument;
pub fn remove_property(doc: &SlintDocument, node_id: usize, prop_name: &str) -> String {
    let Some(node) = doc.find_node(node_id) else {
        return format_slint_source(&doc.source);
    };
    let Some(existing) = node.properties.iter().find(|p| p.name == prop_name) else {
        return format_slint_source(&doc.source);
    };
    let mut out = String::with_capacity(doc.source.len());
    out.push_str(&doc.source[..existing.span.start]);
    out.push_str(&doc.source[existing.span.end..]);
    format_slint_source(&out)
}
pub fn set_property(doc: &SlintDocument, node_id: usize, prop_name: &str, new_value: &str) -> String {
    let trimmed = new_value.trim();
    if trimmed.is_empty()
        || trimmed.eq_ignore_ascii_case("auto")
        || (trimmed.eq_ignore_ascii_case("none")
            && (prop_name == "max-width" || prop_name == "max-height"))
    {
        return remove_property(doc, node_id, prop_name);
    }
    let Some(node) = doc.find_node(node_id) else {
        return format_slint_source(&doc.source);
    };
    let raw = if let Some(existing) = node.properties.iter().find(|p| p.name == prop_name) {
        let mut out = String::with_capacity(doc.source.len() + trimmed.len());
        out.push_str(&doc.source[..existing.span.start]);
        out.push_str(&format!("{prop_name}: {trimmed};"));
        out.push_str(&doc.source[existing.span.end..]);
        out
    } else {
        let insert_at = node.body_start;
        let mut out = String::with_capacity(doc.source.len() + prop_name.len() + trimmed.len() + 8);
        out.push_str(&doc.source[..insert_at]);
        out.push_str(&format!("\n{prop_name}: {trimmed};"));
        out.push_str(&doc.source[insert_at..]);
        out
    };
    format_slint_source(&raw)
}
pub fn insert_child_at(doc: &SlintDocument, parent_node_id: usize, index: usize, snippet: &str) -> String {
    let Some(parent) = doc.find_node(parent_node_id) else {
        return format_slint_source(&doc.source);
    };
    let raw = if index < parent.children.len() {
        let insert_at = parent.children[index].span.start;
        let mut out = String::with_capacity(doc.source.len() + snippet.len() + 8);
        out.push_str(&doc.source[..insert_at]);
        out.push_str(&format!("{snippet}\n"));
        out.push_str(&doc.source[insert_at..]);
        out
    } else if let Some(last_child) = parent.children.last() {
        let insert_at = last_child.span.end;
        let mut out = String::with_capacity(doc.source.len() + snippet.len() + 8);
        out.push_str(&doc.source[..insert_at]);
        out.push_str(&format!("\n{snippet}"));
        out.push_str(&doc.source[insert_at..]);
        out
    } else {
        let body = &doc.source[parent.body_start..parent.body_end];
        let insert_at = body
            .find("states [")
            .or_else(|| body.find("transitions ["))
            .map(|rel| parent.body_start + rel)
            .unwrap_or(parent.body_end);
        let mut out = String::with_capacity(doc.source.len() + snippet.len() + 8);
        out.push_str(&doc.source[..insert_at]);
        out.push_str(&format!("\n{snippet}\n"));
        out.push_str(&doc.source[insert_at..]);
        out
    };
    format_slint_source(&raw)
}
pub fn insert_child(doc: &SlintDocument, parent_node_id: usize, snippet: &str) -> String {
    let Some(parent) = doc.find_node(parent_node_id) else {
        return format_slint_source(&doc.source);
    };
    insert_child_at(doc, parent_node_id, parent.children.len(), snippet)
}
pub fn delete_node(doc: &SlintDocument, node_id: usize) -> String {
    let Some(node) = doc.find_node(node_id) else {
        return format_slint_source(&doc.source);
    };
    let mut out = String::with_capacity(doc.source.len());
    out.push_str(&doc.source[..node.span.start]);
    out.push_str(&doc.source[node.span.end..]);
    format_slint_source(&out)
}
pub fn move_node_to(
    doc: &SlintDocument,
    node_id: usize,
    target_parent_id: usize,
    mut insert_index: usize,
    new_xy: Option<(i32, i32)>,
) -> String {
    let Some(node) = doc.find_node(node_id) else {
        return format_slint_source(&doc.source);
    };
    let snippet_raw = doc.source[node.span.start..node.span.end].to_string();
    let mut temp_doc = super::parser::parse_document(&format!(
        "export component _Tmp inherits Window {{\n{snippet_raw}\n}}"
    ));
    if let Some(tmp_node_id) = temp_doc
        .root
        .as_ref()
        .and_then(|r| r.children.first())
        .map(|c| c.node_id)
    {
        match new_xy {
            Some((lx, ly)) => {
                let s1 = set_property(&temp_doc, tmp_node_id, "x", &format!("{lx}px"));
                temp_doc = super::parser::parse_document(&s1);
                let s2 = set_property(&temp_doc, tmp_node_id, "y", &format!("{ly}px"));
                temp_doc = super::parser::parse_document(&s2);
            }
            None => {
                let s1 = remove_property(&temp_doc, tmp_node_id, "x");
                temp_doc = super::parser::parse_document(&s1);
                let s2 = remove_property(&temp_doc, tmp_node_id, "y");
                temp_doc = super::parser::parse_document(&s2);
            }
        }
    }
    let updated_snippet = temp_doc
        .root
        .as_ref()
        .and_then(|r| r.children.first())
        .map(|c| temp_doc.source[c.span.start..c.span.end].to_string())
        .unwrap_or(snippet_raw);
    if let Some(target_parent) = doc.find_node(target_parent_id) {
        if let Some(old_idx) = target_parent.children.iter().position(|c| c.node_id == node_id) {
            if old_idx < insert_index && insert_index != usize::MAX {
                insert_index = insert_index.saturating_sub(1);
            }
        }
    }
    let deleted_count = count_subtree(node);
    let without_old = delete_node(doc, node_id);
    let mid_doc = super::parser::parse_document(&without_old);
    let resolved_parent_id = find_closest_node_id(&mid_doc, target_parent_id, node_id, deleted_count);
    let idx = if insert_index == usize::MAX {
        mid_doc
            .find_node(resolved_parent_id)
            .map(|p| p.children.len())
            .unwrap_or(0)
    } else {
        insert_index
    };
    insert_child_at(&mid_doc, resolved_parent_id, idx, &updated_snippet)
}
fn count_subtree(node: &super::model::ComponentNode) -> usize {
    1 + node.children.iter().map(count_subtree).sum::<usize>()
}
fn find_closest_node_id(
    mid_doc: &SlintDocument,
    orig_parent_id: usize,
    deleted_id: usize,
    deleted_count: usize,
) -> usize {
    let candidate = if orig_parent_id > deleted_id {
        orig_parent_id.saturating_sub(deleted_count)
    } else {
        orig_parent_id
    };
    if mid_doc.find_node(candidate).is_some() {
        return candidate;
    }
    if mid_doc.find_node(orig_parent_id).is_some() {
        return orig_parent_id;
    }
    mid_doc.root.as_ref().map(|r| r.node_id).unwrap_or(1)
}
pub fn set_frameless_move_support(source: &str, enabled: bool) -> String {
    if !enabled {
        let mut s = source.to_string();
        let doc = super::parser::parse_document(&s);
        if let Some(root) = &doc.root {
            if let Some(node) = root
                .children
                .iter()
                .find(|c| c.element_id.as_deref() == Some("_frameless_move"))
            {
                s = delete_node(&doc, node.node_id);
            }
        }
        if let Some(pos) = s.find("callback move-window(length, length);") {
            s.replace_range(pos..pos + "callback move-window(length, length);".len(), "");
        }
        return format_slint_source(&s);
    }
    if source.contains("callback move-window") {
        return format_slint_source(source);
    }
    let doc = super::parser::parse_document(source);
    let Some(root) = &doc.root else {
        return format_slint_source(source);
    };
    let inject = "\ncallback move-window(length, length);\n_frameless_move := TouchArea {\n    width: 100%;\n    height: 28px;\n    y: 0px;\n    moved => {\n        if (self.pressed) {\n            root.move-window(self.mouse-x - self.pressed-x, self.mouse-y - self.pressed-y);\n        }\n    }\n}\n";
    let mut out = String::with_capacity(source.len() + inject.len());
    out.push_str(&source[..root.body_start]);
    out.push_str(inject);
    out.push_str(&source[root.body_start..]);
    format_slint_source(&out)
}
pub fn set_frameless_resize_support(source: &str, enabled: bool) -> String {
    if !enabled {
        let mut s = source.to_string();
        let doc = super::parser::parse_document(&s);
        if let Some(root) = &doc.root {
            if let Some(node) = root
                .children
                .iter()
                .find(|c| c.element_id.as_deref() == Some("_frameless_resize"))
            {
                s = delete_node(&doc, node.node_id);
            }
        }
        if let Some(pos) = s.find("callback resize-window(length, length);") {
            s.replace_range(pos..pos + "callback resize-window(length, length);".len(), "");
        }
        return format_slint_source(&s);
    }
    if source.contains("callback resize-window") {
        return format_slint_source(source);
    }
    let doc = super::parser::parse_document(source);
    let Some(root) = &doc.root else {
        return format_slint_source(source);
    };
    let inject = "\ncallback resize-window(length, length);\n_frameless_resize := TouchArea {\n    x: parent.width - 14px;\n    y: parent.height - 14px;\n    width: 14px;\n    height: 14px;\n    mouse-cursor: nwse-resize;\n    moved => {\n        if (self.pressed) {\n            root.resize-window(self.mouse-x - self.pressed-x, self.mouse-y - self.pressed-y);\n        }\n    }\n}\n";
    let mut out = String::with_capacity(source.len() + inject.len());
    out.push_str(&source[..root.body_end]);
    out.push_str(inject);
    out.push_str(&source[root.body_end..]);
    format_slint_source(&out)
}
pub fn strip_menubar_for_canvas_preview(source: &str) -> String {
    let doc = super::parser::parse_document(source);
    if let Some(root) = &doc.root {
        if let Some(mb) = root.children.iter().find(|c| c.element_type == "MenuBar") {
            let mut out = String::with_capacity(source.len());
            out.push_str(&source[..mb.span.start]);
            out.push_str(&source[mb.span.end..]);
            return out;
        }
    }
    source.to_string()
}
pub fn parse_menubar_from_source(source: &str) -> Vec<MenuNode> {
    let doc = super::parser::parse_document(source);
    let Some(root) = &doc.root else {
        return Vec::new();
    };
    let Some(mb) = root.children.iter().find(|c| c.element_type == "MenuBar") else {
        return Vec::new();
    };
    let mut next_id = 1i32;
    fn convert(node: &super::model::ComponentNode, next_id: &mut i32) -> Option<MenuNode> {
        let id = *next_id;
        *next_id += 1;
        let title = node
            .properties
            .iter()
            .find(|p| p.name == "title")
            .map(|p| p.value.trim_matches('"').to_string())
            .unwrap_or_else(|| "Item".into());
        match node.element_type.as_str() {
            "Menu" => {
                let children = node
                    .children
                    .iter()
                    .filter_map(|c| convert(c, next_id))
                    .collect();
                Some(MenuNode {
                    id,
                    title,
                    shortcut: String::new(),
                    is_submenu: true,
                    children,
                })
            }
            "MenuItem" => Some(MenuNode {
                id,
                title,
                shortcut: String::new(),
                is_submenu: false,
                children: Vec::new(),
            }),
            _ => None,
        }
    }
    mb.children
        .iter()
        .filter_map(|c| convert(c, &mut next_id))
        .collect()
}

pub fn parse_object_modes_from_source(source: &str) -> std::collections::HashMap<String, Vec<String>> {
    let mut map: std::collections::HashMap<String, Vec<(usize, String)>> =
        std::collections::HashMap::new();
    for (states_pos, _) in source.match_indices("states [") {
        let rest = &source[states_pos + "states [".len()..];
        for line in rest.lines() {
            let t = line.trim();
            if t.starts_with(']') {
                break;
            }
            if let Some(when_pos) = t.find("when root.") {
                let state_name = t[..when_pos].trim();
                let after_when = &t[when_pos + "when root.".len()..];
                if let Some(eq_pos) = after_when.find("_mode ==") {
                    let elem_id = after_when[..eq_pos].trim().to_string();
                    let after_eq = &after_when[eq_pos + "_mode ==".len()..];
                    let idx_str: String = after_eq
                        .trim()
                        .chars()
                        .take_while(|c| c.is_ascii_digit())
                        .collect();
                    if let Ok(idx) = idx_str.parse::<usize>() {
                        let prefix = format!("{elem_id}_");
                        let mode_label = state_name
                            .strip_prefix(&prefix)
                            .unwrap_or(state_name)
                            .to_string();
                        map.entry(elem_id).or_default().push((idx, mode_label));
                    }
                }
            }
        }
    }
    let mut out = std::collections::HashMap::new();
    for (eid, mut list) in map {
        list.sort_by_key(|(idx, _)| *idx);
        let mut names = vec!["Default".to_string()];
        for (_, name) in list {
            names.push(name);
        }
        out.insert(eid, names);
    }
    out
}

pub fn parse_mode_properties(
    source: &str,
    element_id: &str,
    mode_idx: usize,
) -> std::collections::HashMap<String, String> {
    let mut map = std::collections::HashMap::new();
    if mode_idx == 0 || element_id.is_empty() {
        return map;
    }
    let cond = format!("when root.{element_id}_mode == {mode_idx}");
    let Some(cond_pos) = source.find(&cond) else {
        return map;
    };
    let Some(open_rel) = source[cond_pos..].find('{') else {
        return map;
    };
    let body_start = cond_pos + open_rel + 1;
    let Some(close_rel) = source[body_start..].find('}') else {
        return map;
    };
    let body = &source[body_start..body_start + close_rel];
    let prefix = format!("{element_id}.");
    for stmt in body.split(';') {
        let t = stmt.trim();
        if let Some(rest) = t.strip_prefix(&prefix) {
            if let Some(colon) = rest.find(':') {
                let prop = rest[..colon].trim().to_string();
                let val = rest[colon + 1..].trim().to_string();
                if !prop.is_empty() && !val.is_empty() {
                    map.insert(prop, val);
                }
            }
        }
    }
    map
}


pub fn delete_object_mode(source: &str, element_id: &str, mode_idx: usize) -> String {
    if mode_idx == 0 {
        return format_slint_source(source);
    }
    let mut out = source.to_string();
    let cond = format!("when root.{element_id}_mode == {mode_idx}");
    if let Some(cond_pos) = out.find(&cond) {
        let line_start = out[..cond_pos].rfind('\n').map(|p| p + 1).unwrap_or(0);
        if let Some(open_rel) = out[cond_pos..].find('{') {
            if let Some(close_rel) = out[cond_pos + open_rel..].find('}') {
                let end = cond_pos + open_rel + close_rel + 1;
                out.replace_range(line_start..end, "");
            }
        }
    }
    
    let assign_deleted = format!("root.{element_id}_mode = {mode_idx};");
    out = out.replace(&assign_deleted, &format!("root.{element_id}_mode = 0;"));
    
    for k in (mode_idx + 1)..=32 {
        let old_cond = format!("when root.{element_id}_mode == {k}");
        let new_cond = format!("when root.{element_id}_mode == {}", k - 1);
        out = out.replace(&old_cond, &new_cond);
        let old_assign = format!("root.{element_id}_mode = {k};");
        let new_assign = format!("root.{element_id}_mode = {};", k - 1);
        out = out.replace(&old_assign, &new_assign);
    }
    format_slint_source(&out)
}

pub fn apply_csv_options(doc: &SlintDocument, node_id: usize, csv: &str) -> String {
    let items: Vec<String> = csv
        .split(',')
        .map(|s| s.trim().trim_matches('"').to_string())
        .filter(|s| !s.is_empty())
        .collect();
    if items.is_empty() {
        return format_slint_source(&doc.source);
    }
    let Some(node) = doc.find_node(node_id) else {
        return format_slint_source(&doc.source);
    };
    match node.element_type.as_str() {
        "ComboBox" | "ListView" | "StandardListView" => {
            let quoted: Vec<String> = items
                .iter()
                .map(|s| format!("\"{}\"", s.replace('"', "\\\"")))
                .collect();
            let model_val = format!("[{}]", quoted.join(", "));
            set_property(doc, node_id, "model", &model_val)
        }
        "TabWidget" => {
            let tabs: String = items
                .iter()
                .map(|t| format!("Tab {{\n    title: \"{}\";\n}}", t.replace('"', "\\\"")))
                .collect::<Vec<_>>()
                .join("\n");
            let mut out = String::with_capacity(doc.source.len() + tabs.len());
            out.push_str(&doc.source[..node.body_start]);
            out.push('\n');
            out.push_str(&tabs);
            out.push('\n');
            out.push_str(&doc.source[node.body_end..]);
            format_slint_source(&out)
        }
        "CheckBox" | "RadioButton" | "Switch" => {
            let etype = node.element_type.clone();
            let base = etype.to_lowercase();
            let group_items: String = items
                .iter()
                .enumerate()
                .map(|(i, label)| {
                    format!(
                        "{base}_opt{} := {etype} {{\n    text: \"{}\";\n}}",
                        i + 1,
                        label.replace('"', "\\\"")
                    )
                })
                .collect::<Vec<_>>()
                .join("\n");
            let replacement = format!("VerticalBox {{\n    spacing: 6px;\n{group_items}\n}}");
            let mut out = String::with_capacity(doc.source.len() + replacement.len());
            out.push_str(&doc.source[..node.span.start]);
            out.push_str(&replacement);
            out.push_str(&doc.source[node.span.end..]);
            let with_vbox = ensure_std_widget_import(&out, "VerticalBox");
            ensure_std_widget_import(&with_vbox, &etype)
        }
        _ => format_slint_source(&doc.source),
    }
}
#[derive(Debug, Clone)]
pub struct MenuNode {
    pub id: i32,
    pub title: String,
    pub shortcut: String,
    pub is_submenu: bool,
    pub children: Vec<MenuNode>,
}
pub fn serialize_menubar(menus: &[MenuNode]) -> String {
    fn write_node(node: &MenuNode, out: &mut String) {
        let escaped = node.title.replace('"', "\\\"");
        if node.is_submenu {
            out.push_str(&format!("Menu {{\n    title: \"{escaped}\";\n"));
            for child in &node.children {
                write_node(child, out);
            }
            out.push_str("}\n");
        } else {
            out.push_str(&format!("MenuItem {{ title: \"{escaped}\"; }}\n"));
        }
    }
    let mut out = String::from("MenuBar {\n");
    for m in menus {
        write_node(m, &mut out);
    }
    out.push_str("}\n");
    out
}
pub fn upsert_menubar(doc: &SlintDocument, menus: &[MenuNode]) -> String {
    let menubar_src = serialize_menubar(menus);
    let Some(root) = &doc.root else {
        return format_slint_source(&doc.source);
    };
    if let Some(existing) = root.children.iter().find(|c| c.element_type == "MenuBar") {
        let mut out = String::with_capacity(doc.source.len() + menubar_src.len());
        out.push_str(&doc.source[..existing.span.start]);
        out.push_str(&menubar_src);
        out.push_str(&doc.source[existing.span.end..]);
        format_slint_source(&out)
    } else {
        insert_child_at(doc, root.node_id, 0, &menubar_src)
    }
}
pub fn add_object_mode(
    doc: &SlintDocument,
    element_id: &str,
    mode_name: &str,
    mode_idx: usize,
) -> String {
    let mut src = doc.source.clone();
    let prop_decl = format!("in-out property <int> {element_id}_mode: 0;");
    if !src.contains(&format!("{element_id}_mode:")) {
        if let Some(root) = &doc.root {
            let mut out = String::with_capacity(src.len() + prop_decl.len() + 4);
            out.push_str(&src[..root.body_start]);
            out.push('\n');
            out.push_str(&prop_decl);
            out.push('\n');
            out.push_str(&src[root.body_start..]);
            src = out;
        }
    }
    let clean_mode: String = mode_name
        .trim()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '_' { c } else { '_' })
        .collect();
    let state_id = if clean_mode.is_empty() {
        format!("{element_id}_mode{mode_idx}")
    } else {
        format!("{element_id}_{clean_mode}")
    };
    let state_entry = format!(
        "{state_id} when root.{element_id}_mode == {mode_idx} : {{\n}}"
    );
    if let Some(states_pos) = src.find("states [") {
        let insert_at = states_pos + "states [".len();
        let mut out = String::with_capacity(src.len() + state_entry.len() + 4);
        out.push_str(&src[..insert_at]);
        out.push('\n');
        out.push_str(&state_entry);
        out.push_str(&src[insert_at..]);
        src = out;
    } else {
        let parsed = super::parser::parse_document(&src);
        if let Some(root) = &parsed.root {
            let block = format!("\nstates [\n{state_entry}\n]\n");
            let mut out = String::with_capacity(src.len() + block.len());
            out.push_str(&src[..root.body_end]);
            out.push_str(&block);
            out.push_str(&src[root.body_end..]);
            src = out;
        }
    }
    format_slint_source(&src)
}
pub fn set_mode_property(
    source: &str,
    element_id: &str,
    mode_idx: usize,
    prop_name: &str,
    value: &str,
) -> String {
    let cond = format!("when root.{element_id}_mode == {mode_idx}");
    let Some(cond_pos) = source.find(&cond) else {
        return format_slint_source(source);
    };
    let Some(open_rel) = source[cond_pos..].find('{') else {
        return format_slint_source(source);
    };
    let body_start = cond_pos + open_rel + 1;
    let Some(close_rel) = source[body_start..].find('}') else {
        return format_slint_source(source);
    };
    let body_end = body_start + close_rel;
    let target_prop = if prop_name.contains('.') {
        format!("{prop_name}:")
    } else {
        format!("{element_id}.{prop_name}:")
    };
    let body = &source[body_start..body_end];
    let new_line = format!("{target_prop} {value};");
    let updated_body = if let Some(line_rel) = body.find(&target_prop) {
        let line_end_rel = body[line_rel..].find(';').map(|e| line_rel + e + 1).unwrap_or(body.len());
        format!("{}{}{}", &body[..line_rel], new_line, &body[line_end_rel..])
    } else {
        format!("{body}\n{new_line}\n")
    };
    let mut out = String::with_capacity(source.len() + new_line.len() + 8);
    out.push_str(&source[..body_start]);
    out.push_str(&updated_body);
    out.push_str(&source[body_end..]);
    format_slint_source(&out)
}
pub fn wire_slot_connection_with_action(
    doc: &SlintDocument,
    source_node_id: usize,
    action: &str,
    target_element_id: &str,
    mode_idx: usize,
) -> String {
    let Some(src_node) = doc.find_node(source_node_id) else {
        return format_slint_source(&doc.source);
    };
    let stmt = format!("root.{target_element_id}_mode = {mode_idx};");
    let body = &doc.source[src_node.body_start..src_node.body_end];
    let cb_prefix = format!("{action} =>");
    if let Some(cb_rel) = body.find(&cb_prefix) {
        if let Some(brace_rel) = body[cb_rel..].find('{') {
            let insert_at = src_node.body_start + cb_rel + brace_rel + 1;
            let mut out = String::with_capacity(doc.source.len() + stmt.len() + 4);
            out.push_str(&doc.source[..insert_at]);
            out.push('\n');
            out.push_str(&stmt);
            out.push_str(&doc.source[insert_at..]);
            return format_slint_source(&out);
        }
    }
    let handler = format!("\n{action} => {{\n    {stmt}\n}}\n");
    let mut out = String::with_capacity(doc.source.len() + handler.len());
    out.push_str(&doc.source[..src_node.body_start]);
    out.push_str(&handler);
    out.push_str(&doc.source[src_node.body_start..]);
    format_slint_source(&out)
}
pub fn ensure_std_widget_import(source: &str, widget_name: &str) -> String {
    if let Some(mod_pos) = source.find("\"std-widgets.slint\"") {
        let prefix = &source[..mod_pos];
        if let (Some(open_brace), Some(close_brace)) = (prefix.rfind('{'), prefix.rfind('}')) {
            if open_brace < close_brace {
                let list = &prefix[open_brace + 1..close_brace];
                let already = list
                    .split(',')
                    .any(|item| item.trim() == widget_name);
                if already {
                    return format_slint_source(source);
                }
                let trimmed_end = list.trim_end();
                let insert_at = open_brace + 1 + trimmed_end.len();
                let sep = if trimmed_end.is_empty() { " " } else { ", " };
                let mut out = String::with_capacity(source.len() + widget_name.len() + 4);
                out.push_str(&source[..insert_at]);
                out.push_str(sep);
                out.push_str(widget_name);
                out.push_str(&source[insert_at..]);
                return format_slint_source(&out);
            }
        }
    }
    format_slint_source(&format!("import {{ {widget_name} }} from \"std-widgets.slint\";\n\n{source}"))
}
pub fn next_unique_element_id(doc: &SlintDocument, element_type: &str) -> String {
    fn collect_ids(node: &super::model::ComponentNode, out: &mut std::collections::HashSet<String>) {
        if let Some(id) = &node.element_id {
            out.insert(id.clone());
        }
        for child in &node.children {
            collect_ids(child, out);
        }
    }
    let mut used = std::collections::HashSet::new();
    if let Some(root) = &doc.root {
        collect_ids(root, &mut used);
    }
    let prefix = element_type
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .collect::<String>()
        .to_lowercase();
    let base = if prefix.is_empty() { "item".to_string() } else { prefix };
    let mut n = 1usize;
    loop {
        let candidate = format!("{base}{n}");
        if !used.contains(&candidate) {
            return candidate;
        }
        n += 1;
    }
}
pub fn rename_element_id(doc: &SlintDocument, node_id: usize, new_id: &str) -> String {
    let clean: String = new_id
        .trim()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-')
        .collect();
    let Some(node) = doc.find_node(node_id) else {
        return format_slint_source(&doc.source);
    };
    let is_root = doc.root.as_ref().map(|r| r.node_id == node_id).unwrap_or(false);
    if is_root {
        if clean.is_empty() {
            return format_slint_source(&doc.source);
        }
        if let Some(old_name) = &node.element_id {
            let header = &doc.source[node.span.start..node.body_start];
            if let Some(rel) = header.find(old_name.as_str()) {
                let abs = node.span.start + rel;
                let mut out = String::with_capacity(doc.source.len() + clean.len());
                out.push_str(&doc.source[..abs]);
                out.push_str(&clean);
                out.push_str(&doc.source[abs + old_name.len()..]);
                return format_slint_source(&out);
            }
        }
        return format_slint_source(&doc.source);
    }
    let header = &doc.source[node.span.start..node.body_start];
    let raw = if let Some(assign_rel) = header.find(":=") {
        let before_assign = node.span.start;
        let after_assign = node.span.start + assign_rel + 2;
        let rest = doc.source[after_assign..].trim_start();
        let mut out = String::with_capacity(doc.source.len() + clean.len() + 4);
        out.push_str(&doc.source[..before_assign]);
        if !clean.is_empty() {
            out.push_str(&format!("{clean} := "));
        }
        out.push_str(rest);
        out
    } else if !clean.is_empty() {
        let mut out = String::with_capacity(doc.source.len() + clean.len() + 4);
        out.push_str(&doc.source[..node.span.start]);
        out.push_str(&format!("{clean} := "));
        out.push_str(&doc.source[node.span.start..]);
        out
    } else {
        return format_slint_source(&doc.source);
    };
    format_slint_source(&raw)
}
pub fn format_slint_source(source: &str) -> String {
    let normalized = source.replace("\r\n", "\n").replace('\r', "\n");
    let mut out_lines: Vec<String> = Vec::new();
    let mut depth: usize = 0;
    let mut prev_was_blank = false;
    let mut prev_opened_brace = false;
    for raw_line in normalized.lines() {
        let trimmed = raw_line.trim();
        if trimmed.is_empty() {
            if !out_lines.is_empty() && !prev_was_blank && !prev_opened_brace {
                out_lines.push(String::new());
                prev_was_blank = true;
            }
            continue;
        }
        let (opens, closes, starts_with_close) = count_braces_outside_strings(trimmed);
        if starts_with_close {
            depth = depth.saturating_sub(1);
            if matches!(out_lines.last(), Some(l) if l.is_empty()) {
                out_lines.pop();
            }
        }
        let indent = "    ".repeat(depth);
        out_lines.push(format!("{indent}{trimmed}"));
        prev_was_blank = false;
        prev_opened_brace = trimmed.ends_with('{');
        if starts_with_close {
            depth = depth.saturating_add(opens).saturating_sub(closes.saturating_sub(1));
        } else {
            depth = depth.saturating_add(opens).saturating_sub(closes);
        }
    }
    while matches!(out_lines.last(), Some(l) if l.is_empty()) {
        out_lines.pop();
    }
    let mut res = out_lines.join("\n");
    if !res.is_empty() {
        res.push('\n');
    }
    res
}
fn count_braces_outside_strings(line: &str) -> (usize, usize, bool) {
    let mut opens = 0usize;
    let mut closes = 0usize;
    let mut in_string = false;
    let mut escaped = false;
    let chars: Vec<char> = line.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let ch = chars[i];
        if in_string {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                in_string = false;
            }
        } else if ch == '/' && i + 1 < chars.len() && chars[i + 1] == '/' {
            break;
        } else if ch == '"' {
            in_string = true;
        } else if ch == '{' {
            opens += 1;
        } else if ch == '}' {
            closes += 1;
        }
        i += 1;
    }
    let starts_with_close = line.starts_with('}');
    (opens, closes, starts_with_close)
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::ast::parser;
    #[test]
    fn test_format_and_auto_property() {
        let messy = "import { Button } from \"std-widgets.slint\";\n\n\nexport component AppWindow inherits Window {\n\n        Button {\n                text: \"Hi\";\n    width: 120px;\n\n        }\n\n}\n";
        let formatted = format_slint_source(messy);
        assert_eq!(
            formatted,
            "import { Button } from \"std-widgets.slint\";\n\nexport component AppWindow inherits Window {\n    Button {\n        text: \"Hi\";\n        width: 120px;\n    }\n}\n"
        );
        let doc = parser::parse_document(&formatted);
        let btn_id = doc.root.as_ref().unwrap().children[0].node_id;
        let auto_src = set_property(&doc, btn_id, "width", "auto");
        assert!(!auto_src.contains("width:"));
        let two_btns = "import { Button, VerticalBox } from \"std-widgets.slint\";\nexport component AppWindow inherits Window {\n    VerticalBox {\n        b1 := Button { text: \"One\"; }\n        b2 := Button { text: \"Two\"; }\n    }\n}\n";
        let d2 = parser::parse_document(two_btns);
        let vbox_id = d2.root.as_ref().unwrap().children[0].node_id;
        let b1_id = d2.root.as_ref().unwrap().children[0].children[0].node_id;
        let moved = move_node_to(&d2, b1_id, vbox_id, 2, None);
        let pos_b2 = moved.find("b2 :=").unwrap();
        let pos_b1 = moved.find("b1 :=").unwrap();
        assert!(pos_b2 < pos_b1, "Expected b2 before b1 after reorder:\n{moved}");
        let menus = vec![MenuNode {
            id: 1,
            title: "File".into(),
            shortcut: String::new(),
            is_submenu: true,
            children: vec![MenuNode {
                id: 2,
                title: "Export".into(),
                shortcut: String::new(),
                is_submenu: true,
                children: vec![MenuNode {
                    id: 3,
                    title: "PNG".into(),
                    shortcut: String::new(),
                    is_submenu: false,
                    children: vec![],
                }],
            }],
        }];
        let mb = serialize_menubar(&menus);
        assert!(mb.contains("MenuBar {"));
        assert!(mb.contains("title: \"Export\";"));
        assert!(mb.contains("MenuItem { title: \"PNG\"; }"));
        let base = "export component AppWindow inherits Window {\n    width: 400px;\n    height: 300px;\n}\n";
        let s1 = set_frameless_move_support(base, true);
        let s2 = set_frameless_resize_support(&s1, true);
        assert!(s2.contains("callback move-window") && s2.contains("callback resize-window"));
        let s3 = set_frameless_move_support(&s2, false);
        assert!(!s3.contains("move-window") && s3.contains("resize-window"));
        let s4 = set_frameless_resize_support(&s3, false);
        assert!(!s4.contains("resize-window") && !s4.contains("_frameless_resize"));
    }

    #[test]
    fn widget_modes_work_on_non_root_widgets() {
        use super::*;
        use crate::app_state::AppController;
        use crate::ast::parser;
        use crate::canvas_logic::selected_mode_index;

        let source = r#"import { HorizontalBox, Rectangle } from "std-widgets.slint";
export component AppWindow inherits Window {
    title: "Test";
    width: 400px;
    height: 300px;
    hb1 := HorizontalBox {
        element-id: "hb1";
        Rectangle { width: 50px; height: 50px; }
    }
}"#;

        let doc = parser::parse_document(source);
        let hb_id = doc
            .root
            .as_ref()
            .unwrap()
            .children
            .iter()
            .find(|c| c.element_id.as_deref() == Some("hb1"))
            .unwrap()
            .node_id;

        let mut c = AppController::new(source);
        c.selected_node_id = Some(hb_id);
        c.active_mode = "Default".to_string();

        let eid = c
            .doc
            .find_node(hb_id)
            .and_then(|n| n.element_id.clone())
            .unwrap();
        let next_idx = c.object_modes.get(&eid).map(|v| v.len()).unwrap_or(1);
        assert_eq!(eid.as_str(), "hb1");
        assert_eq!(next_idx, 1);

        let after = add_object_mode(&c.doc, &eid, "active", next_idx);
        let doc2 = parser::parse_document(&after);

        let modes = parse_object_modes_from_source(&after);
        let hb_modes = modes.get("hb1").unwrap();
        assert!(
            hb_modes.contains(&"active".to_string()),
            "modes: {:?}",
            hb_modes
        );

        c.doc = doc2.clone();
        c.object_modes = modes.clone();
        c.active_mode = "active".to_string();

        let (eid2, mode_idx) = selected_mode_index(&c).unwrap();
        assert_eq!(eid2, "hb1");
        assert_eq!(mode_idx, 1);

        let before = c.doc.source.clone();
        let after = set_mode_property(&before, &eid2, mode_idx, "background", "red");
        let doc3 = parser::parse_document(&after);

        let mode_body = doc3
            .root
            .as_ref()
            .unwrap()
            .children
            .iter()
            .find(|c| c.element_id.as_deref() == Some("hb1"))
            .map(|_| {
                let src = &doc3.source;
                let cond = "when root.hb1_mode == 1";
                let pos = src.find(cond).unwrap();
                let body_start = src[pos..].find('{').unwrap() + pos + 1;
                let body_end = src[body_start..].find('}').unwrap() + body_start;
                &src[body_start..body_end]
            })
            .unwrap();
        assert!(
            mode_body.contains("hb1.background: red"),
            "mode body: {}",
            mode_body
        );
        assert!(!mode_body.contains("root.background"), "should not use root prefix");

        let after = delete_object_mode(&doc3.source, "hb1", 1);
        let modes_after = parse_object_modes_from_source(&after);
        assert!(
            !modes_after.contains_key("hb1"),
            "hb1 mode should be deleted, remaining: {:?}",
            modes_after
        );
    }

    #[test]
    fn add_object_mode_on_layout_without_element_id() {
        let src = r#"import { VerticalBox } from "std-widgets.slint";
export component AppWindow inherits Window {
    VerticalBox {
    }
}
"#;
        let doc = crate::ast::parser::parse_document(src);
        let vb = &doc.root.as_ref().unwrap().children[0];
        assert!(vb.element_id.is_none());
        let nid = vb.node_id;
        let generated = next_unique_element_id(&doc, &vb.element_type);
        let renamed_src = rename_element_id(&doc, nid, &generated);
        let doc2 = crate::ast::parser::parse_document(&renamed_src);
        let vb2 = doc2.find_node(nid).unwrap();
        assert_eq!(vb2.element_id.as_deref(), Some(generated.as_str()));

        let after = add_object_mode(&doc2, &generated, "expanded", 1);
        let modes = parse_object_modes_from_source(&after);
        assert_eq!(
            modes.get(&generated).cloned(),
            Some(vec!["Default".to_string(), "expanded".to_string()])
        );
    }
}
