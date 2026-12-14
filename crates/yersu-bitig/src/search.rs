//! In-memory knowledge base and the `knowledge_search` tool.

use serde::{Deserialize, Serialize};
use yersu_types::{Tool, ToolError, ToolOutput, ToolSpec};

use crate::pack::Pack;

/// One retrieved passage with its provenance.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Passage {
    pub pack: String,
    pub fact_id: String,
    pub text: String,
    pub sources: Vec<String>,
    pub score: f32,
}

/// Knowledge base over loaded packs, kept in memory.
#[derive(Debug, Default)]
pub struct KnowledgeBase {
    packs: Vec<Pack>,
}

impl KnowledgeBase {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_pack(&mut self, pack: Pack) {
        self.packs.push(pack);
    }

    pub fn packs(&self) -> &[Pack] {
        &self.packs
    }

    /// Retrieval is not implemented yet; always returns an empty list.
    pub fn search(&self, _query: &str, _limit: usize) -> Vec<Passage> {
        Vec::new()
    }
}

/// Tool exposing the knowledge base to the agent. The `Tool` trait lives in
/// yersu-types so bitig can offer a tool without depending on tools or core.
#[derive(Debug, Default)]
pub struct KnowledgeSearch;

impl Tool for KnowledgeSearch {
    fn spec(&self) -> ToolSpec {
        ToolSpec {
            name: "knowledge_search".into(),
            description: "Search local knowledge packs for sourced facts.".into(),
            parameters: serde_json::json!({
                "type": "object",
                "properties": {
                    "query": { "type": "string" }
                },
                "required": ["query"]
            }),
        }
    }

    fn call(&self, _args: serde_json::Value) -> Result<ToolOutput, ToolError> {
        Err(ToolError::Unavailable(
            "knowledge_search is not implemented yet".into(),
        ))
    }
}
