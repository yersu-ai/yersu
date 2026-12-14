//! Knowledge packs, matching `schemas/pack.schema.json`.

use serde::{Deserialize, Serialize};

/// Top-level directory under `packs/`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PackCategory {
    Ekin,
    Hayvan,
}

/// Review state of a pack.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PackStatus {
    Draft,
    Review,
    Approved,
}

/// Names used to find the pack.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PackNames {
    pub tr: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub en: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scientific: Option<String>,
}

/// One claim, in our own words, backed by at least one source.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Fact {
    pub id: String,
    pub topic: String,
    pub statement: String,
    pub sources: Vec<String>,
    /// Health or medicine related: no exact doses or numbers, refer to an expert.
    #[serde(default)]
    pub sensitive: bool,
}

/// A sourced knowledge pack about one crop or animal.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pack {
    pub schema_version: u32,
    pub id: String,
    pub category: PackCategory,
    pub names: PackNames,
    pub status: PackStatus,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
    pub facts: Vec<Fact>,
}

impl Pack {
    /// Pack key `"<category>/<id>"`, e.g. `"ekin/domates"`.
    pub fn key(&self) -> String {
        let category = match self.category {
            PackCategory::Ekin => "ekin",
            PackCategory::Hayvan => "hayvan",
        };
        format!("{category}/{}", self.id)
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::{Fact, Pack, PackCategory, PackNames, PackStatus};

    fn sample_pack() -> Pack {
        Pack {
            schema_version: 1,
            id: "domates".into(),
            category: PackCategory::Ekin,
            names: PackNames {
                tr: "Domates".into(),
                en: None,
                scientific: None,
            },
            status: PackStatus::Draft,
            summary: None,
            facts: vec![Fact {
                id: "isik-1".into(),
                topic: "isik".into(),
                statement: "Tomatoes need direct sun.".into(),
                sources: vec!["kaynak-1".into()],
                sensitive: false,
            }],
        }
    }

    fn enum_strings(value: &serde_json::Value) -> Vec<String> {
        value
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_str().unwrap().to_owned())
            .collect()
    }

    fn serialized<T: serde::Serialize>(value: &T) -> String {
        let value = serde_json::to_value(value).unwrap();
        value.as_str().unwrap().to_owned()
    }

    #[test]
    fn key_is_category_slash_id() {
        assert_eq!(sample_pack().key(), "ekin/domates");
    }

    #[test]
    fn enums_match_schema() {
        let raw = include_str!("../../../schemas/pack.schema.json");
        let schema: serde_json::Value = serde_json::from_str(raw).unwrap();

        let categories: Vec<String> = [PackCategory::Ekin, PackCategory::Hayvan]
            .iter()
            .map(serialized)
            .collect();
        assert_eq!(
            categories,
            enum_strings(&schema["properties"]["category"]["enum"])
        );

        let statuses: Vec<String> = [PackStatus::Draft, PackStatus::Review, PackStatus::Approved]
            .iter()
            .map(serialized)
            .collect();
        assert_eq!(
            statuses,
            enum_strings(&schema["properties"]["status"]["enum"])
        );
    }
}
