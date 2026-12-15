#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PropKind {
    Text,
    Bool,
    Enum(&'static [&'static str]),
    Color,
    CsvOptions,
    Action,
    Resource,
}
pub struct PropSchema {
    pub category: &'static str,
    pub name: &'static str,
    pub default_value: &'static str,
    pub kind: PropKind,
    pub hint: &'static str,
}
const BOOL_HINT: &str = "true | false";
const LEN_HINT: &str = "e.g. 120px, 50%, auto";
const COLOR_HINT: &str = "e.g. #18181B, #FFFFFF, transparent";
const NUM_HINT: &str = "e.g. 0, 1, 0.5";
pub fn is_spacer_node(element_type: &str, element_id: Option<&str>) -> bool {
    element_type == "Spacer"
        || (element_type == "Rectangle"
            && element_id.is_some_and(|id| id.to_ascii_lowercase().starts_with("spacer")))
}
pub fn properties_for_node(element_type: &str, element_id: Option<&str>) -> Vec<PropSchema> {
    let mut props = vec![
        PropSchema { category: "GEOMETRY & LAYOUT", name: "x", default_value: "0px", kind: PropKind::Text, hint: LEN_HINT },
        PropSchema { category: "GEOMETRY & LAYOUT", name: "y", default_value: "0px", kind: PropKind::Text, hint: LEN_HINT },
        PropSchema { category: "GEOMETRY & LAYOUT", name: "width", default_value: "auto", kind: PropKind::Text, hint: LEN_HINT },
        PropSchema { category: "GEOMETRY & LAYOUT", name: "height", default_value: "auto", kind: PropKind::Text, hint: LEN_HINT },
        PropSchema { category: "GEOMETRY & LAYOUT", name: "min-width", default_value: "0px", kind: PropKind::Text, hint: LEN_HINT },
        PropSchema { category: "GEOMETRY & LAYOUT", name: "max-width", default_value: "none", kind: PropKind::Text, hint: LEN_HINT },
        PropSchema { category: "GEOMETRY & LAYOUT", name: "min-height", default_value: "0px", kind: PropKind::Text, hint: LEN_HINT },
        PropSchema { category: "GEOMETRY & LAYOUT", name: "max-height", default_value: "none", kind: PropKind::Text, hint: LEN_HINT },
        PropSchema { category: "GEOMETRY & LAYOUT", name: "horizontal-stretch", default_value: "0", kind: PropKind::Text, hint: "float >= 0 (e.g. 0, 1)" },
        PropSchema { category: "GEOMETRY & LAYOUT", name: "vertical-stretch", default_value: "0", kind: PropKind::Text, hint: "float >= 0 (e.g. 0, 1)" },
        PropSchema { category: "APPEARANCE", name: "opacity", default_value: "1.0", kind: PropKind::Text, hint: "0.0 to 1.0" },
        PropSchema { category: "APPEARANCE", name: "visible", default_value: "true", kind: PropKind::Bool, hint: BOOL_HINT },
    ];
    match element_type {
        "Window" | "AppWindow" | "Dialog" => {
            props.push(PropSchema { category: "WINDOW", name: "title", default_value: "\"App\"", kind: PropKind::Text, hint: "Quoted string: \"My App\"" });
            props.push(PropSchema { category: "WINDOW", name: "icon", default_value: "", kind: PropKind::Resource, hint: "@image-url(\"assets/icon.png\")" });
            props.push(PropSchema { category: "WINDOW", name: "background", default_value: "#18181B", kind: PropKind::Color, hint: COLOR_HINT });
            props.push(PropSchema { category: "WINDOW", name: "no-frame", default_value: "false", kind: PropKind::Bool, hint: BOOL_HINT });
            props.push(PropSchema { category: "WINDOW", name: "always-on-top", default_value: "false", kind: PropKind::Bool, hint: BOOL_HINT });
            props.push(PropSchema { category: "WINDOW", name: "menu-bar", default_value: "Configure Menu Bar...", kind: PropKind::Action, hint: "Add / edit cascading MenuBar" });
        }
        "Rectangle" | "Clip" | "Spacer" => {
            if is_spacer_node(element_type, element_id) {
                props.push(PropSchema { category: "SPACER", name: "orientation", default_value: "Both", kind: PropKind::Enum(&["Vertical", "Horizontal", "Both"]), hint: "Vertical | Horizontal | Both" });
                props.push(PropSchema { category: "SPACER", name: "size-type", default_value: "Expanding", kind: PropKind::Enum(&["Expanding", "Minimum", "Fixed"]), hint: "Expanding | Minimum | Fixed" });
                props.push(PropSchema { category: "SPACER", name: "size-hint", default_value: "20px", kind: PropKind::Text, hint: LEN_HINT });
            } else {
                props.push(PropSchema { category: "APPEARANCE", name: "background", default_value: "transparent", kind: PropKind::Color, hint: COLOR_HINT });
                props.push(PropSchema { category: "APPEARANCE", name: "border-width", default_value: "0px", kind: PropKind::Text, hint: LEN_HINT });
                props.push(PropSchema { category: "APPEARANCE", name: "border-color", default_value: "transparent", kind: PropKind::Color, hint: COLOR_HINT });
                props.push(PropSchema { category: "APPEARANCE", name: "border-radius", default_value: "0px", kind: PropKind::Text, hint: LEN_HINT });
                props.push(PropSchema { category: "APPEARANCE", name: "clip", default_value: "false", kind: PropKind::Bool, hint: BOOL_HINT });
                props.push(PropSchema { category: "APPEARANCE", name: "drop-shadow-blur", default_value: "0px", kind: PropKind::Text, hint: LEN_HINT });
                props.push(PropSchema { category: "APPEARANCE", name: "drop-shadow-color", default_value: "transparent", kind: PropKind::Color, hint: COLOR_HINT });
                props.push(PropSchema { category: "APPEARANCE", name: "drop-shadow-offset-x", default_value: "0px", kind: PropKind::Text, hint: LEN_HINT });
                props.push(PropSchema { category: "APPEARANCE", name: "drop-shadow-offset-y", default_value: "0px", kind: PropKind::Text, hint: LEN_HINT });
            }
        }
        "Text" => {
            props.push(PropSchema { category: "TYPOGRAPHY", name: "text", default_value: "\"Text\"", kind: PropKind::Text, hint: "Quoted string: \"Hello\"" });
            props.push(PropSchema { category: "TYPOGRAPHY", name: "color", default_value: "#EAEAEF", kind: PropKind::Color, hint: COLOR_HINT });
            props.push(PropSchema { category: "TYPOGRAPHY", name: "font-family", default_value: "\"\"", kind: PropKind::Text, hint: "Quoted font name: \"Inter\"" });
            props.push(PropSchema { category: "TYPOGRAPHY", name: "font-size", default_value: "14px", kind: PropKind::Text, hint: "e.g. 12px, 16px, 1.2rem" });
            props.push(PropSchema { category: "TYPOGRAPHY", name: "font-weight", default_value: "400", kind: PropKind::Enum(&["100", "200", "300", "400", "500", "600", "700", "800", "900"]), hint: "100..900" });
            props.push(PropSchema { category: "TYPOGRAPHY", name: "font-italic", default_value: "false", kind: PropKind::Bool, hint: BOOL_HINT });
            props.push(PropSchema { category: "TYPOGRAPHY", name: "horizontal-alignment", default_value: "left", kind: PropKind::Enum(&["left", "center", "right"]), hint: "left | center | right" });
            props.push(PropSchema { category: "TYPOGRAPHY", name: "vertical-alignment", default_value: "top", kind: PropKind::Enum(&["top", "center", "bottom"]), hint: "top | center | bottom" });
            props.push(PropSchema { category: "TYPOGRAPHY", name: "wrap", default_value: "no-wrap", kind: PropKind::Enum(&["no-wrap", "word-wrap"]), hint: "no-wrap | word-wrap" });
            props.push(PropSchema { category: "TYPOGRAPHY", name: "overflow", default_value: "clip", kind: PropKind::Enum(&["clip", "elide"]), hint: "clip | elide" });
            props.push(PropSchema { category: "TYPOGRAPHY", name: "letter-spacing", default_value: "0px", kind: PropKind::Text, hint: LEN_HINT });
        }
        "Image" => {
            props.push(PropSchema { category: "IMAGE", name: "source", default_value: "@image-url(\"\")", kind: PropKind::Resource, hint: "@image-url(\"assets/icon.png\")" });
            props.push(PropSchema { category: "IMAGE", name: "image-fit", default_value: "contain", kind: PropKind::Enum(&["fill", "contain", "cover", "preserve"]), hint: "fill | contain | cover | preserve" });
        }
        "Button" => {
            props.push(PropSchema { category: "CONTROL", name: "text", default_value: "\"Button\"", kind: PropKind::Text, hint: "Quoted string: \"Submit\"" });
            props.push(PropSchema { category: "CONTROL", name: "icon", default_value: "", kind: PropKind::Resource, hint: "@image-url(\"assets/icon.png\")" });
            props.push(PropSchema { category: "CONTROL", name: "colorize-icon", default_value: "false", kind: PropKind::Bool, hint: BOOL_HINT });
            props.push(PropSchema { category: "CONTROL", name: "enabled", default_value: "true", kind: PropKind::Bool, hint: BOOL_HINT });
            props.push(PropSchema { category: "CONTROL", name: "primary", default_value: "false", kind: PropKind::Bool, hint: BOOL_HINT });
            props.push(PropSchema { category: "CONTROL", name: "checkable", default_value: "false", kind: PropKind::Bool, hint: BOOL_HINT });
            props.push(PropSchema { category: "CONTROL", name: "checked", default_value: "false", kind: PropKind::Bool, hint: BOOL_HINT });
        }
        "CheckBox" | "RadioButton" | "Switch" => {
            props.push(PropSchema { category: "CONTROL", name: "text", default_value: "\"Option\"", kind: PropKind::Text, hint: "Quoted string" });
            props.push(PropSchema { category: "CONTROL", name: "options (CSV)", default_value: "", kind: PropKind::CsvOptions, hint: "Comma-separated: Opt 1, Opt 2, Opt 3" });
            props.push(PropSchema { category: "CONTROL", name: "checked", default_value: "false", kind: PropKind::Bool, hint: BOOL_HINT });
            props.push(PropSchema { category: "CONTROL", name: "enabled", default_value: "true", kind: PropKind::Bool, hint: BOOL_HINT });
        }
        "Slider" | "SpinBox" => {
            props.push(PropSchema { category: "VALUE", name: "value", default_value: "0", kind: PropKind::Text, hint: NUM_HINT });
            props.push(PropSchema { category: "VALUE", name: "minimum", default_value: "0", kind: PropKind::Text, hint: NUM_HINT });
            props.push(PropSchema { category: "VALUE", name: "maximum", default_value: "100", kind: PropKind::Text, hint: NUM_HINT });
            props.push(PropSchema { category: "VALUE", name: "step-size", default_value: "1", kind: PropKind::Text, hint: NUM_HINT });
            props.push(PropSchema { category: "CONTROL", name: "enabled", default_value: "true", kind: PropKind::Bool, hint: BOOL_HINT });
        }
        "LineEdit" | "TextEdit" => {
            props.push(PropSchema { category: "TEXT INPUT", name: "text", default_value: "\"\"", kind: PropKind::Text, hint: "Quoted string" });
            if element_type == "LineEdit" {
                props.push(PropSchema { category: "TEXT INPUT", name: "placeholder-text", default_value: "\"Enter text...\"", kind: PropKind::Text, hint: "Quoted placeholder" });
            } else {
                props.push(PropSchema { category: "TEXT INPUT", name: "wrap", default_value: "word-wrap", kind: PropKind::Enum(&["no-wrap", "word-wrap"]), hint: "no-wrap | word-wrap" });
            }
            props.push(PropSchema { category: "TEXT INPUT", name: "read-only", default_value: "false", kind: PropKind::Bool, hint: BOOL_HINT });
            props.push(PropSchema { category: "TEXT INPUT", name: "enabled", default_value: "true", kind: PropKind::Bool, hint: BOOL_HINT });
            props.push(PropSchema { category: "TEXT INPUT", name: "font-size", default_value: "13px", kind: PropKind::Text, hint: LEN_HINT });
            props.push(PropSchema { category: "TEXT INPUT", name: "horizontal-alignment", default_value: "left", kind: PropKind::Enum(&["left", "center", "right"]), hint: "left | center | right" });
        }
        "ComboBox" | "ListView" | "StandardListView" => {
            props.push(PropSchema { category: "CONTROL", name: "options (CSV)", default_value: "", kind: PropKind::CsvOptions, hint: "Comma-separated: Item 1, Item 2, Item 3" });
            props.push(PropSchema { category: "CONTROL", name: "current-index", default_value: "0", kind: PropKind::Text, hint: "0-based integer" });
            props.push(PropSchema { category: "CONTROL", name: "current-value", default_value: "\"\"", kind: PropKind::Text, hint: "Quoted string" });
            props.push(PropSchema { category: "CONTROL", name: "enabled", default_value: "true", kind: PropKind::Bool, hint: BOOL_HINT });
        }
        "TabWidget" => {
            props.push(PropSchema { category: "CONTAINER", name: "options (CSV)", default_value: "", kind: PropKind::CsvOptions, hint: "Comma-separated tabs: Tab 1, Tab 2" });
            props.push(PropSchema { category: "CONTAINER", name: "current-index", default_value: "0", kind: PropKind::Text, hint: "0-based active tab" });
        }
        "ProgressIndicator" => {
            props.push(PropSchema { category: "VALUE", name: "progress", default_value: "0.5", kind: PropKind::Text, hint: "0.0 to 1.0" });
            props.push(PropSchema { category: "VALUE", name: "indeterminate", default_value: "false", kind: PropKind::Bool, hint: BOOL_HINT });
        }
        "Spinner" => {
            props.push(PropSchema { category: "VALUE", name: "progress", default_value: "0.0", kind: PropKind::Text, hint: "0.0 to 1.0" });
            props.push(PropSchema { category: "VALUE", name: "indeterminate", default_value: "true", kind: PropKind::Bool, hint: BOOL_HINT });
        }
        "VerticalBox" | "HorizontalBox" | "GridBox" | "VerticalLayout" | "HorizontalLayout" | "GridLayout" => {
            props.push(PropSchema { category: "APPEARANCE", name: "background", default_value: "transparent", kind: PropKind::Color, hint: COLOR_HINT });
            props.push(PropSchema { category: "LAYOUT", name: "spacing", default_value: "8px", kind: PropKind::Text, hint: LEN_HINT });
            props.push(PropSchema { category: "LAYOUT", name: "padding", default_value: "0px", kind: PropKind::Text, hint: LEN_HINT });
            props.push(PropSchema { category: "LAYOUT", name: "padding-left", default_value: "0px", kind: PropKind::Text, hint: LEN_HINT });
            props.push(PropSchema { category: "LAYOUT", name: "padding-right", default_value: "0px", kind: PropKind::Text, hint: LEN_HINT });
            props.push(PropSchema { category: "LAYOUT", name: "padding-top", default_value: "0px", kind: PropKind::Text, hint: LEN_HINT });
            props.push(PropSchema { category: "LAYOUT", name: "padding-bottom", default_value: "0px", kind: PropKind::Text, hint: LEN_HINT });
            props.push(PropSchema { category: "LAYOUT", name: "alignment", default_value: "stretch", kind: PropKind::Enum(&["stretch", "center", "start", "end", "space-between", "space-around"]), hint: "stretch | center | start | end" });
        }
        "ScrollView" | "Flickable" => {
            props.push(PropSchema { category: "SCROLL", name: "viewport-width", default_value: "0px", kind: PropKind::Text, hint: LEN_HINT });
            props.push(PropSchema { category: "SCROLL", name: "viewport-height", default_value: "0px", kind: PropKind::Text, hint: LEN_HINT });
            props.push(PropSchema { category: "SCROLL", name: "viewport-x", default_value: "0px", kind: PropKind::Text, hint: LEN_HINT });
            props.push(PropSchema { category: "SCROLL", name: "viewport-y", default_value: "0px", kind: PropKind::Text, hint: LEN_HINT });
            if element_type == "ScrollView" {
                props.push(PropSchema { category: "CONTROL", name: "enabled", default_value: "true", kind: PropKind::Bool, hint: BOOL_HINT });
            } else {
                props.push(PropSchema { category: "INTERACTION", name: "interactive", default_value: "true", kind: PropKind::Bool, hint: BOOL_HINT });
            }
        }
        "PopupWindow" => {
            props.push(PropSchema { category: "CONTAINER", name: "close-policy", default_value: "close-on-click", kind: PropKind::Enum(&["close-on-click", "close-on-click-outside", "no-auto-close"]), hint: "close-on-click | close-on-click-outside | no-auto-close" });
        }
        "Path" => {
            props.push(PropSchema { category: "PATH", name: "fill", default_value: "transparent", kind: PropKind::Color, hint: COLOR_HINT });
            props.push(PropSchema { category: "PATH", name: "fill-rule", default_value: "nonzero", kind: PropKind::Enum(&["nonzero", "evenodd"]), hint: "nonzero | evenodd" });
            props.push(PropSchema { category: "PATH", name: "stroke", default_value: "#EAEAEF", kind: PropKind::Color, hint: COLOR_HINT });
            props.push(PropSchema { category: "PATH", name: "stroke-width", default_value: "1px", kind: PropKind::Text, hint: LEN_HINT });
            props.push(PropSchema { category: "PATH", name: "commands", default_value: "\"\"", kind: PropKind::Text, hint: "SVG path commands" });
        }
        "FocusScope" => {
            props.push(PropSchema { category: "INTERACTION", name: "enabled", default_value: "true", kind: PropKind::Bool, hint: BOOL_HINT });
            props.push(PropSchema { category: "INTERACTION", name: "focus-on-click", default_value: "true", kind: PropKind::Bool, hint: BOOL_HINT });
            props.push(PropSchema { category: "INTERACTION", name: "focus-on-tab-navigation", default_value: "true", kind: PropKind::Bool, hint: BOOL_HINT });
        }
        "StandardTableView" => {
            props.push(PropSchema { category: "CONTROL", name: "current-row", default_value: "-1", kind: PropKind::Text, hint: "0-based row index (-1 = none)" });
            props.push(PropSchema { category: "CONTROL", name: "enabled", default_value: "true", kind: PropKind::Bool, hint: BOOL_HINT });
        }
        "GroupBox" => {
            props.push(PropSchema { category: "CONTAINER", name: "title", default_value: "\"Group\"", kind: PropKind::Text, hint: "Quoted string" });
            props.push(PropSchema { category: "CONTAINER", name: "enabled", default_value: "true", kind: PropKind::Bool, hint: BOOL_HINT });
        }
        "TouchArea" => {
            props.push(PropSchema { category: "INTERACTION", name: "enabled", default_value: "true", kind: PropKind::Bool, hint: BOOL_HINT });
            props.push(PropSchema { category: "INTERACTION", name: "mouse-cursor", default_value: "default", kind: PropKind::Enum(&["default", "pointer", "text", "grab", "grabbing", "col-resize", "row-resize"]), hint: "default | pointer | grab | ..." });
        }
        _ => {}
    }
    props
}
