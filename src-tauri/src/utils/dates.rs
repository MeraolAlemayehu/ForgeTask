//! Date and timestamp helpers.
//!
//! Calendar dates are plain `YYYY-MM-DD` strings in the user's local time zone.
//! Timestamps are stored in UTC (`2026-03-01T09:30:00.000Z`) so that string
//! comparison in SQL is chronological.

use chrono::{DateTime, Datelike, Duration, Local, Months, NaiveDate, SecondsFormat, Utc};

pub const DATE_FORMAT: &str = "%Y-%m-%d";

pub fn now_utc_string() -> String {
    Utc::now().to_rfc3339_opts(SecondsFormat::Millis, true)
}

pub fn today_local() -> NaiveDate {
    Local::now().date_naive()
}

pub fn fmt_date(d: NaiveDate) -> String {
    d.format(DATE_FORMAT).to_string()
}

pub fn parse_date(s: &str) -> Option<NaiveDate> {
    NaiveDate::parse_from_str(s.trim(), DATE_FORMAT).ok()
}

/// Local calendar date on which the given RFC 3339 timestamp falls.
pub fn local_date_of(ts: &str) -> Option<NaiveDate> {
    DateTime::parse_from_rfc3339(ts)
        .ok()
        .map(|dt| dt.with_timezone(&Local).date_naive())
}

/// Re-formats any RFC 3339 timestamp as UTC with millisecond precision.
pub fn normalize_timestamp(ts: &str) -> Option<String> {
    DateTime::parse_from_rfc3339(ts.trim())
        .ok()
        .map(|dt| dt.with_timezone(&Utc).to_rfc3339_opts(SecondsFormat::Millis, true))
}

/// Monday of the week containing `d`.
pub fn week_start(d: NaiveDate) -> NaiveDate {
    d - Duration::days(d.weekday().num_days_from_monday() as i64)
}

pub fn month_start(d: NaiveDate) -> NaiveDate {
    d.with_day(1).unwrap_or(d)
}

pub fn add_months(d: NaiveDate, n: i32) -> NaiveDate {
    let m = Months::new(n.unsigned_abs());
    let r = if n >= 0 { d.checked_add_months(m) } else { d.checked_sub_months(m) };
    r.unwrap_or(d)
}

/// A coarse UTC lower bound (two days before `today`) used to pre-filter
/// "completed today" in SQL before the exact local-date check in Rust.
pub fn coarse_utc_lower_bound(today: NaiveDate) -> String {
    let d = today - Duration::days(2);
    format!("{}T00:00:00.000Z", fmt_date(d))
}
