use crate::{MainWindow, PaletteRoleRow};
use slint::{Color, ComponentHandle, Model, ModelRc, VecModel};
use std::rc::Rc;

pub fn default_palette_roles_rust() -> Vec<PaletteRoleRow> {
    vec![
        PaletteRoleRow {
            role: "Window".into(),
            active_color: Color::from_rgb_u8(24, 24, 27),
            inactive_color: Color::from_rgb_u8(27, 27, 30),
            disabled_color: Color::from_rgb_u8(20, 20, 22),
        },
        PaletteRoleRow {
            role: "WindowText".into(),
            active_color: Color::from_rgb_u8(234, 234, 239),
            inactive_color: Color::from_rgb_u8(161, 161, 170),
            disabled_color: Color::from_rgb_u8(98, 98, 107),
        },
        PaletteRoleRow {
            role: "Base".into(),
            active_color: Color::from_rgb_u8(35, 35, 39),
            inactive_color: Color::from_rgb_u8(31, 31, 35),
            disabled_color: Color::from_rgb_u8(24, 24, 27),
        },
        PaletteRoleRow {
            role: "Text".into(),
            active_color: Color::from_rgb_u8(234, 234, 239),
            inactive_color: Color::from_rgb_u8(161, 161, 170),
            disabled_color: Color::from_rgb_u8(98, 98, 107),
        },
        PaletteRoleRow {
            role: "Button".into(),
            active_color: Color::from_rgb_u8(46, 46, 52),
            inactive_color: Color::from_rgb_u8(38, 38, 43),
            disabled_color: Color::from_rgb_u8(30, 30, 34),
        },
        PaletteRoleRow {
            role: "ButtonText".into(),
            active_color: Color::from_rgb_u8(234, 234, 239),
            inactive_color: Color::from_rgb_u8(161, 161, 170),
            disabled_color: Color::from_rgb_u8(98, 98, 107),
        },
        PaletteRoleRow {
            role: "Highlight".into(),
            active_color: Color::from_rgb_u8(58, 58, 66),
            inactive_color: Color::from_rgb_u8(46, 46, 52),
            disabled_color: Color::from_rgb_u8(35, 35, 39),
        },
    ]
}

pub fn rgb_to_hsv(r: f32, g: f32, b: f32) -> (f32, f32, f32) {
    let r = r / 255.0;
    let g = g / 255.0;
    let b = b / 255.0;
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let delta = max - min;
    let h = if delta < 1e-5 {
        0.0
    } else if (max - r).abs() < 1e-5 {
        60.0 * (((g - b) / delta).rem_euclid(6.0))
    } else if (max - g).abs() < 1e-5 {
        60.0 * (((b - r) / delta) + 2.0)
    } else {
        60.0 * (((r - g) / delta) + 4.0)
    };
    let s = if max < 1e-5 { 0.0 } else { delta / max };
    (h, s, max)
}

pub fn hsv_to_rgb(h: f32, s: f32, v: f32) -> (f32, f32, f32) {
    let c = v * s;
    let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
    let m = v - c;
    let (r1, g1, b1) = match (h.rem_euclid(360.0) / 60.0) as i32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    ((r1 + m) * 255.0, (g1 + m) * 255.0, (b1 + m) * 255.0)
}

pub fn rgb_to_hsl(r: f32, g: f32, b: f32) -> (f32, f32, f32) {
    let rf = r / 255.0;
    let gf = g / 255.0;
    let bf = b / 255.0;
    let max = rf.max(gf).max(bf);
    let min = rf.min(gf).min(bf);
    let l = (max + min) * 0.5;
    let d = max - min;
    if d < 1e-5 {
        return (0.0, 0.0, l);
    }
    let s = d / (1.0 - (2.0 * l - 1.0).abs()).max(1e-5);
    let h = if (max - rf).abs() < 1e-5 {
        60.0 * (((gf - bf) / d).rem_euclid(6.0))
    } else if (max - gf).abs() < 1e-5 {
        60.0 * (((bf - rf) / d) + 2.0)
    } else {
        60.0 * (((rf - gf) / d) + 4.0)
    };
    (h, s.clamp(0.0, 1.0), l.clamp(0.0, 1.0))
}

