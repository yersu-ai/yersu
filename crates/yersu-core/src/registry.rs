//! Tools available to the agent, looked up by name.

use yersu_types::{Tool, ToolSpec};

#[derive(Default)]
pub struct ToolRegistry {
    tools: Vec<Box<dyn Tool>>,
}

impl ToolRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    /// Registry with all built-in tools, including knowledge search.
    pub fn with_defaults() -> Self {
        let mut tools = yersu_tools::all();
        tools.push(Box::new(yersu_bitig::search::KnowledgeSearch));
        Self { tools }
    }

    pub fn register(&mut self, tool: Box<dyn Tool>) {
        self.tools.push(tool);
    }

    pub fn get(&self, name: &str) -> Option<&dyn Tool> {
        self.tools
            .iter()
            .find(|t| t.spec().name == name)
            .map(|t| t.as_ref())
    }

    pub fn specs(&self) -> Vec<ToolSpec> {
        self.tools.iter().map(|t| t.spec()).collect()
    }

    pub fn len(&self) -> usize {
        self.tools.len()
    }

    pub fn is_empty(&self) -> bool {
        self.tools.is_empty()
    }
}

impl std::fmt::Debug for ToolRegistry {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let names: Vec<String> = self.tools.iter().map(|t| t.spec().name).collect();
        f.debug_struct("ToolRegistry")
            .field("tools", &names)
            .finish()
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::ToolRegistry;

    #[test]
    fn with_defaults_has_five_tools() {
        let registry = ToolRegistry::with_defaults();
        assert_eq!(registry.len(), 5);
        assert!(registry.get("knowledge_search").is_some());
        assert!(registry.get("no-such-tool").is_none());
    }
}
