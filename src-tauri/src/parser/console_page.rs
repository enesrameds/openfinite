use std::collections::BTreeMap;

use chrono::Utc;
use scraper::{Html, Selector};

use crate::parser::ParseError;

#[derive(Debug, Clone, PartialEq)]
pub enum LimitValue {
    Numeric(f64),
    Unlimited,
    Unknown,
}

impl LimitValue {
    pub fn is_unlimited(&self) -> bool {
        matches!(self, LimitValue::Unlimited)
    }

    pub fn numeric(&self) -> Option<f64> {
        match self {
            LimitValue::Numeric(value) => Some(*value),
            _ => None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct ConsoleRow {
    pub id: String,
    pub name: String,
    pub notes: Vec<String>,
    pub go_requests: LimitValue,
    pub go_plus_requests: LimitValue,
    pub go_monthly: LimitValue,
    pub go_plus_monthly: LimitValue,
}

impl ConsoleRow {
    pub fn has_note(&self, note: &str) -> bool {
        self.notes
            .iter()
            .any(|value| value.eq_ignore_ascii_case(note))
    }
}

#[derive(Debug, Clone)]
pub struct ConsoleIntel {
    pub rows: BTreeMap<String, ConsoleRow>,
    pub free_models_daily_limit: bool,
    pub observed_at: String,
}

pub fn parse_console_page(payload: &str) -> Result<ConsoleIntel, ParseError> {
    if payload.trim().is_empty() {
        return Err(ParseError::Empty("the Console page was empty".into()));
    }

    let document = Html::parse_document(payload);
    let row_selector = Selector::parse("tr[data-layer=\"model-row\"]")
        .map_err(|error| ParseError::Invalid(format!("invalid row selector: {error}")))?;
    let name_selector = Selector::parse(".console-go-models-model-name")
        .map_err(|error| ParseError::Invalid(format!("invalid name selector: {error}")))?;
    let note_selector = Selector::parse("[data-note]")
        .map_err(|error| ParseError::Invalid(format!("invalid note selector: {error}")))?;
    let requests_selector = Selector::parse("td[data-allowance-type=\"requests\"] span.sr-only")
        .map_err(|error| ParseError::Invalid(format!("invalid requests selector: {error}")))?;
    let usage_selector = Selector::parse("td[data-allowance-type=\"usage\"] span.sr-only")
        .map_err(|error| ParseError::Invalid(format!("invalid usage selector: {error}")))?;

    let mut rows = BTreeMap::new();
    for row in document.select(&row_selector) {
        let Some(id) = row.value().attr("data-model").map(str::trim) else {
            continue;
        };
        if id.is_empty() {
            continue;
        }

        let name = row
            .select(&name_selector)
            .next()
            .map(text_of)
            .filter(|value| !value.is_empty())
            .unwrap_or_else(|| id.to_string());

        let notes = row
            .select(&note_selector)
            .filter_map(|element| element.value().attr("data-note"))
            .map(|value| value.trim().to_lowercase())
            .filter(|value| !value.is_empty())
            .collect::<Vec<_>>();

        let requests = row
            .select(&requests_selector)
            .next()
            .map(text_of)
            .unwrap_or_default();
        let usage = row
            .select(&usage_selector)
            .next()
            .map(text_of)
            .unwrap_or_default();
        let (go_requests, go_plus_requests) = parse_plan_pair(&requests);
        let (go_monthly, go_plus_monthly) = parse_plan_pair(&usage);

        rows.insert(
            id.to_string(),
            ConsoleRow {
                id: id.to_string(),
                name,
                notes,
                go_requests,
                go_plus_requests,
                go_monthly,
                go_plus_monthly,
            },
        );
    }

    if rows.is_empty() {
        return Err(ParseError::Empty(
            "the Console page contained no recognizable model rows".into(),
        ));
    }

    let page_text = document
        .root_element()
        .text()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase();
    let free_models_daily_limit = page_text.contains("free models have a daily request limit");

    Ok(ConsoleIntel {
        rows,
        free_models_daily_limit,
        observed_at: Utc::now().to_rfc3339(),
    })
}

fn text_of(element: scraper::ElementRef<'_>) -> String {
    element
        .text()
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn parse_plan_pair(value: &str) -> (LimitValue, LimitValue) {
    let go = extract_plan_value(value, "Go:");
    let go_plus = extract_plan_value(value, "Go Plus:");
    (go, go_plus)
}

fn extract_plan_value(value: &str, label: &str) -> LimitValue {
    let Some(start) = value.find(label) else {
        return LimitValue::Unknown;
    };
    let rest = value[start + label.len()..].trim();
    let rest = rest.split(';').next().unwrap_or(rest).trim();
    parse_limit_value(rest)
}

fn parse_limit_value(value: &str) -> LimitValue {
    let value = value.trim();
    if value.is_empty() {
        return LimitValue::Unknown;
    }
    if value.contains('∞') || value.eq_ignore_ascii_case("unlimited") {
        return LimitValue::Unlimited;
    }
    let cleaned = value
        .trim_start_matches('$')
        .replace(',', "")
        .trim()
        .to_string();
    match cleaned.parse::<f64>() {
        Ok(number) => LimitValue::Numeric(number),
        Err(_) => LimitValue::Unknown,
    }
}
