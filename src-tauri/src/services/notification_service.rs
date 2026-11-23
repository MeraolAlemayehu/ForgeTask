//! Deadline digest. Building the message is pure and unit-tested; sending is done by the
//! Tauri layer so this module has no dependency on the desktop runtime.

use chrono::{Duration, NaiveDate};
use sqlx::SqlitePool;

use crate::errors::AppResult;
use crate::models::task::{Task, TaskFilter, TaskStatus};
use crate::services::{settings_service, task_service};
use crate::utils::dates::fmt_date;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Digest {
    pub overdue: usize,
    pub due_today: usize,
    pub upcoming: usize,
    pub title: String,
    pub body: String,
}

fn plural(n: usize, word: &str) -> String {
    format!("{n} {word}")
}

/// `tasks` must be open tasks with a due date no later than the notification horizon.
pub fn build_digest(tasks: &[Task], today: NaiveDate) -> Option<Digest> {
    let t = fmt_date(today);
    let mut sorted: Vec<&Task> = tasks.iter().filter(|x| x.status.is_open() && x.due_date.is_some()).collect();
    sorted.sort_by(|a, b| a.due_date.cmp(&b.due_date).then(b.priority.rank().cmp(&a.priority.rank())));
    if sorted.is_empty() {
        return None;
    }
    let overdue = sorted.iter().filter(|x| x.due_date.as_deref() < Some(t.as_str())).count();
    let due_today = sorted.iter().filter(|x| x.due_date.as_deref() == Some(t.as_str())).count();
    let upcoming = sorted.len() - overdue - due_today;

    let mut parts = Vec::new();
    if overdue > 0 {
        parts.push(format!("{} overdue", overdue));
    }
    if due_today > 0 {
        parts.push(format!("{} due today", due_today));
    }
    if upcoming > 0 {
        parts.push(format!("{} coming up", upcoming));
    }
    let title = if sorted.len() == 1 {
        "1 task needs your attention".to_string()
    } else {
        format!("{} need your attention", plural(sorted.len(), "tasks"))
    };
    let body = format!("{}. First up: {}", parts.join(", "), sorted[0].title);
    Some(Digest { overdue, due_today, upcoming, title, body })
}

pub async fn compute_digest(pool: &SqlitePool, today: NaiveDate, days_before: i64) -> AppResult<Option<Digest>> {
    let tasks = task_service::list_on(
        pool,
        &TaskFilter {
            statuses: vec![TaskStatus::Backlog, TaskStatus::Todo, TaskStatus::InProgress],
            due_to: Some(fmt_date(today + Duration::days(days_before.clamp(0, 30)))),
            sort_by: Some("due_date".into()),
            ..Default::default()
        },
        today,
    )
    .await?;
    Ok(build_digest(&tasks, today))
}

/// Decides whether a digest should be sent now and returns it. The caller records the day
/// via `mark_sent` after delivering, so each day produces at most one notification.
pub async fn due_digest(pool: &SqlitePool, today: NaiveDate) -> AppResult<Option<Digest>> {
    let settings = settings_service::get_all(pool).await?;
    if settings.get("notifications_enabled").map(String::as_str) != Some("true") {
        return Ok(None);
    }
    if settings_service::get_internal(pool, "last_digest_date").await?.as_deref() == Some(fmt_date(today).as_str()) {
        return Ok(None);
    }
    let days = settings.get("notify_days_before").and_then(|v| v.parse::<i64>().ok()).unwrap_or(1);
    compute_digest(pool, today, days).await
}

pub async fn mark_sent(pool: &SqlitePool, today: NaiveDate) -> AppResult<()> {
    settings_service::set_internal(pool, "last_digest_date", &fmt_date(today)).await
}
