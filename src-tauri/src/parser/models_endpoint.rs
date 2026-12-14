use std::collections::BTreeMap;

use chrono::{DateTime, Utc};
use serde_json::Value;

use crate::models::{ModelCapabilities, ModelModalities, PlanValues};
use crate::parser::{parse_optional_f64, ParseError};

#[derive(Debug, Clone, Default)]
pub struct RawGoMetadata {
    pub monthly_usage: Option<PlanValues<f64>>,
    pub training: Option<bool>,
    pub zdr: Option<bool>,
    pub limited_regions: Option<bool>,
    pub featured: bool,
}

#[derive(Debug, Clone)]
pub struct RawModel {
    pub id: String,
    pub name: String,
    pub owned_by: Option<String>,
    pub canonical_id: Option<String>,
    pub model_type: Option<String>,
    pub description: Option<String>,
    pub family: Option<String>,
    pub created_at: Option<i64>,
    pub release_date: Option<String>,
    pub last_updated: Option<String>,
    pub knowledge: Option<String>,
    pub open_weights: Option<bool>,
    pub context_limit: Option<u64>,
    pub input_limit: Option<u64>,
    pub output_limit: Option<u64>,
    pub input_price: Option<f64>,
    pub output_price: Option<f64>,
    pub cache_read_price: Option<f64>,
    pub cache_write_price: Option<f64>,
    pub has_multipliers: bool,
    pub go: Option<RawGoMetadata>,
    pub modalities: ModelModalities,
    pub capabilities: ModelCapabilities,
    pub recommended_api: Option<String>,
    pub raw_status: Option<String>,
}

#[derive(Debug, Clone)]
pub struct ParsedModels {
    pub models: Vec<RawModel>,
    pub warnings: Vec<String>,
    pub observed_at: String,
}

pub fn parse_models_endpoint(payload: &str) -> Result<ParsedModels, ParseError> {
    let observed_at = Utc::now().to_rfc3339();
    let root: Value = serde_json::from_str(payload)
        .map_err(|error| ParseError::Invalid(format!("models JSON is not valid: {error}")))?;

    let data = root
        .get("data")
        .and_then(Value::as_array)
        .ok_or_else(|| ParseError::Invalid("expected a top-level `data` array".into()))?;

    if data.is_empty() {
        return Err(ParseError::Empty(
            "the models endpoint returned no models".into(),
        ));
    }
    if data.len() > 5_000 {
        return Err(ParseError::Invalid(
            "the models endpoint returned an implausible number of entries".into(),
        ));
    }

    let mut warnings = Vec::new();
    let mut by_id: BTreeMap<String, RawModel> = BTreeMap::new();

    for (index, item) in data.iter().enumerate() {
        match parse_model(item) {
            Ok(model) => {
                if let Some(previous) = by_id.insert(model.id.clone(), model.clone()) {
                    warnings.push(format!(
                        "Duplicate model id `{}` (entries {} and {}); kept the later entry.",
                        model.id,
                        previous.id,
                        index + 1
                    ));
                }
            }
            Err(message) => warnings.push(format!("Skipped model entry {}: {message}", index + 1)),
        }
    }

    if by_id.is_empty() {
        return Err(ParseError::Empty(
            "none of the model entries contained a usable id".into(),
        ));
    }

    Ok(ParsedModels {
        models: by_id.into_values().collect(),
        warnings,
        observed_at,
    })
}

