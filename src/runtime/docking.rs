use crate::project::settings::{DesignerSettings, SavedDockGroup};
use crate::{DockGroup, FloatingPanel, MainWindow};
use slint::{ComponentHandle, Model, ModelRc, VecModel};
pub fn is_panel_docked(m: &MainWindow, panel: &str) -> bool {
    let models = [
        m.get_left_groups(),
        m.get_right_groups(),
        m.get_top_groups(),
        m.get_bottom_groups(),
    ];
    for model in models {
        for i in 0..model.row_count() {
            if let Some(grp) = model.row_data(i) {
                for ti in 0..grp.tabs.row_count() {
                    if grp.tabs.row_data(ti).as_deref() == Some(panel) {
                        return true;
                    }
                }
            }
        }
    }
    false
}
pub fn sync_windows_menu_state(m: &MainWindow, floating: &[FloatingPanel]) {
    let is_open = |name: &str| {
        is_panel_docked(m, name)
            || floating
                .iter()
                .any(|w| w.get_panel_title().as_str() == name && w.window().is_visible())
    };
    m.set_win_widget_box_open(is_open("WIDGET BOX"));
    m.set_win_resource_browser_open(is_open("RESOURCE BROWSER"));
    m.set_win_object_inspector_open(is_open("OBJECT INSPECTOR"));
    m.set_win_property_editor_open(is_open("PROPERTY EDITOR"));
    m.set_win_code_editor_open(is_open("CODE EDITOR"));
    m.set_win_states_open(is_open("SLOTS & STATES"));
    m.set_win_diagnostics_open(is_open("DIAGNOSTICS"));
}
#[derive(Debug, Clone)]
pub struct DockDropTarget {
    pub zone: String,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub label: String,
}
pub fn compute_pane_dock_target(
    m: &MainWindow,
    rel_x: f32,
    rel_y: f32,
    allow_float: bool,
) -> DockDropTarget {
    let sz = m.window().size();
    let sf = m.window().scale_factor().max(1.0);
    let win_w = (sz.width as f32 / sf).max(1.0);
    let win_h = (sz.height as f32 / sf).max(1.0);
    if rel_x < 0.0 || rel_y < 0.0 || rel_x > win_w || rel_y > win_h {
        return DockDropTarget {
            zone: if allow_float { "float".into() } else { "".into() },
            x: 0.0,
            y: 0.0,
            w: 0.0,
            h: 0.0,
            label: "Release to Float Window".into(),
        };
    }
    let top_bar = 34.0;
    let bot_bar = 24.0;
    let content_h = (win_h - top_bar - bot_bar).max(1.0);
    let l_cnt = m.get_left_groups().row_count();
    let r_cnt = m.get_right_groups().row_count();
    let t_cnt = m.get_top_groups().row_count();
    let b_cnt = if m.get_show_bottom_dock() {
        m.get_bottom_groups().row_count()
    } else {
        0
    };
    let left_w = if l_cnt > 0 { m.get_left_dock_width().max(180.0) } else { 0.0 };
    let right_w = if r_cnt > 0 { m.get_right_dock_width().max(220.0) } else { 0.0 };
    let center_x = left_w;
    let center_w = (win_w - left_w - right_w).max(1.0);
    let top_h = if t_cnt > 0 { m.get_top_dock_height().max(100.0) } else { 0.0 };
    let bot_h = if b_cnt > 0 { m.get_bottom_dock_height().max(100.0) } else { 0.0 };
    let canvas_y = top_bar + top_h;
    let canvas_h = (content_h - top_h - bot_h).max(1.0);
    let mut panes: Vec<(&str, usize, f32, f32, f32, f32)> = Vec::new();
    let collect_2d_vertical = |model: &ModelRc<DockGroup>, side: &'static str, base_x: f32, total_w: f32, out: &mut Vec<(&'static str, usize, f32, f32, f32, f32)>| {
        let mut strips: Vec<i32> = (0..model.row_count())
            .filter_map(|i| model.row_data(i).map(|g| g.strip))
            .collect();
        strips.sort_unstable();
        strips.dedup();
        let sc = strips.len().max(1) as f32;
        let sw = total_w / sc;
        for (si, &s) in strips.iter().enumerate() {
            let in_strip: Vec<usize> = (0..model.row_count())
                .filter(|&i| model.row_data(i).map(|g| g.strip == s).unwrap_or(false))
                .collect();
            let ph = content_h / in_strip.len().max(1) as f32;
            for (ri, &gidx) in in_strip.iter().enumerate() {
                out.push((side, gidx, base_x + si as f32 * sw, top_bar + ri as f32 * ph, sw, ph));
            }
        }
    };
    let collect_2d_horizontal = |model: &ModelRc<DockGroup>, side: &'static str, base_y: f32, total_h: f32, out: &mut Vec<(&'static str, usize, f32, f32, f32, f32)>| {
        let mut strips: Vec<i32> = (0..model.row_count())
            .filter_map(|i| model.row_data(i).map(|g| g.strip))
            .collect();
        strips.sort_unstable();
        strips.dedup();
        let sc = strips.len().max(1) as f32;
        let sh = total_h / sc;
        for (si, &s) in strips.iter().enumerate() {
            let in_strip: Vec<usize> = (0..model.row_count())
                .filter(|&i| model.row_data(i).map(|g| g.strip == s).unwrap_or(false))
                .collect();
            let pw = center_w / in_strip.len().max(1) as f32;
            for (ci, &gidx) in in_strip.iter().enumerate() {
                out.push((side, gidx, center_x + ci as f32 * pw, base_y + si as f32 * sh, pw, sh));
            }
        }
    };
    if l_cnt > 0 {
        collect_2d_vertical(&m.get_left_groups(), "left", 0.0, left_w, &mut panes);
    }
    if r_cnt > 0 {
        collect_2d_vertical(&m.get_right_groups(), "right", win_w - right_w, right_w, &mut panes);
    }
    if t_cnt > 0 {
        collect_2d_horizontal(&m.get_top_groups(), "top", top_bar, top_h, &mut panes);
    }
    if b_cnt > 0 {
        collect_2d_horizontal(&m.get_bottom_groups(), "bottom", win_h - bot_bar - bot_h, bot_h, &mut panes);
    }
    panes.push(("canvas", 0, center_x, canvas_y, center_w, canvas_h));
    for (side, gidx, px, py, pw, ph) in panes {
        if rel_x >= px && rel_x <= px + pw && rel_y >= py && rel_y <= py + ph {
            let lx = ((rel_x - px) / pw.max(1.0)).clamp(0.0, 1.0);
            let ly = ((rel_y - py) / ph.max(1.0)).clamp(0.0, 1.0);
            let d_left = lx;
            let d_right = 1.0 - lx;
            let d_top = ly;
            let d_bottom = 1.0 - ly;
            let min_d = d_left.min(d_right).min(d_top).min(d_bottom);
            let edge_thresh = if side == "canvas" { 0.22 } else { 0.26 };
            if min_d < edge_thresh {
                let (dir, ox, oy, ow, oh, lbl) = if (min_d - d_left).abs() < 1e-4 {
                    ("left", px, py, pw * 0.5, ph, "Dock Left")
                } else if (min_d - d_right).abs() < 1e-4 {
                    ("right", px + pw * 0.5, py, pw * 0.5, ph, "Dock Right")
                } else if (min_d - d_top).abs() < 1e-4 {
                    ("top", px, py, pw, ph * 0.5, "Dock Top")
                } else {
                    ("bottom", px, py + ph * 0.5, pw, ph * 0.5, "Dock Bottom")
                };
                return DockDropTarget {
                    zone: format!("pane:{side}:{gidx}:{dir}"),
                    x: ox,
                    y: oy,
                    w: ow,
                    h: oh,
                    label: lbl.into(),
                };
            } else if side != "canvas" {
                return DockDropTarget {
                    zone: format!("pane:{side}:{gidx}:tab"),
                    x: px,
                    y: py,
                    w: pw,
                    h: ph,
                    label: "Tab into Pane".into(),
                };
            } else if allow_float {
                return DockDropTarget {
                    zone: "float".into(),
                    x: 0.0,
                    y: 0.0,
                    w: 0.0,
                    h: 0.0,
                    label: "Release to Float Window".into(),
                };
            }
        }
    }
    DockDropTarget {
        zone: if allow_float { "float".into() } else { "".into() },
        x: 0.0,
        y: 0.0,
        w: 0.0,
        h: 0.0,
        label: "Release to Float Window".into(),
    }
}
pub fn make_group(tabs: &[&str], active_tab: i32) -> DockGroup {
    let items: Vec<slint::SharedString> = tabs.iter().map(|s| (*s).into()).collect();
    DockGroup {
        tabs: ModelRc::new(VecModel::from(items)),
        active_tab,
        strip: 0,
    }
}
fn unique_strips(model: &ModelRc<DockGroup>) -> ModelRc<i32> {
    let mut strips: Vec<i32> = (0..model.row_count())
        .filter_map(|i| model.row_data(i).map(|g| g.strip))
        .collect();
    strips.sort_unstable();
    strips.dedup();
    if strips.is_empty() {
        strips.push(0);
    }
    ModelRc::new(VecModel::from(strips))
}
pub fn sync_dock_strips(m: &MainWindow) {
    m.set_left_strips(unique_strips(&m.get_left_groups()));
    m.set_right_strips(unique_strips(&m.get_right_groups()));
    m.set_top_strips(unique_strips(&m.get_top_groups()));
    m.set_bottom_strips(unique_strips(&m.get_bottom_groups()));
}
pub fn apply_saved_dock_groups(m: &MainWindow, settings: &DesignerSettings) {
    let to_model = |groups: &[SavedDockGroup]| -> ModelRc<DockGroup> {
        let items: Vec<DockGroup> = groups
            .iter()
            .map(|g| {
                let tabs: Vec<slint::SharedString> =
                    g.tabs.iter().map(|t| t.as_str().into()).collect();
                DockGroup {
                    tabs: ModelRc::new(VecModel::from(tabs)),
                    active_tab: g.active_tab,
                    strip: g.strip,
                }
            })
            .collect();
        ModelRc::new(VecModel::from(items))
    };
    m.set_left_groups(to_model(&settings.left_groups));
    m.set_right_groups(to_model(&settings.right_groups));
    m.set_top_groups(to_model(&settings.top_groups));
    m.set_bottom_groups(to_model(&settings.bottom_groups));
    sync_dock_strips(m);
}
pub fn collect_saved_dock_groups(model: &ModelRc<DockGroup>) -> Vec<SavedDockGroup> {
    let mut out = Vec::new();
    for i in 0..model.row_count() {
        if let Some(g) = model.row_data(i) {
            let tabs: Vec<String> = (0..g.tabs.row_count())
                .filter_map(|ti| g.tabs.row_data(ti).map(|s| s.to_string()))
                .collect();
            if !tabs.is_empty() {
                out.push(SavedDockGroup {
                    tabs,
                    active_tab: g.active_tab,
                    strip: g.strip,
                });
            }
        }
    }
    out
}
pub fn remove_panel_from_groups(model: ModelRc<DockGroup>, panel: &str) -> ModelRc<DockGroup> {
    let mut out = Vec::new();
    for i in 0..model.row_count() {
        if let Some(grp) = model.row_data(i) {
            let tabs: Vec<slint::SharedString> = (0..grp.tabs.row_count())
                .filter_map(|ti| grp.tabs.row_data(ti))
                .filter(|t| t.as_str() != panel)
                .collect();
            if !tabs.is_empty() {
                let max_idx = (tabs.len() - 1) as i32;
                out.push(DockGroup {
                    tabs: ModelRc::new(VecModel::from(tabs)),
                    active_tab: grp.active_tab.clamp(0, max_idx),
                    strip: grp.strip,
                });
            }
        }
    }
    ModelRc::new(VecModel::from(out))
}
pub fn add_split_group(model: ModelRc<DockGroup>, panel: &str) -> ModelRc<DockGroup> {
    let mut out: Vec<DockGroup> = (0..model.row_count()).filter_map(|i| model.row_data(i)).collect();
    out.push(make_group(&[panel], 0));
    ModelRc::new(VecModel::from(out))
}
pub fn add_to_tab_group(model: ModelRc<DockGroup>, panel: &str) -> ModelRc<DockGroup> {
    let mut out: Vec<DockGroup> = (0..model.row_count()).filter_map(|i| model.row_data(i)).collect();
    if let Some(last) = out.last_mut() {
        let mut tabs: Vec<slint::SharedString> = (0..last.tabs.row_count())
            .filter_map(|ti| last.tabs.row_data(ti))
            .collect();
        tabs.push(panel.into());
        let active = (tabs.len() - 1) as i32;
        *last = DockGroup {
            tabs: ModelRc::new(VecModel::from(tabs)),
            active_tab: active,
            strip: last.strip,
        };
    } else {
        out.push(make_group(&[panel], 0));
    }
    ModelRc::new(VecModel::from(out))
}
pub fn set_group_active_tab(m: &MainWindow, side: &str, group_idx: usize, tab_idx: usize) {
    let model = match side {
        "left" => m.get_left_groups(),
        "right" => m.get_right_groups(),
        "top" => m.get_top_groups(),
        "bottom" => m.get_bottom_groups(),
        _ => return,
    };
    let mut out: Vec<DockGroup> = (0..model.row_count()).filter_map(|i| model.row_data(i)).collect();
    if let Some(grp) = out.get_mut(group_idx) {
        grp.active_tab = tab_idx as i32;
    }
    let next = ModelRc::new(VecModel::from(out));
    match side {
        "left" => m.set_left_groups(next),
        "right" => m.set_right_groups(next),
        "top" => m.set_top_groups(next),
        "bottom" => m.set_bottom_groups(next),
        _ => {}
    }
}
pub fn clear_panel_from_slots(m: &MainWindow, panel: &str) {
    m.set_left_groups(remove_panel_from_groups(m.get_left_groups(), panel));
    m.set_right_groups(remove_panel_from_groups(m.get_right_groups(), panel));
    m.set_top_groups(remove_panel_from_groups(m.get_top_groups(), panel));
    m.set_bottom_groups(remove_panel_from_groups(m.get_bottom_groups(), panel));
    sync_dock_strips(m);
}
pub fn place_panel_in_first_empty_slot(m: &MainWindow, panel: &str) {
    assign_panel_to_slot(m, "split:left", panel);
}
fn insert_group_in_strip(model: ModelRc<DockGroup>, idx: usize, strip: i32, panel: &str) -> ModelRc<DockGroup> {
    let mut out: Vec<DockGroup> = (0..model.row_count()).filter_map(|i| model.row_data(i)).collect();
    let pos = idx.min(out.len());
    let mut grp = make_group(&[panel], 0);
    grp.strip = strip;
    out.insert(pos, grp);
    ModelRc::new(VecModel::from(out))
}
fn insert_new_strip(model: ModelRc<DockGroup>, target_strip: i32, after: bool, panel: &str) -> ModelRc<DockGroup> {
    let mut out: Vec<DockGroup> = (0..model.row_count()).filter_map(|i| model.row_data(i)).collect();
    let new_strip = if after { target_strip + 1 } else { target_strip };
    for g in &mut out {
        if g.strip >= new_strip {
            g.strip += 1;
        }
    }
    let mut grp = make_group(&[panel], 0);
    grp.strip = new_strip;
    out.push(grp);
    ModelRc::new(VecModel::from(out))
}
fn add_tab_to_group_at(model: ModelRc<DockGroup>, idx: usize, panel: &str) -> ModelRc<DockGroup> {
    let mut out: Vec<DockGroup> = (0..model.row_count()).filter_map(|i| model.row_data(i)).collect();
    if let Some(grp) = out.get_mut(idx) {
        let mut tabs: Vec<slint::SharedString> = (0..grp.tabs.row_count())
            .filter_map(|ti| grp.tabs.row_data(ti))
            .collect();
        tabs.push(panel.into());
        let active = (tabs.len() - 1) as i32;
        *grp = DockGroup {
            tabs: ModelRc::new(VecModel::from(tabs)),
            active_tab: active,
            strip: grp.strip,
        };
    } else {
        out.push(make_group(&[panel], 0));
    }
    ModelRc::new(VecModel::from(out))
}
fn count_sole_groups_before(model: &ModelRc<DockGroup>, panel: &str, before_idx: usize) -> usize {
    let mut removed = 0;
    for i in 0..before_idx.min(model.row_count()) {
        if let Some(grp) = model.row_data(i) {
            let remaining = (0..grp.tabs.row_count())
                .filter_map(|ti| grp.tabs.row_data(ti))
                .filter(|t| t.as_str() != panel)
                .count();
            if remaining == 0 {
                removed += 1;
            }
        }
    }
    removed
}
pub fn assign_panel_to_slot(m: &MainWindow, zone: &str, panel: &str) {
    let adjusted_gidx = if let Some(rest) = zone.strip_prefix("pane:") {
        let parts: Vec<&str> = rest.split(':').collect();
        if parts.len() == 3 {
            let side = parts[0];
            let gidx = parts[1].parse::<usize>().unwrap_or(0);
            let shift = match side {
                "left" => count_sole_groups_before(&m.get_left_groups(), panel, gidx),
                "right" => count_sole_groups_before(&m.get_right_groups(), panel, gidx),
                "top" => count_sole_groups_before(&m.get_top_groups(), panel, gidx),
                "bottom" => count_sole_groups_before(&m.get_bottom_groups(), panel, gidx),
                _ => 0,
            };
            Some(gidx.saturating_sub(shift))
        } else {
            None
        }
    } else {
        None
    };
    clear_panel_from_slots(m, panel);
    if let Some(rest) = zone.strip_prefix("pane:") {
        let parts: Vec<&str> = rest.split(':').collect();
        if parts.len() == 3 {
            let side = parts[0];
            let gidx = adjusted_gidx.unwrap_or(0);
            let dir = parts[2];
            if dir == "tab" {
                match side {
                    "left" => m.set_left_groups(add_tab_to_group_at(m.get_left_groups(), gidx, panel)),
                    "right" => m.set_right_groups(add_tab_to_group_at(m.get_right_groups(), gidx, panel)),
                    "top" => m.set_top_groups(add_tab_to_group_at(m.get_top_groups(), gidx, panel)),
                    "bottom" => {
                        m.set_bottom_groups(add_tab_to_group_at(m.get_bottom_groups(), gidx, panel));
                        m.set_show_bottom_dock(true);
                    }
                    _ => {}
                }
                sync_dock_strips(m);
                return;
            }
            if side == "canvas" {
                match dir {
                    "left" => m.set_left_groups(add_split_group(m.get_left_groups(), panel)),
                    "right" => m.set_right_groups(add_split_group(m.get_right_groups(), panel)),
                    "top" => m.set_top_groups(add_split_group(m.get_top_groups(), panel)),
                    "bottom" => {
                        m.set_bottom_groups(add_split_group(m.get_bottom_groups(), panel));
                        m.set_show_bottom_dock(true);
                    }
                    _ => {}
                }
                sync_dock_strips(m);
                return;
            }
            let target_strip = match side {
                "left" => m.get_left_groups().row_data(gidx).map(|g| g.strip).unwrap_or(0),
                "right" => m.get_right_groups().row_data(gidx).map(|g| g.strip).unwrap_or(0),
                "top" => m.get_top_groups().row_data(gidx).map(|g| g.strip).unwrap_or(0),
                "bottom" => m.get_bottom_groups().row_data(gidx).map(|g| g.strip).unwrap_or(0),
                _ => 0,
            };
            match (side, dir) {
                ("left", "top") => m.set_left_groups(insert_group_in_strip(m.get_left_groups(), gidx, target_strip, panel)),
                ("left", "bottom") => m.set_left_groups(insert_group_in_strip(m.get_left_groups(), gidx + 1, target_strip, panel)),
                ("left", "left") => {
                    m.set_left_groups(insert_new_strip(m.get_left_groups(), target_strip, false, panel));
                    if m.get_left_dock_width() < 440.0 {
                        m.set_left_dock_width(480.0);
                    }
                }
                ("left", "right") => {
                    m.set_left_groups(insert_new_strip(m.get_left_groups(), target_strip, true, panel));
                    if m.get_left_dock_width() < 440.0 {
                        m.set_left_dock_width(480.0);
                    }
                }
                ("right", "top") => m.set_right_groups(insert_group_in_strip(m.get_right_groups(), gidx, target_strip, panel)),
                ("right", "bottom") => m.set_right_groups(insert_group_in_strip(m.get_right_groups(), gidx + 1, target_strip, panel)),
                ("right", "left") => {
                    m.set_right_groups(insert_new_strip(m.get_right_groups(), target_strip, false, panel));
                    if m.get_right_dock_width() < 460.0 {
                        m.set_right_dock_width(500.0);
                    }
                }
                ("right", "right") => {
                    m.set_right_groups(insert_new_strip(m.get_right_groups(), target_strip, true, panel));
                    if m.get_right_dock_width() < 460.0 {
                        m.set_right_dock_width(500.0);
                    }
                }
                ("top", "left") => m.set_top_groups(insert_group_in_strip(m.get_top_groups(), gidx, target_strip, panel)),
                ("top", "right") => m.set_top_groups(insert_group_in_strip(m.get_top_groups(), gidx + 1, target_strip, panel)),
                ("top", "top") => {
                    m.set_top_groups(insert_new_strip(m.get_top_groups(), target_strip, false, panel));
                    if m.get_top_dock_height() < 260.0 {
                        m.set_top_dock_height(280.0);
                    }
                }
                ("top", "bottom") => {
                    m.set_top_groups(insert_new_strip(m.get_top_groups(), target_strip, true, panel));
                    if m.get_top_dock_height() < 260.0 {
                        m.set_top_dock_height(280.0);
                    }
                }
                ("bottom", "left") => {
                    m.set_bottom_groups(insert_group_in_strip(m.get_bottom_groups(), gidx, target_strip, panel));
                    m.set_show_bottom_dock(true);
                }
                ("bottom", "right") => {
                    m.set_bottom_groups(insert_group_in_strip(m.get_bottom_groups(), gidx + 1, target_strip, panel));
                    m.set_show_bottom_dock(true);
                }
                ("bottom", "top") => {
                    m.set_bottom_groups(insert_new_strip(m.get_bottom_groups(), target_strip, false, panel));
                    m.set_show_bottom_dock(true);
                    if m.get_bottom_dock_height() < 260.0 {
                        m.set_bottom_dock_height(280.0);
                    }
                }
                ("bottom", "bottom") => {
                    m.set_bottom_groups(insert_new_strip(m.get_bottom_groups(), target_strip, true, panel));
                    m.set_show_bottom_dock(true);
                    if m.get_bottom_dock_height() < 260.0 {
                        m.set_bottom_dock_height(280.0);
                    }
                }
                _ => {}
            }
            sync_dock_strips(m);
            return;
        }
    }
    match zone {
        "split:left" => m.set_left_groups(add_split_group(m.get_left_groups(), panel)),
        "tab:left" => m.set_left_groups(add_to_tab_group(m.get_left_groups(), panel)),
        "split:right" => m.set_right_groups(add_split_group(m.get_right_groups(), panel)),
        "tab:right" => m.set_right_groups(add_to_tab_group(m.get_right_groups(), panel)),
        "split:top" => m.set_top_groups(add_split_group(m.get_top_groups(), panel)),
        "tab:top" => m.set_top_groups(add_to_tab_group(m.get_top_groups(), panel)),
        "split:bottom" => {
            m.set_bottom_groups(add_split_group(m.get_bottom_groups(), panel));
            m.set_show_bottom_dock(true);
        }
        "tab:bottom" => {
            m.set_bottom_groups(add_to_tab_group(m.get_bottom_groups(), panel));
            m.set_show_bottom_dock(true);
        }
        _ => m.set_left_groups(add_split_group(m.get_left_groups(), panel)),
    }
    sync_dock_strips(m);
}
