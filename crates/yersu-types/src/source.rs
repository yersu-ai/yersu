//! Citable sources, matching `schemas/sources.schema.json`.

use serde::{Deserialize, Serialize};

/// Licensing tier of a source; rules in `docs/rfc/0004-veri-ve-kaynaklar.md`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LicenseTier {
    Open,
    FreeCopyrighted,
    Paywalled,
}

/// One citable source.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    pub id: String,
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    pub license_tier: LicenseTier,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub license: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub publisher: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub authors: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub year: Option<u16>,
    /// Date the source was last checked, `YYYY-MM-DD`. Plain string; no date crate yet.
    pub accessed: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
}

/// A pack's `sources.yaml`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SourceList {
    pub schema_version: u32,
    pub sources: Vec<Source>,
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::LicenseTier;

    fn serialized<T: serde::Serialize>(value: &T) -> String {
        let value = serde_json::to_value(value).unwrap();
        value.as_str().unwrap().to_owned()
    }

    #[test]
    fn license_tiers_match_schema() {
        let raw = include_str!("../../../schemas/sources.schema.json");
        let schema: serde_json::Value = serde_json::from_str(raw).unwrap();
        let expected: Vec<String> = schema["$defs"]["license_tier"]["enum"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_str().unwrap().to_owned())
            .collect();
        let variants = [
            LicenseTier::Open,
            LicenseTier::FreeCopyrighted,
            LicenseTier::Paywalled,
        ];
        let actual: Vec<String> = variants.iter().map(serialized).collect();
        assert_eq!(actual, expected);
    }
}
