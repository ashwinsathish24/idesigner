pub mod app_state;
pub mod canvas_logic;
pub mod docking;
pub mod property_sync;
pub mod render_worker;
use std::cell::RefCell;
use std::rc::Rc;
use flume::Sender;
use i_slint_core::api::{LogicalSize, PhysicalSize};
use i_slint_core::platform::{Platform, WindowAdapter};
use slint::platform::software_renderer::{MinimalSoftwareWindow, PremultipliedRgbaColor, RepaintBufferType};
use slint::platform::WindowEvent;
use slint::{ComponentHandle, Image, Model, Rgba8Pixel, SharedPixelBuffer, Weak};
use slint_interpreter::Compiler;
use crate::ast::model::ComponentNode;
use crate::ast::parser;
use crate::ast::serializer;
use crate::MainWindow;
#[derive(Debug, Clone)]
pub enum WorkerCommand {
    CompileSource {
        source: String,
        vp_width: u32,
        vp_height: u32,
        dark_mode: bool,
        style: String,
        zoom_percent: i32,
        mode_values: Vec<(String, i32)>,
        palette_colors: Vec<(String, [u8; 3])>,
        file_path: std::path::PathBuf,
    },
    Shutdown,
}
thread_local! {
    static INPROC_WINDOW: RefCell<Option<Rc<MinimalSoftwareWindow>>> = const { RefCell::new(None) };
}
struct InProcessOffscreenPlatform;
impl Platform for InProcessOffscreenPlatform {
    fn create_window_adapter(
        &self,
    ) -> Result<Rc<dyn WindowAdapter>, i_slint_core::platform::PlatformError> {
        let win = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
        INPROC_WINDOW.with(|cell| {
            *cell.borrow_mut() = Some(win.clone());
        });
        Ok(win)
    }
}
pub fn apply_palette_to_source(source: &str, palette_colors: &[(String, [u8; 3])]) -> String {
    let hex = |role: &str| -> Option<String> {
        palette_colors
            .iter()
            .find(|(r, _)| r == role)
            .map(|(_, [r, g, b])| format!("#{r:02X}{g:02X}{b:02X}"))
    };
    let mut out = source.to_string();
    if let Some(c) = hex("Window") {
        out = out.replace("Palette.background", &c);
    }
    if let Some(c) = hex("WindowText") {
        out = out.replace("Palette.foreground", &c);
    }
    if let Some(c) = hex("Base") {
        out = out.replace("Palette.alternate-background", &c);
        out = out.replace("Palette.control-background", &c);
    }
    if let Some(c) = hex("Text") {
        out = out.replace("Palette.control-foreground", &c);
        out = out.replace("Palette.alternate-foreground", &c);
    }
    if let Some(c) = hex("Button") {
        out = out.replace("Palette.selection-background", &c);
    }
    if let Some(c) = hex("ButtonText") {
        out = out.replace("Palette.selection-foreground", &c);
    }
    if let Some(c) = hex("Highlight") {
        out = out.replace("Palette.accent-background", &c);
    }
    out
}
pub fn apply_palette_to_instance(
    instance: &slint_interpreter::ComponentInstance,
    palette_colors: &[(String, [u8; 3])],
) {
    for (role, [r, g, b]) in palette_colors {
        let brush = slint_interpreter::Value::Brush(slint::Brush::SolidColor(
            slint::Color::from_rgb_u8(*r, *g, *b),
        ));
        match role.as_str() {
            "Window" => {
                let _ = instance.set_global_property("Palette", "background", brush);
            }
            "WindowText" => {
                let _ = instance.set_global_property("Palette", "foreground", brush);
            }
            "Base" => {
                let _ = instance.set_global_property("Palette", "control-background", brush.clone());
                let _ = instance.set_global_property("Palette", "alternate-background", brush);
            }
            "Text" => {
                let _ = instance.set_global_property("Palette", "control-foreground", brush.clone());
                let _ = instance.set_global_property("Palette", "alternate-foreground", brush);
            }
            "Button" => {
                let _ = instance.set_global_property("Palette", "selection-background", brush);
            }
            "ButtonText" => {
                let _ = instance.set_global_property("Palette", "selection-foreground", brush);
            }
            "Highlight" => {
                let _ = instance.set_global_property("Palette", "accent-background", brush);
            }
            _ => {}
        }
    }
}
fn collect_preview_node_offsets(
    orig_node: &ComponentNode,
    preview_node: &ComponentNode,
    source: &str,
    out: &mut Vec<(u32, u32)>,
) {
    let header_end = preview_node.body_start.min(source.len());
    let header_start = preview_node.span.start.min(header_end);
    let offset = source[header_start..header_end]
        .rfind(&preview_node.element_type)
        .map(|rel| header_start + rel)
        .unwrap_or(header_start);
    out.push((orig_node.node_id as u32, offset as u32));
    let orig_children: Vec<&ComponentNode> = orig_node
        .children
        .iter()
        .filter(|c| c.element_type != "MenuBar")
        .collect();
    let preview_children: Vec<&ComponentNode> = preview_node
        .children
        .iter()
        .filter(|c| c.element_type != "MenuBar")
        .collect();
    let len = orig_children.len().min(preview_children.len());
    for i in 0..len {
        collect_preview_node_offsets(orig_children[i], preview_children[i], source, out);
    }
}
pub struct RuntimeHandle {
    pub cmd_tx: Sender<WorkerCommand>,
}
impl RuntimeHandle {
    pub fn start(ui_weak: Weak<MainWindow>) -> Self {
        let (cmd_tx, cmd_rx) = flume::unbounded::<WorkerCommand>();
        std::thread::Builder::new()
            .name("slint-designer-compiler".to_string())
            .spawn(move || {
                let rt = tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    .build()
                    .expect("Failed to build tokio current_thread runtime");
                while let Ok(mut cmd) = cmd_rx.recv() {
                    while let Ok(next) = cmd_rx.try_recv() {
                        cmd = next;
                    }
                    match cmd {
                        WorkerCommand::Shutdown => break,
                        WorkerCommand::CompileSource {
                            source,
                            vp_width,
                            vp_height,
                            dark_mode,
                            style,
                            zoom_percent,
                            mode_values,
                            palette_colors,
                            file_path,
                        } => {
                            let stripped = serializer::strip_menubar_for_canvas_preview(&source);
                            let preview_src = apply_palette_to_source(&stripped, &palette_colors);
                            let mut node_offsets: Vec<(u32, u32)> = Vec::new();
                            let orig_doc = parser::parse_document(&source);
                            let preview_doc = parser::parse_document(&preview_src);
                            if let (Some(orig_root), Some(preview_root)) =
                                (&orig_doc.root, &preview_doc.root)
                            {
                                collect_preview_node_offsets(
                                    orig_root,
                                    preview_root,
                                    &preview_src,
                                    &mut node_offsets,
                                );
                            }
                            let mut compiler = Compiler::default();
                            let effective_style = if style == "fluent" && dark_mode {
                                "fluent-dark".to_string()
                            } else if style == "fluent" && !dark_mode {
                                "fluent-light".to_string()
                            } else {
                                style
                            };
                            if !effective_style.is_empty() {
                                compiler.set_style(effective_style);
                            }
                            let config =
                                compiler.compiler_configuration(i_slint_core::InternalToken);
                            config.debug_info = true;
                            let result = rt.block_on(
                                compiler.build_from_source(preview_src, file_path.clone()),
                            );
                            let mut diag_items = Vec::new();
                            for d in result.diagnostics() {
                                diag_items.push((
                                    d.line_column().0 as i32,
                                    format!("{:?}", d.level()),
                                    d.message().to_string(),
                                ));
                            }
                            if let Some(comp) = result.components().next() {
                                let scale = (zoom_percent as f32 / 100.0).max(0.25);
                                let w = ((vp_width as f32 * scale).round() as u32).clamp(60, 4096);
                                let h = ((vp_height as f32 * scale).round() as u32).clamp(60, 4096);
                                let ctx = i_slint_core::SlintContext::new(Box::new(
                                    InProcessOffscreenPlatform,
                                ));
                                if let Ok(instance) = comp.create_with_context(ctx) {
                                    for (prop_name, prop_val) in &mode_values {
                                        let _ = instance.set_global_property(
                                            "",
                                            prop_name,
                                            slint_interpreter::Value::Number(*prop_val as f64),
                                        );
                                    }
                                    let _ = instance.set_global_property(
                                        "Palette",
                                        "color-scheme",
                                        slint_interpreter::Value::EnumerationValue(
                                            "ColorScheme".into(),
                                            if dark_mode { "dark" } else { "light" }.into(),
                                        ),
                                    );
                                    apply_palette_to_instance(&instance, &palette_colors);
                                    let _ = instance.show();
                                    let win = INPROC_WINDOW.with(|c| c.borrow().clone());
                                    if let Some(win) = win {
                                        win.dispatch_event(WindowEvent::ScaleFactorChanged {
                                            scale_factor: scale,
                                        });
                                        win.set_size(PhysicalSize::new(w, h));
                                        let _ = LogicalSize::new(vp_width as f32, vp_height as f32);
                                        i_slint_core::platform::update_timers_and_animations();
                                        win.request_redraw();
                                        let mut pixels =
                                            vec![PremultipliedRgbaColor::default(); (w * h) as usize];
                                        win.draw_if_needed(|renderer| {
                                            renderer.render(&mut pixels, w as usize);
                                        });
                                        let src_path = i_slint_compiler::source_path::SourcePath::File(
                                            file_path.clone(),
                                        );
                                        let mut rects: Vec<(i32, f32, f32, f32, f32)> = Vec::new();
                                        for (nid, offset) in &node_offsets {
                                            let positions = instance.component_positions(
                                                &src_path,
                                                *offset,
                                            );
                                            if let Some(r) = positions.first() {
                                                rects.push((
                                                    *nid as i32,
                                                    r.rect.origin.x,
                                                    r.rect.origin.y,
                                                    r.rect.size.width,
                                                    r.rect.size.height,
                                                ));
                                            }
                                        }
                                        let mut rgba = Vec::with_capacity((w * h * 4) as usize);
                                        for p in pixels {
                                            let a = p.alpha;
                                            if a == 0 {
                                                rgba.extend_from_slice(&[0, 0, 0, 0]);
                                            } else {
                                                let r = ((p.red as u16 * 255) / a as u16).min(255) as u8;
                                                let g = ((p.green as u16 * 255) / a as u16).min(255) as u8;
                                                let b = ((p.blue as u16 * 255) / a as u16).min(255) as u8;
                                                rgba.extend_from_slice(&[r, g, b, a]);
                                            }
                                        }
                                        let ui_w = ui_weak.clone();
                                        let _ = slint::invoke_from_event_loop(move || {
                                            if let Some(ui) = ui_w.upgrade() {
                                                let buf = SharedPixelBuffer::<Rgba8Pixel>::clone_from_slice(
                                                    &rgba, w, h,
                                                );
                                                ui.set_preview_image(Image::from_rgba8(buf));
                                                ui.set_has_preview(true);
                                                ui.set_has_compile_error(false);
                                                let diag_models: Vec<crate::DiagnosticItem> = diag_items
                                                    .into_iter()
                                                    .map(|(line, sev, msg)| crate::DiagnosticItem {
                                                        line,
                                                        severity: sev.to_lowercase().into(),
                                                        message: msg.into(),
                                                    })
                                                    .collect();
                                                ui.set_diagnostic_items(slint::ModelRc::new(slint::VecModel::from(diag_models)));
                                                let els = ui.get_canvas_elements();
                                                let mut updated = Vec::with_capacity(els.row_count());
                                                for i in 0..els.row_count() {
                                                    if let Some(mut el) = els.row_data(i) {
                                                        if let Some((_, rx, ry, rw, rh)) = rects.iter().find(|r| r.0 == el.node_id) {
                                                            el.x = *rx;
                                                            el.y = *ry;
                                                            el.width = *rw;
                                                            el.height = *rh;
                                                        }
                                                        updated.push(el);
                                                    }
                                                }
                                                for i in (0..updated.len()).rev() {
                                                    let has_rect = rects.iter().any(|r| r.0 == updated[i].node_id);
                                                    if !has_rect {
                                                        if updated[i].element_type == "TouchArea" && updated[i].depth > 0 {
                                                            let target_depth = updated[i].depth - 1;
                                                            if let Some(parent) = (0..i).rev().find_map(|k| {
                                                                if updated[k].depth == target_depth {
                                                                    Some((updated[k].x, updated[k].y, updated[k].width, updated[k].height))
                                                                } else {
                                                                    None
                                                                }
                                                            }) {
                                                                updated[i].x = parent.0;
                                                                updated[i].y = parent.1;
                                                                updated[i].width = parent.2;
                                                                updated[i].height = parent.3;
                                                                continue;
                                                            }
                                                        }
                                                        let d = updated[i].depth;
                                                        let mut min_x = f32::MAX;
                                                        let mut min_y = f32::MAX;
                                                        let mut max_x = f32::MIN;
                                                        let mut max_y = f32::MIN;
                                                        let mut found = false;
                                                        for j in (i + 1)..updated.len() {
                                                            if updated[j].depth <= d {
                                                                break;
                                                            }
                                                            if updated[j].width > 0.0 && updated[j].height > 0.0 {
                                                                min_x = min_x.min(updated[j].x);
                                                                min_y = min_y.min(updated[j].y);
                                                                max_x = max_x.max(updated[j].x + updated[j].width);
                                                                max_y = max_y.max(updated[j].y + updated[j].height);
                                                                found = true;
                                                            }
                                                        }
                                                        if found {
                                                            updated[i].x = min_x;
                                                            updated[i].y = min_y;
                                                            updated[i].width = (max_x - min_x).max(2.0);
                                                            updated[i].height = (max_y - min_y).max(2.0);
                                                        }
                                                    }
                                                }
                                                ui.set_canvas_elements(slint::ModelRc::new(slint::VecModel::from(updated)));
                                            }
                                        });
                                    }
                                }
                            } else {
                                let ui_w = ui_weak.clone();
                                let _ = slint::invoke_from_event_loop(move || {
                                    if let Some(ui) = ui_w.upgrade() {
                                        ui.set_has_compile_error(true);
                                        let diag_models: Vec<crate::DiagnosticItem> = diag_items
                                            .into_iter()
                                            .map(|(line, sev, msg)| crate::DiagnosticItem {
                                                line,
                                                severity: sev.to_lowercase().into(),
                                                message: msg.into(),
                                            })
                                            .collect();
                                        ui.set_diagnostic_items(slint::ModelRc::new(slint::VecModel::from(diag_models)));
                                    }
                                });
                            }
                        }
                    }
                }
            })
            .expect("Failed to spawn compiler worker");
        Self { cmd_tx }
    }
}
