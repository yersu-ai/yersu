//! Chat model contract. The Ollama client comes in Faz 1.

use serde::{Deserialize, Serialize};
use yersu_types::ToolSpec;

use crate::agent::CoreError;
use crate::message::Message;

/// A tool call requested by the model.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolCall {
    pub name: String,
    pub arguments: serde_json::Value,
}

/// One reply from the model.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelReply {
    pub content: String,
    pub tool_calls: Vec<ToolCall>,
}

/// Chat model backend. The Ollama client comes in Faz 1.
pub trait ModelClient {
    fn chat(&self, messages: &[Message], tools: &[ToolSpec]) -> Result<ModelReply, CoreError>;
}
