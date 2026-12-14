//! Grow-log entries, matching `schemas/tamga.schema.json`.

use serde::{Deserialize, Serialize};

/// What happened. The `type` field selects the variant.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Event {
    Sowing {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        variety: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        quantity: Option<u32>,
    },
    Transplanting {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        container: Option<String>,
    },
    Watering {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        amount_ml: Option<f64>,
    },
    Fertilizing {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        product: Option<String>,
    },
    Pruning {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        part: Option<String>,
    },
    Observation {
        text: String,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        tags: Vec<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        photo: Option<String>,
    },
    Harvest {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        quantity: Option<u32>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        weight_g: Option<f64>,
    },
}

/// One entry in a user's grow log.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    pub schema_version: u32,
    pub id: String,
    pub subject: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pack: Option<String>,
    /// RFC 3339 date-time with offset. Plain string; no date crate yet.
    pub recorded_at: String,
    pub event: Event,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::{Entry, Event};

    #[test]
    fn watering_entry_round_trips() {
        let json = r#"{
            "schema_version": 1,
            "id": "e-1",
            "subject": "balkon-domates-1",
            "recorded_at": "2026-05-01T09:00:00+03:00",
            "event": { "type": "watering", "amount_ml": 500.0 }
        }"#;
        let entry: Entry = serde_json::from_str(json).unwrap();
        assert_eq!(
            entry.event,
            Event::Watering {
                amount_ml: Some(500.0)
            }
        );
        let value = serde_json::to_value(&entry).unwrap();
        let back: Entry = serde_json::from_value(value).unwrap();
        assert_eq!(back, entry);
    }

    #[test]
    fn event_types_match_schema() {
        let raw = include_str!("../../../schemas/tamga.schema.json");
        let schema: serde_json::Value = serde_json::from_str(raw).unwrap();
        let mut expected: Vec<String> = schema["$defs"]["event"]["oneOf"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v["properties"]["type"]["const"].as_str().unwrap())
            .map(|s| s.to_owned())
            .collect();
        let events = [
            Event::Sowing {
                variety: None,
                quantity: None,
            },
            Event::Transplanting { container: None },
            Event::Watering { amount_ml: None },
            Event::Fertilizing { product: None },
            Event::Pruning { part: None },
            Event::Observation {
                text: "Yapraklar sarardi.".into(),
                tags: Vec::new(),
                photo: None,
            },
            Event::Harvest {
                quantity: None,
                weight_g: None,
            },
        ];
        let mut actual: Vec<String> = events
            .iter()
            .map(|e| serde_json::to_value(e).unwrap())
            .map(|v| v["type"].as_str().unwrap().to_owned())
            .collect();
        expected.sort();
        actual.sort();
        assert_eq!(actual, expected);
    }
}
