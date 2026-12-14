//! Agent loop, tool registry and conversation state.
//!
//! Does not do: implement tools, retrieval or user interfaces.

pub mod agent;
pub mod message;
pub mod model;
pub mod registry;

pub use agent::{Agent, CoreError, State};
pub use message::{Message, Role};
pub use model::{ModelClient, ModelReply, ToolCall};
pub use registry::ToolRegistry;
