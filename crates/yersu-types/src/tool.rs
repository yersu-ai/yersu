//! Tool contract shared by every crate that offers or calls tools.

use serde::{Deserialize, Serialize};

use crate::source::Source;

/// Description of a tool the model may call.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolSpec {
    pub name: String,
    pub description: String,
    /// JSON Schema object for the tool's arguments.
    pub parameters: serde_json::Value,
}

/// Result of a tool call.
///
/// URLs the agent may show to the user must come from `sources` of some ToolOutput.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolOutput {
    pub content: serde_json::Value,
    pub sources: Vec<Source>,
}

/// Why a tool call failed.
#[derive(Debug, thiserror::Error)]
pub enum ToolError {
    #[error("invalid arguments: {0}")]
    InvalidArguments(String),
    #[error("tool not available: {0}")]
    Unavailable(String),
    #[error("tool failed: {0}")]
    Failed(String),
}

/// A callable tool.
///
/// Synchronous for now; async design is an open question in RFC-0002.
pub trait Tool: Send + Sync {
    fn spec(&self) -> ToolSpec;
    fn call(&self, args: serde_json::Value) -> Result<ToolOutput, ToolError>;
}
