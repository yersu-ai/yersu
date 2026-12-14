//! Climate and forecast tool (Open-Meteo). Not implemented yet.

use serde_json::json;
use yersu_types::{Tool, ToolError, ToolOutput, ToolSpec};

#[derive(Debug, Default)]
pub struct Climate;

impl Tool for Climate {
    fn spec(&self) -> ToolSpec {
        ToolSpec {
            name: "climate".into(),
            description: "Climate and forecast for a location (Open-Meteo).".into(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "latitude": { "type": "number" },
                    "longitude": { "type": "number" }
                },
                "required": ["latitude", "longitude"]
            }),
        }
    }

    fn call(&self, _args: serde_json::Value) -> Result<ToolOutput, ToolError> {
        Err(ToolError::Unavailable(
            "climate is not implemented yet".into(),
        ))
    }
}
