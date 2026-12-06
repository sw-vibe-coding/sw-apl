//! What a library is to the commands: workspaces kept by name.

/// Where a library keeps its workspaces, by name.
pub trait Store {
    /// The workspaces' names, in order.
    fn names(&self) -> Vec<String>;
    /// The workspace `name`'s text, if there is one.
    fn read(&self, name: &str) -> Option<String>;
    /// Keep `text` as the workspace `name`.
    ///
    /// # Errors
    /// Why it could not be kept.
    fn write(&mut self, name: &str, text: &str) -> Result<(), String>;
    /// Remove the workspace `name`: whether there was one.
    fn remove(&mut self, name: &str) -> bool;
}
