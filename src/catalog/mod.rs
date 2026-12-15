pub mod palette;
pub mod primitives;
pub mod properties;
pub mod std_widgets;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WidgetCategory {
    Layouts,
    Containers,
    Primitives,
    InputControls,
    ItemViewsDisplay,
}
impl WidgetCategory {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Layouts => "Layouts & Spacers",
            Self::Containers => "Containers",
            Self::Primitives => "Basic Primitives",
            Self::InputControls => "Input & Controls",
            Self::ItemViewsDisplay => "Item Views & Display",
        }
    }
}
#[derive(Debug, Clone)]
pub struct WidgetMetadata {
    pub name: &'static str,
    pub category: WidgetCategory,
    pub icon_tag: &'static str,
    pub import_source: Option<&'static str>,
    pub default_snippet: &'static str,
}
pub fn all_widgets() -> Vec<WidgetMetadata> {
    let mut list = Vec::new();
    list.extend(primitives::layout_widgets());
    list.extend(primitives::container_widgets());
    list.extend(primitives::primitive_widgets());
    list.extend(std_widgets::input_widgets());
    list.extend(std_widgets::display_widgets());
    list
}
