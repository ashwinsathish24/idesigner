use crate::ast::model::SlintDocument;
use crate::ast::serializer;
use crate::catalog;
use crate::PropertyRow;
use slint::{ModelRc, VecModel};

pub fn build_property_rows(
    doc: &SlintDocument,
    selected_id: Option<usize>,
    active_mode: &str,
    object_modes: &std::collections::HashMap<String, Vec<String>>,
    palette_colors: &[(String, [u8; 3])],
) -> Vec<PropertyRow> {
    let mut prop_rows = Vec::new();
    let Some(sel_id) = selected_id else {
        return prop_rows;
    };
    let Some(node) = doc.find_node(sel_id) else {
        return prop_rows;
    };
    let mode_overrides = if active_mode != "Default" {
        node.element_id
            .as_ref()
            .and_then(|eid| {
                let idx = object_modes
                    .get(eid)
                    .and_then(|v| v.iter().position(|m| m == active_mode))?;
                Some(serializer::parse_mode_properties(&doc.source, eid, idx))
            })
            .unwrap_or_default()
    } else {
        std::collections::HashMap::new()
    };
    let schema = catalog::properties::properties_for_node(
        &node.element_type,
        node.element_id.as_deref(),
    );
    let is_spacer = catalog::properties::is_spacer_node(
        &node.element_type,
        node.element_id.as_deref(),
    );
    let mut last_cat = "";
    for s in schema {
        if s.category != last_cat {
            last_cat = s.category;
            prop_rows.push(PropertyRow {
                name: "".into(),
                value: "".into(),
                unit: "".into(),
                category: s.category.into(),
                kind: "text".into(),
                options: ModelRc::default(),
                hint: "".into(),
                is_header: true,
            });
        }
        let synthetic_spacer_val: Option<String> = if is_spacer {
            let h_stretch = mode_overrides
                .get("horizontal-stretch")
                .map(|v| v.as_str())
                .or_else(|| {
                    node.properties
                        .iter()
                        .find(|p| p.name == "horizontal-stretch")
                        .map(|p| p.value.as_str())
                })
                .and_then(|v| v.trim().parse::<f64>().ok())
                .unwrap_or(0.0);
            let v_stretch = mode_overrides
                .get("vertical-stretch")
                .map(|v| v.as_str())
                .or_else(|| {
                    node.properties
                        .iter()
                        .find(|p| p.name == "vertical-stretch")
                        .map(|p| p.value.as_str())
                })
                .and_then(|v| v.trim().parse::<f64>().ok())
                .unwrap_or(0.0);
            match s.name {
                "orientation" => Some(
                    if h_stretch > 0.0 && v_stretch == 0.0 {
                        "Horizontal"
                    } else if v_stretch > 0.0 && h_stretch == 0.0 {
                        "Vertical"
                    } else {
                        "Both"
                    }
                    .to_string(),
                ),
                "size-type" => Some(
                    if h_stretch == 0.0 && v_stretch == 0.0 {
                        let has_min = node.properties.iter().any(|p| {
                            (p.name == "min-width" || p.name == "min-height") && p.value.trim() != "0px"
                        });
                        if has_min { "Minimum" } else { "Fixed" }
                    } else {
                        "Expanding"
                    }
                    .to_string(),
                ),
                "size-hint" => {
                    let is_horizontal = h_stretch > 0.0 && v_stretch == 0.0;
                    let is_fixed = h_stretch == 0.0 && v_stretch == 0.0;
                    let target_prop = if is_fixed {
                        let has_min = node.properties.iter().any(|p| {
                            (p.name == "min-width" || p.name == "min-height") && p.value.trim() != "0px"
                        });
                        match (has_min, is_horizontal) {
                            (true, true) => "min-width",
                            (true, false) => "min-height",
                            (false, true) => "width",
                            (false, false) => "height",
                        }
                    } else if is_horizontal {
                        "min-width"
                    } else {
                        "min-height"
                    };
                    Some(
                        node.properties
                            .iter()
                            .find(|p| p.name == target_prop)
                            .map(|p| p.value.clone())
                            .unwrap_or_else(|| if is_fixed { "20px" } else { "0px" }.to_string()),
                    )
                }
                _ => None,
            }
        } else {
            None
        };
        let current_val = synthetic_spacer_val
            .as_deref()
            .or_else(|| mode_overrides.get(s.name).map(|v| v.as_str()))
            .or_else(|| {
                node.properties
                    .iter()
                    .find(|p| p.name == s.name)
                    .map(|p| p.value.as_str())
            })
            .unwrap_or(s.default_value);
        let (kind_str, opts): (&str, Vec<slint::SharedString>) = match s.kind {
            catalog::properties::PropKind::Bool => (
                "bool",
                vec!["true".into(), "false".into()],
            ),
            catalog::properties::PropKind::Enum(vals) => (
                "enum",
                vals.iter().map(|v| (*v).into()).collect(),
            ),
            catalog::properties::PropKind::Color => {
                let mut opts: Vec<slint::SharedString> = palette_colors
                    .iter()
                    .map(|(_, [r, g, b])| format!("#{r:02X}{g:02X}{b:02X}").into())
                    .collect();
                if !current_val.is_empty()
                    && !opts.iter().any(|o| o.as_str() == current_val)
                {
                    opts.insert(0, current_val.into());
                }
                ("color", opts)
            }
            catalog::properties::PropKind::CsvOptions => ("csv", Vec::new()),
            catalog::properties::PropKind::Action => ("action", Vec::new()),
            catalog::properties::PropKind::Resource => ("resource", Vec::new()),
            catalog::properties::PropKind::Text => ("text", Vec::new()),
        };
        
        
        
        let (display_val, unit_str) = (current_val, "");
        prop_rows.push(PropertyRow {
            name: s.name.into(),
            value: display_val.into(),
            unit: unit_str.into(),
            category: "".into(),
            kind: kind_str.into(),
            options: ModelRc::new(VecModel::from(opts)),
            hint: s.hint.into(),
            is_header: false,
        });

        
        if s.name == "no-frame" && current_val.trim() == "true" {
            let move_on = doc.source.contains("callback move-window");
            let resize_on = doc.source.contains("callback resize-window");
            prop_rows.push(PropertyRow {
                name: "Move window".into(),
                value: if move_on { "true" } else { "false" }.into(),
                unit: "".into(),
                category: "".into(),
                kind: "bool".into(),
                options: ModelRc::new(VecModel::from(vec!["true".into(), "false".into()])),
                hint: "Allow dragging frameless window".into(),
                is_header: false,
            });
            prop_rows.push(PropertyRow {
                name: "Resize window".into(),
                value: if resize_on { "true" } else { "false" }.into(),
                unit: "".into(),
                category: "".into(),
                kind: "bool".into(),
                options: ModelRc::new(VecModel::from(vec!["true".into(), "false".into()])),
                hint: "Allow resizing frameless window from bottom-right".into(),
                is_header: false,
            });
        }
    }

    
    
    
    if node.element_type == "Image" {
        let has_image_source = node.properties.iter().any(|p| {
            p.name == "source"
                && (p.value.contains(".svg")
                    || p.value.contains(".png")
                    || p.value.contains(".jpg")
                    || p.value.contains("@image-url"))
        }) || node
            .properties
            .iter()
            .any(|p| p.name == "colorize" && p.value.trim() != "transparent");
        if has_image_source {
            if last_cat != "IMAGE" {
                prop_rows.push(PropertyRow {
                    name: "".into(),
                    value: "".into(),
                    unit: "".into(),
                    category: "IMAGE".into(),
                    kind: "text".into(),
                    options: ModelRc::default(),
                    hint: "".into(),
                    is_header: true,
                });
            }
            let current_val = node
                .properties
                .iter()
                .find(|p| p.name == "colorize")
                .map(|p| p.value.as_str())
                .unwrap_or("transparent");
            let opts: Vec<slint::SharedString> = palette_colors
                .iter()
                .map(|(_, [r, g, b])| format!("#{r:02X}{g:02X}{b:02X}").into())
                .collect();
            prop_rows.push(PropertyRow {
                name: "colorize".into(),
                value: current_val.into(),
                unit: "".into(),
                category: "".into(),
                kind: "color".into(),
                options: ModelRc::new(VecModel::from(opts)),
                hint: "Tint color for the icon (from project palette)".into(),
                is_header: false,
            });
        }
    }

    prop_rows
}
