//! Knowledge base / RAG over sourced packs, plus a `knowledge_search` tool.
//!
//! Does not do: run the agent loop; no vector DB yet (LanceDB later, see RFC-0002).

pub mod pack;
pub mod search;
