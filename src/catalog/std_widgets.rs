use super::{WidgetCategory, WidgetMetadata};
pub fn input_widgets() -> Vec<WidgetMetadata> {
    vec![
        WidgetMetadata {
            name: "Button",
            category: WidgetCategory::InputControls,
            icon_tag: "Btn",
            import_source: Some("std-widgets.slint"),
            default_snippet: "Button {\n    text: \"Button\";\n}",
        },
        WidgetMetadata {
            name: "CheckBox",
            category: WidgetCategory::InputControls,
            icon_tag: "Chk",
            import_source: Some("std-widgets.slint"),
            default_snippet: "CheckBox {\n    text: \"CheckBox\";\n}",
        },
        WidgetMetadata {
            name: "Switch",
            category: WidgetCategory::InputControls,
            icon_tag: "Sw",
            import_source: Some("std-widgets.slint"),
            default_snippet: "Switch {\n    text: \"Toggle\";\n}",
        },
        WidgetMetadata {
            name: "Slider",
            category: WidgetCategory::InputControls,
            icon_tag: "Sld",
            import_source: Some("std-widgets.slint"),
            default_snippet: "Slider {\n    width: 160px;\n    value: 50;\n    minimum: 0;\n    maximum: 100;\n}",
        },
        WidgetMetadata {
            name: "SpinBox",
            category: WidgetCategory::InputControls,
            icon_tag: "Spn",
            import_source: Some("std-widgets.slint"),
            default_snippet: "SpinBox {\n    value: 0;\n}",
        },
        WidgetMetadata {
            name: "LineEdit",
            category: WidgetCategory::InputControls,
            icon_tag: "In",
            import_source: Some("std-widgets.slint"),
            default_snippet: "LineEdit {\n    width: 180px;\n    placeholder-text: \"Enter text...\";\n}",
        },
        WidgetMetadata {
            name: "TextEdit",
            category: WidgetCategory::InputControls,
            icon_tag: "TxtE",
            import_source: Some("std-widgets.slint"),
            default_snippet: "TextEdit {\n    width: 220px;\n    height: 96px;\n    text: \"Enter text...\";\n}",
        },
        WidgetMetadata {
            name: "ComboBox",
            category: WidgetCategory::InputControls,
            icon_tag: "Cmb",
            import_source: Some("std-widgets.slint"),
            default_snippet: "ComboBox {\n    model: [\"Option 1\", \"Option 2\"];\n}",
        },
        WidgetMetadata {
            name: "DatePickerPopup",
            category: WidgetCategory::InputControls,
            icon_tag: "Date",
            import_source: Some("std-widgets.slint"),
            default_snippet: "DatePickerPopup {\n    \n}",
        },
        WidgetMetadata {
            name: "TimePickerPopup",
            category: WidgetCategory::InputControls,
            icon_tag: "Time",
            import_source: Some("std-widgets.slint"),
            default_snippet: "TimePickerPopup {\n    \n}",
        },
    ]
}
pub fn display_widgets() -> Vec<WidgetMetadata> {
    vec![
        WidgetMetadata {
            name: "StandardListView",
            category: WidgetCategory::ItemViewsDisplay,
            icon_tag: "SList",
            import_source: Some("std-widgets.slint"),
            default_snippet: "StandardListView {\n    width: 200px;\n    height: 140px;\n    model: [{ text: \"Item 1\" }, { text: \"Item 2\" }];\n}",
        },
        WidgetMetadata {
            name: "StandardTableView",
            category: WidgetCategory::ItemViewsDisplay,
            icon_tag: "Tbl",
            import_source: Some("std-widgets.slint"),
            default_snippet: "StandardTableView {\n    width: 240px;\n    height: 140px;\n    columns: [{ title: \"Column 1\" }];\n}",
        },
        WidgetMetadata {
            name: "ProgressIndicator",
            category: WidgetCategory::ItemViewsDisplay,
            icon_tag: "Prog",
            import_source: Some("std-widgets.slint"),
            default_snippet: "ProgressIndicator {\n    width: 180px;\n    progress: 0.5;\n}",
        },
        WidgetMetadata {
            name: "Spinner",
            category: WidgetCategory::ItemViewsDisplay,
            icon_tag: "Spin",
            import_source: Some("std-widgets.slint"),
            default_snippet: "Spinner {\n    indeterminate: true;\n}",
        },
        WidgetMetadata {
            name: "AboutSlint",
            category: WidgetCategory::ItemViewsDisplay,
            icon_tag: "Info",
            import_source: Some("std-widgets.slint"),
            default_snippet: "AboutSlint {\n    \n}",
        },
    ]
}
