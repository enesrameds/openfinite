pub mod console_page;
pub mod docs;
pub mod models_endpoint;

pub use console_page::{parse_console_page, ConsoleIntel, ConsoleRow, LimitValue};
pub use docs::{parse_docs, DocsIntel};
pub use models_endpoint::{parse_models_endpoint, ParsedModels, RawGoMetadata, RawModel};

use thiserror::Error;

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum ParseError {
    #[error("invalid source payload: {0}")]
    Invalid(String),
    #[error("source payload contained no usable data: {0}")]
    Empty(String),
}

/// Normalize a display name for conservative cross-source matching.
///
/// Only letters and digits are kept, case-insensitively. This maps names such as
/// `GPT-6 Luna` and `GPT 6 Luna` to the same key without fuzzy guessing.
pub fn normalize_model_name(value: &str) -> String {
    value
        .chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(|c| c.to_lowercase())
        .collect()
}

pub fn parse_optional_f64(value: Option<&serde_json::Value>) -> Option<f64> {
    match value {
        Some(serde_json::Value::Number(n)) => n.as_f64(),
        Some(serde_json::Value::String(s)) => s.trim().parse::<f64>().ok(),
        _ => None,
    }
}
