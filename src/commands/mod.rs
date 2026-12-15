pub trait Command {
    fn label(&self) -> &str;
    fn execute(&self, current_source: &str) -> String;
    fn undo(&self, current_source: &str) -> String;
}
pub struct SourceEditCommand {
    pub description: String,
    pub before: String,
    pub after: String,
}
impl Command for SourceEditCommand {
    fn label(&self) -> &str {
        &self.description
    }
    fn execute(&self, _current_source: &str) -> String {
        self.after.clone()
    }
    fn undo(&self, _current_source: &str) -> String {
        self.before.clone()
    }
}
pub struct UndoStack {
    undo_stack: Vec<Box<dyn Command>>,
    redo_stack: Vec<Box<dyn Command>>,
}
impl Default for UndoStack {
    fn default() -> Self {
        Self::new()
    }
}
impl UndoStack {
    pub fn new() -> Self {
        Self {
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
        }
    }
    pub fn push_and_execute(&mut self, cmd: Box<dyn Command>, current_source: &str) -> String {
        tracing::debug!("Executed: {}", cmd.label());
        let next = cmd.execute(current_source);
        self.undo_stack.push(cmd);
        self.redo_stack.clear();
        next
    }
    pub fn undo(&mut self, current_source: &str) -> Option<String> {
        let cmd = self.undo_stack.pop()?;
        let prev = cmd.undo(current_source);
        self.redo_stack.push(cmd);
        Some(prev)
    }
    pub fn redo(&mut self, current_source: &str) -> Option<String> {
        let cmd = self.redo_stack.pop()?;
        let next = cmd.execute(current_source);
        self.undo_stack.push(cmd);
        Some(next)
    }
    pub fn can_undo(&self) -> bool {
        !self.undo_stack.is_empty()
    }
    pub fn can_redo(&self) -> bool {
        !self.redo_stack.is_empty()
    }
}
