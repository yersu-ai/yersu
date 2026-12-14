//! Knowledge packs, matching `schemas/pack.schema.json`.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// Top-level directory under `packs/`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PackCategory {
    Crop,
    Livestock,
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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scientific: Option<String>,
    pub common: CommonNames,
}

/// Common names by language code. English is required; any other language is optional.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CommonNames {
    pub en: String,
    /// Other languages, keyed by language code (`tr`, `de`, `pt-BR`, ...).
    #[serde(flatten)]
    pub other: BTreeMap<String, String>,
}

impl CommonNames {
    /// Name in `lang`, falling back to English.
    pub fn get(&self, lang: &str) -> &str {
        if lang == "en" {
            return &self.en;
        }
        self.other.get(lang).map_or(&self.en, String::as_str)
    }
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
    /// Language of `statement` as a language code; `None` means English.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,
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
    /// Pack key `"<category>/<id>"`, e.g. `"crop/tomato"`.
    pub fn key(&self) -> String {
        let category = match self.category {
            PackCategory::Crop => "crop",
            PackCategory::Livestock => "livestock",
        };
        format!("{category}/{}", self.id)
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use std::collections::BTreeMap;

    use super::{CommonNames, Fact, Pack, PackCategory, PackNames, PackStatus};

    fn sample_pack() -> Pack {
        Pack {
            schema_version: 1,
            id: "tomato".into(),
            category: PackCategory::Crop,
            names: PackNames {
                scientific: None,
                common: CommonNames {
                    en: "Tomato".into(),
                    other: BTreeMap::from([("tr".to_owned(), "Domates".to_owned())]),
                },
            },
            status: PackStatus::Draft,
            summary: None,
            facts: vec![Fact {
                id: "example-fact".into(),
                topic: "example".into(),
                statement: "Example statement.".into(),
                sources: vec!["example-source".into()],
                sensitive: false,
                lang: None,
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
        assert_eq!(sample_pack().key(), "crop/tomato");
    }

    #[test]
    fn common_names_round_trip_and_fall_back_to_english() {
        let json = r#"{"en": "Tomato", "tr": "Domates", "pt-BR": "Tomate"}"#;
        let names: CommonNames = serde_json::from_str(json).unwrap();
        assert_eq!(names.get("tr"), "Domates");
        assert_eq!(names.get("pt-BR"), "Tomate");
        assert_eq!(names.get("de"), "Tomato");
        let back: CommonNames =
            serde_json::from_value(serde_json::to_value(&names).unwrap()).unwrap();
        assert_eq!(back, names);
    }

    #[test]
    fn english_common_name_is_required() {
        let json = r#"{"tr": "Domates"}"#;
        assert!(serde_json::from_str::<CommonNames>(json).is_err());
    }

    #[test]
    fn enums_match_schema() {
        let raw = include_str!("../../../schemas/pack.schema.json");
        let schema: serde_json::Value = serde_json::from_str(raw).unwrap();

        let categories: Vec<String> = [PackCategory::Crop, PackCategory::Livestock]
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