pub fn hsl_to_color(h: f32, s: f32, l: f32) -> Color {
    let s = s.clamp(0.0, 1.0);
    let l = l.clamp(0.0, 1.0);
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let x = c * (1.0 - ((h.rem_euclid(360.0) / 60.0) % 2.0 - 1.0).abs());
    let m = l - c * 0.5;
    let (r1, g1, b1) = match (h.rem_euclid(360.0) / 60.0) as i32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    Color::from_rgb_u8(
        ((r1 + m) * 255.0).round().clamp(0.0, 255.0) as u8,
        ((g1 + m) * 255.0).round().clamp(0.0, 255.0) as u8,
        ((b1 + m) * 255.0).round().clamp(0.0, 255.0) as u8,
    )
}

pub fn relative_luminance(r: f32, g: f32, b: f32) -> f32 {
    let lin = |c: f32| {
        let cs = (c / 255.0).clamp(0.0, 1.0);
        if cs <= 0.03928 { cs / 12.92 } else { ((cs + 0.055) / 1.055).powf(2.4) }
    };
    0.2126 * lin(r) + 0.7152 * lin(g) + 0.0722 * lin(b)
}

pub fn generate_harmonious_roles(r: f32, g: f32, b: f32) -> (bool, Vec<PaletteRoleRow>) {
    let (h, s, l) = rgb_to_hsl(r, g, b);
    let is_light = relative_luminance(r, g, b) > 0.179 || l > 0.52;
    let is_dark = !is_light;
    let accent_h = if s < 0.08 { 217.0 } else { h };
    let accent_s = if s < 0.08 { 0.88 } else { s.clamp(0.50, 0.88) };

    let rows = if is_dark {
        let win_l = l.clamp(0.04, 0.24);
        let base_l = (win_l + 0.05).min(0.30);
        let btn_l = (win_l + 0.10).min(0.38);
        let fg_s = (s * 0.15).min(0.12);
        vec![
            PaletteRoleRow {
                role: "Window".into(),
                active_color: hsl_to_color(h, s, win_l),
                inactive_color: hsl_to_color(h, s * 0.9, (win_l + 0.02).min(0.28)),
                disabled_color: hsl_to_color(h, s * 0.7, (win_l - 0.02).max(0.03)),
            },
            PaletteRoleRow {
                role: "WindowText".into(),
                active_color: hsl_to_color(h, fg_s, 0.93),
                inactive_color: hsl_to_color(h, fg_s, 0.68),
                disabled_color: hsl_to_color(h, fg_s, 0.42),
            },
            PaletteRoleRow {
                role: "Base".into(),
                active_color: hsl_to_color(h, s * 0.95, base_l),
                inactive_color: hsl_to_color(h, s * 0.9, (base_l - 0.02).max(0.05)),
                disabled_color: hsl_to_color(h, s * 0.75, win_l),
            },
            PaletteRoleRow {
                role: "Text".into(),
                active_color: hsl_to_color(h, fg_s, 0.93),
                inactive_color: hsl_to_color(h, fg_s, 0.68),
                disabled_color: hsl_to_color(h, fg_s, 0.42),
            },
            PaletteRoleRow {
                role: "Button".into(),
                active_color: hsl_to_color(h, s * 0.90, btn_l),
                inactive_color: hsl_to_color(h, s * 0.85, (btn_l - 0.03).max(0.08)),
                disabled_color: hsl_to_color(h, s * 0.70, (btn_l - 0.06).max(0.06)),
            },
            PaletteRoleRow {
                role: "ButtonText".into(),
                active_color: hsl_to_color(h, fg_s, 0.95),
                inactive_color: hsl_to_color(h, fg_s, 0.70),
                disabled_color: hsl_to_color(h, fg_s, 0.44),
            },
            PaletteRoleRow {
                role: "Highlight".into(),
                active_color: hsl_to_color(accent_h, accent_s, 0.56),
                inactive_color: hsl_to_color(accent_h, accent_s * 0.7, 0.44),
                disabled_color: hsl_to_color(accent_h, accent_s * 0.4, 0.32),
            },
        ]
    } else {
        let win_l = l.clamp(0.84, 0.98);
        let base_l = (win_l + 0.03).min(0.99);
        let btn_l = (win_l - 0.07).max(0.76);
        let fg_s = (s * 0.20).min(0.16);
        vec![
            PaletteRoleRow {
                role: "Window".into(),
                active_color: hsl_to_color(h, s, win_l),
                inactive_color: hsl_to_color(h, s * 0.9, (win_l - 0.02).max(0.80)),
                disabled_color: hsl_to_color(h, s * 0.7, (win_l - 0.04).max(0.78)),
            },
            PaletteRoleRow {
                role: "WindowText".into(),
                active_color: hsl_to_color(h, fg_s, 0.10),
                inactive_color: hsl_to_color(h, fg_s, 0.34),
                disabled_color: hsl_to_color(h, fg_s, 0.58),
            },
            PaletteRoleRow {
                role: "Base".into(),
                active_color: hsl_to_color(h, s * 0.85, base_l),
                inactive_color: hsl_to_color(h, s * 0.80, win_l),
                disabled_color: hsl_to_color(h, s * 0.65, (win_l - 0.03).max(0.78)),
            },
            PaletteRoleRow {
                role: "Text".into(),
                active_color: hsl_to_color(h, fg_s, 0.10),
                inactive_color: hsl_to_color(h, fg_s, 0.34),
                disabled_color: hsl_to_color(h, fg_s, 0.58),
            },
            PaletteRoleRow {
                role: "Button".into(),
                active_color: hsl_to_color(h, s * 0.85, btn_l),
                inactive_color: hsl_to_color(h, s * 0.75, (btn_l + 0.03).min(0.94)),
                disabled_color: hsl_to_color(h, s * 0.60, (btn_l + 0.05).min(0.95)),
            },
            PaletteRoleRow {
                role: "ButtonText".into(),
                active_color: hsl_to_color(h, fg_s, 0.10),
                inactive_color: hsl_to_color(h, fg_s, 0.34),
                disabled_color: hsl_to_color(h, fg_s, 0.58),
            },
            PaletteRoleRow {
                role: "Highlight".into(),
                active_color: hsl_to_color(accent_h, accent_s, 0.46),
                inactive_color: hsl_to_color(accent_h, accent_s * 0.7, 0.58),
                disabled_color: hsl_to_color(accent_h, accent_s * 0.4, 0.70),
            },
        ]
    };
    (is_dark, rows)
}

