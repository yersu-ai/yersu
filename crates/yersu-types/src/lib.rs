//! Shared vocabulary for Yersu: source records, tool specs and the `Tool` trait.
//!
//! Does not do: any I/O, retrieval or agent logic.

pub mod source;
pub mod tool;

pub use source::{LicenseTier, Source, SourceList};
pub use tool::{Tool, ToolError, ToolOutput, ToolSpec};
