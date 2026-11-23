//! Input validation and normalisation shared by services and the importer.

use crate::errors::{AppError, AppResult};
use crate::utils::dates::{fmt_date, parse_date};

pub const MAX_TITLE: usize = 200;
pub const MAX_DESCRIPTION: usize = 10_000;
pub const MAX_NAME: usize = 100;
pub const MAX_LABEL: usize = 40;
pub const MAX_TAGS_PER_TASK: usize = 20;

/// Trims, requires non-empty and enforces a maximum length in characters.
pub fn required_text(label: &str, value: &str, max: usize) -> AppResult<String> {
    let v = value.trim();
    if v.is_empty() {
        return Err(AppError::validation(format!("{label} is required")));
    }
    if v.chars().count() > max {
        return Err(AppError::validation(format!("{label} must be at most {max} characters")));
    }
    Ok(v.to_string())
}

/// Trims and enforces a maximum length; empty is allowed.
pub fn optional_text(label: &str, value: &str, max: usize) -> AppResult<String> {
    let v = value.trim();
    if v.chars().count() > max {
        return Err(AppError::validation(format!("{label} must be at most {max} characters")));
    }
    Ok(v.to_string())
}

/// Empty / whitespace-only strings become `None`; otherwise the value must be `YYYY-MM-DD`.
pub fn optional_date(label: &str, value: Option<&str>) -> AppResult<Option<String>> {
    match value.map(str::trim).filter(|v| !v.is_empty()) {
        None => Ok(None),
        Some(v) => parse_date(v)
            .map(|d| Some(fmt_date(d)))
            .ok_or_else(|| AppError::validation(format!("{label} must be a valid date (YYYY-MM-DD)"))),
    }
}

/// Validates `#RRGGBB` and normalises it to upper case. `None` falls back to `default`.
pub fn color(value: Option<&str>, default: &str) -> AppResult<String> {
    match value.map(str::trim).filter(|v| !v.is_empty()) {
        None => Ok(default.to_uppercase()),
        Some(v) => {
            let ok = v.len() == 7
                && v.starts_with('#')
                && v[1..].chars().all(|c| c.is_ascii_hexdigit());
            if ok {
                Ok(v.to_uppercase())
            } else {
                Err(AppError::validation("Color must be a hex value like #8B7CFF"))
            }
        }
    }
}

/// Empty strings become `None`.
pub fn optional_id(value: Option<&str>) -> Option<String> {
    value.map(str::trim).filter(|v| !v.is_empty()).map(str::to_string)
}

pub fn require_uuid(label: &str, value: &str) -> AppResult<()> {
    uuid::Uuid::parse_str(value.trim())
        .map(|_| ())
        .map_err(|_| AppError::validation(format!("{label} has an invalid id '{value}'")))
}
