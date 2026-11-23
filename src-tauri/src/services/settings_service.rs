use std::collections::HashMap;
use std::str::FromStr;

use sqlx::SqlitePool;

use crate::errors::{AppError, AppResult};
use crate::models::task::Priority;
use crate::repositories::settings_repo;

/// User-editable settings and their defaults.
pub const DEFAULTS: &[(&str, &str)] = &[
    ("theme", "dark"),
    ("accent", "violet"),
    ("default_priority", "medium"),
    ("date_format", "mdy"),
    ("week_start", "monday"),
    ("notifications_enabled", "true"),
    ("notify_days_before", "1"),
    ("launch_at_startup", "false"),
    ("display_name", ""),
];

/// Bookkeeping keys the app writes itself; not accepted from the UI or from imports.
pub const INTERNAL_KEYS: &[&str] = &["last_digest_date"];

pub fn is_user_key(key: &str) -> bool {
    DEFAULTS.iter().any(|(k, _)| *k == key)
}

/// Validates a single setting and returns its normalised value.
pub fn validate(key: &str, value: &str) -> AppResult<String> {
    let v = value.trim();
    let one_of = |allowed: &[&str]| -> AppResult<String> {
        let lower = v.to_lowercase();
        if allowed.contains(&lower.as_str()) {
            Ok(lower)
        } else {
            Err(AppError::validation(format!("'{v}' is not a valid value for {key}")))
        }
    };
    match key {
        "theme" => one_of(&["dark", "light", "system"]),
        "accent" => one_of(&["violet", "teal"]),
        "default_priority" => Priority::from_str(&v.to_lowercase()).map(|p| p.as_str().to_string()),
        "date_format" => one_of(&["mdy", "dmy", "ymd"]),
        "week_start" => one_of(&["monday", "sunday"]),
        "notifications_enabled" | "launch_at_startup" => one_of(&["true", "false"]),
        "notify_days_before" => match v.parse::<u8>() {
            Ok(n) if n <= 7 => Ok(n.to_string()),
            _ => Err(AppError::validation("Notify days before must be between 0 and 7")),
        },
        "display_name" => {
            if v.chars().count() > 40 {
                Err(AppError::validation("Name must be at most 40 characters"))
            } else {
                Ok(v.to_string())
            }
        }
        _ => Err(AppError::validation(format!("Unknown setting '{key}'"))),
    }
}

/// Stored settings layered over defaults (internal keys excluded).
pub async fn get_all(pool: &SqlitePool) -> AppResult<HashMap<String, String>> {
    let mut conn = pool.acquire().await?;
    let stored = settings_repo::get_all(&mut conn).await?;
    let mut out: HashMap<String, String> =
        DEFAULTS.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect();
    for (k, v) in stored {
        if is_user_key(&k) {
            out.insert(k, v);
        }
    }
    Ok(out)
}

/// Validates every entry first, then writes them in one transaction.
pub async fn update(
    pool: &SqlitePool,
    values: HashMap<String, String>,
) -> AppResult<HashMap<String, String>> {
    let mut clean = Vec::with_capacity(values.len());
    for (k, v) in &values {
        clean.push((k.clone(), validate(k, v)?));
    }
    let mut tx = pool.begin().await?;
    for (k, v) in &clean {
        settings_repo::set(&mut tx, k, v).await?;
    }
    tx.commit().await?;
    get_all(pool).await
}

pub async fn default_priority(pool: &SqlitePool) -> Priority {
    get_all(pool)
        .await
        .ok()
        .and_then(|m| m.get("default_priority").and_then(|v| Priority::from_str(v).ok()))
        .unwrap_or(Priority::Medium)
}

pub async fn get_internal(pool: &SqlitePool, key: &str) -> AppResult<Option<String>> {
    let mut conn = pool.acquire().await?;
    Ok(settings_repo::get_all(&mut conn).await?.remove(key))
}

pub async fn set_internal(pool: &SqlitePool, key: &str, value: &str) -> AppResult<()> {
    debug_assert!(INTERNAL_KEYS.contains(&key));
    let mut conn = pool.acquire().await?;
    settings_repo::set(&mut conn, key, value).await
}
