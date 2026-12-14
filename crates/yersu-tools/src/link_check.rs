//! URL reachability and product match check. Not implemented yet.

use serde_json::json;
use yersu_types::{Tool, ToolError, ToolOutput, ToolSpec};

#[derive(Debug, Default)]
pub struct LinkCheck;

impl Tool for LinkCheck {
    fn spec(&self) -> ToolSpec {
        ToolSpec {
            name: "link_check".into(),
            description: "Verify a URL is reachable and matches the product.".into(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "url": { "type": "string" }
                },
                "required": ["url"]
            }),
        }
    }

    fn call(&self, _args: serde_json::Value) -> Result<ToolOutput, ToolError> {
        Err(ToolError::Unavailable(
            "link_check is not implemented yet".into(),
        ))
    }
}
