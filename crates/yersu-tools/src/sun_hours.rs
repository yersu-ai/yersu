//! Daily direct sun hours for a balcony. Not implemented yet.

use serde_json::json;
use yersu_types::{Tool, ToolError, ToolOutput, ToolSpec};

#[derive(Debug, Default)]
pub struct SunHours;

impl Tool for SunHours {
    fn spec(&self) -> ToolSpec {
        ToolSpec {
            name: "sun_hours".into(),
            description: "Sun hours for a balcony from location and facing.".into(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "latitude": { "type": "number" },
                    "longitude": { "type": "number" },
                    "facing": {
                        "type": "string",
                        "enum": ["n", "ne", "e", "se", "s", "sw", "w", "nw"]
                    }
                },
                "required": ["latitude", "longitude", "facing"]
            }),
        }
    }

    fn call(&self, _args: serde_json::Value) -> Result<ToolOutput, ToolError> {
        Err(ToolError::Unavailable(
            "sun_hours is not implemented yet".into(),
        ))
    }
}