fn parse_model(item: &Value) -> Result<RawModel, String> {
    let object = item
        .as_object()
        .ok_or_else(|| "entry is not an object".to_string())?;

    let id = object
        .get("id")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| "missing non-empty `id`".to_string())?
        .to_string();

    let name = object
        .get("name")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(ToOwned::to_owned)
        .unwrap_or_else(|| id.clone());

    let limit = object.get("limit");
    let cost = object.get("cost");
    let input = cost
        .and_then(|value| value.pointer("/text/input"))
        .and_then(Value::as_object);
    let output = cost
        .and_then(|value| value.pointer("/text/output"))
        .and_then(Value::as_object);

    let cache_write = input
        .and_then(|input| input.get("cache"))
        .and_then(|cache| {
            let write = cache.get("write")?;
            if write.is_number() {
                parse_optional_f64(Some(write))
            } else {
                write.as_object().and_then(|entries| {
                    entries
                        .values()
                        .filter_map(|value| parse_optional_f64(Some(value)))
                        .fold(None, |current: Option<f64>, value| {
                            Some(current.map_or(value, |old| old.min(value)))
                        })
                })
            }
        });

    let modalities_value = object.get("modalities");
    let modalities = ModelModalities {
        input: string_array(modalities_value.and_then(|value| value.get("input"))),
        output: string_array(modalities_value.and_then(|value| value.get("output"))),
    };

    let capabilities_value = object.get("capabilities");
    let capabilities = ModelCapabilities {
        tools: capabilities_value
            .and_then(|value| value.pointer("/tools/supported"))
            .and_then(Value::as_bool)
            .unwrap_or(false),
        reasoning: capabilities_value
            .and_then(|value| value.pointer("/reasoning/supported"))
            .and_then(Value::as_bool)
            .unwrap_or(false),
        structured_output: capabilities_value
            .and_then(|value| value.get("structured_output"))
            .and_then(Value::as_bool)
            .unwrap_or(false),
        reasoning_efforts: string_array(
            capabilities_value.and_then(|value| value.pointer("/reasoning/effort")),
        ),
    };

    Ok(RawModel {
        id,
        name,
        owned_by: string_field(object, "owned_by"),
        canonical_id: string_field(object, "canonical_id"),
        model_type: string_field(object, "type"),
        description: string_field(object, "description"),
        family: string_field(object, "family"),
        created_at: object.get("created").and_then(Value::as_i64),
        release_date: string_field(object, "release_date"),
        last_updated: string_field(object, "last_updated"),
        knowledge: string_field(object, "knowledge"),
        open_weights: object.get("open_weights").and_then(Value::as_bool),
        context_limit: u64_at(limit, "context"),
        input_limit: u64_at(limit, "input"),
        output_limit: u64_at(limit, "output"),
        input_price: input.and_then(|input| parse_optional_f64(input.get("price"))),
        output_price: output.and_then(|output| parse_optional_f64(output.get("price"))),
        cache_read_price: input
            .and_then(|input| input.get("cache"))
            .and_then(|cache| parse_optional_f64(cache.get("read"))),
        cache_write_price: cache_write,
        has_multipliers: cost
            .and_then(|value| value.get("multipliers"))
            .and_then(Value::as_array)
            .is_some_and(|value| !value.is_empty()),
        go: object.get("go").map(parse_go),
        modalities,
        capabilities,
        recommended_api: string_field(object, "recommended_api"),
        raw_status: string_field(object, "status"),
    })
}

fn parse_go(value: &Value) -> RawGoMetadata {
    let Some(object) = value.as_object() else {
        return RawGoMetadata::default();
    };

    let monthly_usage = object.get("monthly_usage").and_then(|usage| {
        if usage.is_null() {
            return None;
        }
        let usage = usage.as_object()?;
        let parsed = PlanValues {
            go: usage.get("go").and_then(Value::as_f64),
            go_plus: usage.get("go-plus").and_then(Value::as_f64),
            go_teams: usage.get("go-teams").and_then(Value::as_f64),
        };
        parsed.any().then_some(parsed)
    });

    RawGoMetadata {
        monthly_usage,
        training: object.get("training").and_then(Value::as_bool),
        zdr: object.get("zdr").and_then(Value::as_bool),
        limited_regions: object.get("limited_regions").and_then(Value::as_bool),
        featured: object
            .get("featured")
            .and_then(Value::as_bool)
            .unwrap_or(false),
    }
}

fn string_field(object: &serde_json::Map<String, Value>, key: &str) -> Option<String> {
    object
        .get(key)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(ToOwned::to_owned)
}

fn string_array(value: Option<&Value>) -> Vec<String> {
    value
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(Value::as_str)
                .map(ToOwned::to_owned)
                .collect()
        })
        .unwrap_or_default()
}

fn u64_at(value: Option<&Value>, key: &str) -> Option<u64> {
    value.and_then(|value| value.get(key)).and_then(|value| {
        value
            .as_u64()
            .or_else(|| value.as_f64().filter(|n| *n >= 0.0).map(|n| n as u64))
    })
}

pub fn now_rfc3339() -> String {
    Utc::now().to_rfc3339()
}

pub fn parse_timestamp(value: &str) -> Option<DateTime<Utc>> {
    DateTime::parse_from_rfc3339(value)
        .ok()
        .map(|value| value.with_timezone(&Utc))
}