pub fn format_readout(fmt: i32, r: u8, g: u8, b: u8, h: f32, s: f32, v: f32) -> String {
    match fmt {
        1 => format!("rgb({r}, {g}, {b})"),
        2 => {
            let rf = r as f32 / 255.0;
            let gf = g as f32 / 255.0;
            let bf = b as f32 / 255.0;
            let max = rf.max(gf).max(bf);
            let min = rf.min(gf).min(bf);
            let l = (max + min) * 0.5;
            let d = max - min;
            let sl = if d < 1e-5 { 0.0 } else { d / (1.0 - (2.0 * l - 1.0).abs()) };
            format!("hsl({:.0}, {:.0}%, {:.0}%)", h, sl * 100.0, l * 100.0)
        }
        3 => format!("hsv({:.0}, {:.0}%, {:.0}%)", h, s * 100.0, v * 100.0),
        _ => format!("#{r:02X}{g:02X}{b:02X}"),
    }
}

pub fn sync_color_to_ui_and_model(
    ui: &MainWindow,
    model: &VecModel<PaletteRoleRow>,
    r: f32,
    g: f32,
    b: f32,
    h: f32,
    s: f32,
    v: f32,
) {
    let ru = r.round().clamp(0.0, 255.0) as u8;
    let gu = g.round().clamp(0.0, 255.0) as u8;
    let bu = b.round().clamp(0.0, 255.0) as u8;
    ui.set_palette_red(ru as f32);
    ui.set_palette_green(gu as f32);
    ui.set_palette_blue(bu as f32);
    ui.set_palette_hue(h);
    ui.set_palette_sat(s);
    ui.set_palette_val(v);
    ui.set_palette_hex(format!("#{ru:02X}{gu:02X}{bu:02X}").into());
    ui.set_palette_readout(
        format_readout(ui.get_palette_color_format(), ru, gu, bu, h, s, v).into(),
    );

    let idx = ui.get_palette_selected_role() as usize;
    if let Some(mut row) = model.row_data(idx) {
        let color = Color::from_rgb_u8(ru, gu, bu);
        match ui.get_palette_state_tab() {
            1 => row.inactive_color = color,
            2 => row.disabled_color = color,
            _ => row.active_color = color,
        }
        model.set_row_data(idx, row);
    }
    if ui.get_show_palette_editor() {
        ui.invoke_system_theme_changed(ui.get_palette_dark_mode());
    }
}

