use std::collections::BTreeMap;

use chrono::Utc;
use regex::Regex;

use crate::parser::{normalize_model_name, ParseError};

#[derive(Debug, Clone)]
pub struct DocsIntel {
    /// Normalized model name -> raw statements from the docs.
    pub statements: BTreeMap<String, Vec<String>>,
    pub free_models_daily_limit: bool,
    pub observed_at: String,
}

pub fn parse_docs(payload: &str) -> Result<DocsIntel, ParseError> {
    let trimmed = payload.trim();
    if trimmed.is_empty() {
        return Err(ParseError::Empty("the Go documentation was empty".into()));
    }
    if trimmed.starts_with("<!DOCTYPE html") || trimmed.starts_with("<html") {
        return Err(ParseError::Invalid(
            "expected Go documentation Markdown but received HTML".into(),
        ));
    }

    let statement_regex = Regex::new(r"\*\*([^*\n]+?):\*\*\s*([^\n]*)")
        .map_err(|error| ParseError::Invalid(format!("invalid docs pattern: {error}")))?;
    let mut statements: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for capture in statement_regex.captures_iter(payload) {
        let name = capture
            .get(1)
            .map(|value| value.as_str())
            .unwrap_or_default();
        let statement = capture
            .get(2)
            .map(|value| value.as_str())
            .unwrap_or_default();
        let key = normalize_model_name(name);
        if key.is_empty() {
            continue;
        }
        statements
            .entry(key)
            .or_default()
            .push(statement.trim().to_string());
    }

    let lower = payload.to_lowercase();
    let free_models_daily_limit = lower.contains("free models have a daily request limit");

    Ok(DocsIntel {
        statements,
        free_models_daily_limit,
        observed_at: Utc::now().to_rfc3339(),
    })
}
