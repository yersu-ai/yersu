//! Product search via a local SearXNG instance. Not implemented yet.

use serde_json::json;
use yersu_types::{Tool, ToolError, ToolOutput, ToolSpec};

#[derive(Debug, Default)]
pub struct ProductSearch;

impl Tool for ProductSearch {
    fn spec(&self) -> ToolSpec {
        ToolSpec {
            name: "product_search".into(),
            description: "Search products via a local SearXNG instance.".into(),
            parameters: json!({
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
            "product_search is not implemented yet".into(),
        ))
    }
}
