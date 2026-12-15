use super::{WidgetCategory, WidgetMetadata};
pub fn layout_widgets() -> Vec<WidgetMetadata> {
    vec![
        WidgetMetadata {
            name: "VerticalBox",
            category: WidgetCategory::Layouts,
            icon_tag: "VBox",
            import_source: Some("std-widgets.slint"),
            default_snippet: "VerticalBox {\n    horizontal-stretch: 1;\n    vertical-stretch: 1;\n    min-width: 80px;\n    min-height: 60px;\n}",
        },
        WidgetMetadata {
            name: "HorizontalBox",
            category: WidgetCategory::Layouts,
            icon_tag: "HBox",
            import_source: Some("std-widgets.slint"),
            default_snippet: "HorizontalBox {\n    horizontal-stretch: 1;\n    vertical-stretch: 1;\n    min-width: 80px;\n    min-height: 60px;\n}",
        },
        WidgetMetadata {
            name: "GridBox",
            category: WidgetCategory::Layouts,
            icon_tag: "Grid",
            import_source: Some("std-widgets.slint"),
            default_snippet: "GridBox {\n    horizontal-stretch: 1;\n    vertical-stretch: 1;\n    min-width: 80px;\n    min-height: 60px;\n}",
        },
        WidgetMetadata {
            name: "Spacer",
            category: WidgetCategory::Layouts,
            icon_tag: "Spc",
            import_source: None,
            default_snippet: "Rectangle {\n    horizontal-stretch: 1;\n    vertical-stretch: 1;\n}",
        },
    ]
}
pub fn container_widgets() -> Vec<WidgetMetadata> {
    vec![
        WidgetMetadata {
            name: "Window",
            category: WidgetCategory::Containers,
            icon_tag: "Win",
            import_source: None,
            default_snippet: "Window {\n    width: 400px;\n    height: 300px;\n}",
        },
        WidgetMetadata {
            name: "Dialog",
            category: WidgetCategory::Containers,
            icon_tag: "Dlg",
            import_source: None,
            default_snippet: "Dialog {\n    title: \"Dialog\";\n}",
        },
        WidgetMetadata {
            name: "GroupBox",
            category: WidgetCategory::Containers,
            icon_tag: "Grp",
            import_source: Some("std-widgets.slint"),
            default_snippet: "GroupBox {\n    title: \"Group\";\n}",
        },
        WidgetMetadata {
            name: "ScrollView",
            category: WidgetCategory::Containers,
            icon_tag: "Scr",
            import_source: Some("std-widgets.slint"),
            default_snippet: "ScrollView {\n    \n}",
        },
        WidgetMetadata {
            name: "TabWidget",
            category: WidgetCategory::Containers,
            icon_tag: "Tab",
            import_source: Some("std-widgets.slint"),
            default_snippet: "TabWidget {\n    Tab {\n        title: \"Tab 1\";\n    }\n}",
        },
        WidgetMetadata {
            name: "PopupWindow",
            category: WidgetCategory::Containers,
            icon_tag: "Pop",
            import_source: None,
            default_snippet: "PopupWindow {\n    \n}",
        },
    ]
}
pub fn primitive_widgets() -> Vec<WidgetMetadata> {
    vec![
        WidgetMetadata {
            name: "Rectangle",
            category: WidgetCategory::Primitives,
            icon_tag: "Rect",
            import_source: None,
            default_snippet: "Rectangle {\n    width: 100px;\n    height: 60px;\n    background: #3B82F6;\n}",
        },
        WidgetMetadata {
            name: "Text",
            category: WidgetCategory::Primitives,
            icon_tag: "Txt",
            import_source: None,
            default_snippet: "Text {\n    text: \"Label\";\n}",
        },
        WidgetMetadata {
            name: "Image",
            category: WidgetCategory::Primitives,
            icon_tag: "Img",
            import_source: None,
            default_snippet: "Image {\n    width: 100px;\n    height: 100px;\n}",
        },
        WidgetMetadata {
            name: "Path",
            category: WidgetCategory::Primitives,
            icon_tag: "Path",
            import_source: None,
            default_snippet: "Path {\n    width: 48px;\n    height: 48px;\n}",
        },
        WidgetMetadata {
            name: "TouchArea",
            category: WidgetCategory::Primitives,
            icon_tag: "Tch",
            import_source: None,
            default_snippet: "TouchArea {\n    \n}",
        },
        WidgetMetadata {
            name: "FocusScope",
            category: WidgetCategory::Primitives,
            icon_tag: "Foc",
            import_source: None,
            default_snippet: "FocusScope {\n    \n}",
        },
    ]
}
