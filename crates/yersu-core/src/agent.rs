//! Agent, conversation state and core errors.

use std::collections::BTreeSet;

use yersu_types::{ToolError, ToolOutput};

use crate::message::{Message, Role};
use crate::registry::ToolRegistry;

#[derive(Debug, thiserror::Error)]
pub enum CoreError {
    #[error("model error: {0}")]
    Model(String),
    #[error(transparent)]
    Tool(#[from] ToolError),
}

/// Conversation state.
///
/// `allowed_urls` collects URLs from tool output sources; the answer guard
/// (Faz 1+) rejects any other URL.
#[derive(Debug, Default)]
pub struct State {
    pub messages: Vec<Message>,
    pub allowed_urls: BTreeSet<String>,
    pub journal: yersu_tamga::Journal,
}

impl State {
    pub fn record_tool_output(&mut self, out: &ToolOutput) {
        for source in &out.sources {
            if let Some(url) = &source.url {
                self.allowed_urls.insert(url.clone());
            }
        }
    }
}

#[derive(Debug)]
pub struct Agent {
    registry: ToolRegistry,
    state: State,
}

impl Agent {
    pub fn new(registry: ToolRegistry) -> Self {
        Self {
            registry,
            state: State::default(),
        }
    }

    pub fn registry(&self) -> &ToolRegistry {
        &self.registry
    }

    pub fn state(&self) -> &State {
        &self.state
    }

    /// Records the user message. No model call yet.
    pub fn handle(&mut self, user_input: &str) -> Result<String, CoreError> {
        let message = Message::new(Role::User, user_input);
        self.state.messages.push(message);
        Ok("Yersu is not connected to a model yet.".into())
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::{Agent, State};
    use crate::message::Role;
    use crate::registry::ToolRegistry;
    use yersu_types::{LicenseTier, Source, ToolOutput};

    #[test]
    fn record_tool_output_collects_urls() {
        let mut state = State::default();
        let out = ToolOutput {
            content: serde_json::json!({}),
            sources: vec![Source {
                id: "kaynak-1".into(),
                title: "Example".into(),
                url: Some("https://example.com/a".into()),
                license_tier: LicenseTier::Open,
                license: Some("CC-BY-4.0".into()),
                publisher: None,
                authors: Vec::new(),
                year: None,
                accessed: "2026-01-01".into(),
                notes: None,
            }],
        };
        state.record_tool_output(&out);
        assert!(state.allowed_urls.contains("https://example.com/a"));
    }

    #[test]
    fn handle_appends_user_message() {
        let mut agent = Agent::new(ToolRegistry::new());
        let reply = agent.handle("merhaba").unwrap();
        assert_eq!(reply, "Yersu is not connected to a model yet.");
        assert_eq!(agent.state().messages.len(), 1);
        assert_eq!(agent.state().messages[0].role, Role::User);
        assert_eq!(agent.state().messages[0].content, "merhaba");
    }
}