pub fn apply_harmonious_roles(
    ui: &MainWindow,
    model: &Rc<VecModel<PaletteRoleRow>>,
    base_r: f32,
    base_g: f32,
    base_b: f32,
    is_dark: bool,
) {
    let (_, new_rows) = generate_harmonious_roles(base_r, base_g, base_b);
    for (i, row) in new_rows.into_iter().enumerate() {
        model.set_row_data(i, row);
    }
    let sel = ui.get_palette_selected_role() as usize;
    if let Some(sel) = model.row_data(sel) {
        let c = sel.active_color;
        let (hh, ss, vv) = rgb_to_hsv(c.red() as f32, c.green() as f32, c.blue() as f32);
        sync_color_to_ui_and_model(ui, model, c.red() as f32, c.green() as f32, c.blue() as f32, hh, ss, vv);
    }
    ui.set_palette_dark_mode(is_dark);
    ui.invoke_system_theme_changed(is_dark);
}

pub fn setup_palette_editor(main_window: &MainWindow) -> Rc<VecModel<PaletteRoleRow>> {
    let existing = main_window.get_palette_roles();
    let mut existing_rows: Vec<PaletteRoleRow> = Vec::new();
    for i in 0..slint::Model::row_count(&existing) {
        if let Some(r) = slint::Model::row_data(&existing, i) {
            existing_rows.push(r);
        }
    }
    let roles_model: Rc<VecModel<PaletteRoleRow>> =
        if existing_rows.is_empty() { Rc::new(VecModel::from(default_palette_roles_rust())) }
        else { Rc::new(VecModel::from(existing_rows)) };
    main_window.set_palette_roles(ModelRc::from(roles_model.clone()));

    let ui_weak = main_window.as_weak();
    let rm = roles_model.clone();
    main_window.on_palette_role_or_state_selected(move |role_idx, state_tab| {
        if let Some(ui) = ui_weak.upgrade() {
            if let Some(row) = rm.row_data(role_idx as usize) {
                let c = match state_tab {
                    1 => row.inactive_color,
                    2 => row.disabled_color,
                    _ => row.active_color,
                };
                let (r, g, b) = (c.red() as f32, c.green() as f32, c.blue() as f32);
                let (h, s, v) = rgb_to_hsv(r, g, b);
                ui.set_palette_red(r);
                ui.set_palette_green(g);
                ui.set_palette_blue(b);
                ui.set_palette_hue(h);
                ui.set_palette_sat(s);
                ui.set_palette_val(v);
                ui.set_palette_hex(format!("#{:02X}{:02X}{:02X}", c.red(), c.green(), c.blue()).into());
                ui.set_palette_readout(
                    format_readout(
                        ui.get_palette_color_format(),
                        c.red(),
                        c.green(),
                        c.blue(),
                        h,
                        s,
                        v,
                    )
                    .into(),
                );
            }
        }
    });

    let ui_weak = main_window.as_weak();
    let rm = roles_model.clone();
    main_window.on_palette_rgb_changed(move |r, g, b| {
        if let Some(ui) = ui_weak.upgrade() {
            let (h, s, v) = rgb_to_hsv(r, g, b);
            sync_color_to_ui_and_model(&ui, &rm, r, g, b, h, s, v);
        }
    });

    let ui_weak = main_window.as_weak();
    let rm = roles_model.clone();
    main_window.on_palette_hsv_changed(move |h, s, v| {
        if let Some(ui) = ui_weak.upgrade() {
            let (r, g, b) = hsv_to_rgb(h, s, v);
            sync_color_to_ui_and_model(&ui, &rm, r, g, b, h, s, v);
        }
    });

    let ui_weak = main_window.as_weak();
    let rm = roles_model.clone();
    main_window.on_palette_hex_edited(move |hex| {
        let cleaned = hex.trim().trim_start_matches('#');
        if cleaned.len() == 6 {
            if let (Ok(r), Ok(g), Ok(b)) = (
                u8::from_str_radix(&cleaned[0..2], 16),
                u8::from_str_radix(&cleaned[2..4], 16),
                u8::from_str_radix(&cleaned[4..6], 16),
            ) {
                if let Some(ui) = ui_weak.upgrade() {
                    let (h, s, v) = rgb_to_hsv(r as f32, g as f32, b as f32);
                    sync_color_to_ui_and_model(
                        &ui, &rm, r as f32, g as f32, b as f32, h, s, v,
                    );
                }
            }
        }
    });

    let ui_weak = main_window.as_weak();
    main_window.on_palette_format_changed(move |fmt| {
        if let Some(ui) = ui_weak.upgrade() {
            let r = ui.get_palette_red().round().clamp(0.0, 255.0) as u8;
            let g = ui.get_palette_green().round().clamp(0.0, 255.0) as u8;
            let b = ui.get_palette_blue().round().clamp(0.0, 255.0) as u8;
            let h = ui.get_palette_hue();
            let s = ui.get_palette_sat();
            let v = ui.get_palette_val();
            ui.set_palette_readout(format_readout(fmt, r, g, b, h, s, v).into());
        }
    });

    let ui_weak = main_window.as_weak();
    let rm = roles_model.clone();
    main_window.on_palette_theme_toggled(move |is_dark| {
        if let Some(ui) = ui_weak.upgrade() {
            ui.set_palette_dark_mode(is_dark);
            let cur_win = rm.row_data(0).map(|r| r.active_color).unwrap_or(Color::from_rgb_u8(24, 24, 27));
            let (h, s, _) = rgb_to_hsl(cur_win.red() as f32, cur_win.green() as f32, cur_win.blue() as f32);
            let target_bg = hsl_to_color(h, (s * 0.5).min(0.25), if is_dark { 0.10 } else { 0.95 });
            apply_harmonious_roles(&ui, &rm, target_bg.red() as f32, target_bg.green() as f32, target_bg.blue() as f32, is_dark);
            ui.set_status_text(if is_dark { "Switched Palette to Dark Theme" } else { "Switched Palette to Light Theme" }.into());
        }
    });

    let ui_weak = main_window.as_weak();
    let rm = roles_model.clone();
    main_window.on_palette_harmonize_from_base(move || {
        if let Some(ui) = ui_weak.upgrade() {
            let r = ui.get_palette_red();
            let g = ui.get_palette_green();
            let b = ui.get_palette_blue();
            let (is_dark, _new_rows) = generate_harmonious_roles(r, g, b);
            ui.set_palette_dark_mode(is_dark);
            apply_harmonious_roles(&ui, &rm, r, g, b, is_dark);
            ui.set_palette_selected_role(0);
            let (hh, ss, vv) = rgb_to_hsv(r, g, b);
            sync_color_to_ui_and_model(&ui, &rm, r, g, b, hh, ss, vv);
            ui.set_status_text(
                format!(
                    "Harmonized {} theme from base color",
                    if is_dark { "Dark" } else { "Light" }
                )
                .into(),
            );
        }
    });

    let ui_weak = main_window.as_weak();
    main_window.on_palette_apply(move || {
        if let Some(ui) = ui_weak.upgrade() {
            ui.set_show_palette_editor(false);
            ui.invoke_system_theme_changed(ui.get_palette_dark_mode());
            ui.set_status_text("Palette applied to preview".into());
        }
    });

    if let Some(row) = roles_model.row_data(0) {
        let c = row.active_color;
        let (h, s, v) = rgb_to_hsv(c.red() as f32, c.green() as f32, c.blue() as f32);
        sync_color_to_ui_and_model(
            main_window,
            &roles_model,
            c.red() as f32,
            c.green() as f32,
            c.blue() as f32,
            h,
            s,
            v,
        );
    }

    roles_model
}
