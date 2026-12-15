#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ByteSpan {
    pub start: usize,
    pub end: usize,
}
#[derive(Debug, Clone)]
pub struct PropertyBinding {
    pub name: String,
    pub value: String,
    pub span: ByteSpan,
}
#[derive(Debug, Clone)]
pub struct ComponentNode {
    pub node_id: usize,
    pub element_id: Option<String>,
    pub element_type: String,
    pub properties: Vec<PropertyBinding>,
    pub children: Vec<ComponentNode>,
    pub span: ByteSpan,
    pub body_start: usize,
    pub body_end: usize,
}
#[derive(Debug, Clone)]
pub struct SlintDocument {
    pub source: String,
    pub root: Option<ComponentNode>,
}
impl SlintDocument {
    pub fn find_node(&self, node_id: usize) -> Option<&ComponentNode> {
        self.root.as_ref().and_then(|r| find_in_node(r, node_id))
    }
}
fn find_in_node(node: &ComponentNode, target_id: usize) -> Option<&ComponentNode> {
    if node.node_id == target_id {
        return Some(node);
    }
    for child in &node.children {
        if let Some(found) = find_in_node(child, target_id) {
            return Some(found);
        }
    }
    None
}
