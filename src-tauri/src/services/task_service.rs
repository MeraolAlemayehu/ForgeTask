use chrono::{Duration, NaiveDate};
use sqlx::SqlitePool;
use uuid::Uuid;

use crate::errors::{AppError, AppResult};
use crate::models::task::{
    Priority, Task, TaskFilter, TaskInput, TaskRecord, TaskStatus, TodayOverview,
};
use crate::repositories::{activity_repo, task_repo};
use crate::services::settings_service;
use crate::utils::dates::{coarse_utc_lower_bound, fmt_date, local_date_of, now_utc_string, today_local};
use crate::utils::validation::{self as v, MAX_DESCRIPTION, MAX_TAGS_PER_TASK, MAX_TITLE};

struct ValidInput {
    title: String,
    description: String,
    status: Option<TaskStatus>,
    priority: Option<Priority>,
    due_date: Option<String>,
    project_id: Option<String>,
    category_id: Option<String>,
    tag_ids: Vec<String>,
}

fn validate(input: &TaskInput) -> AppResult<ValidInput> {
    let mut tag_ids: Vec<String> = Vec::new();
    for id in &input.tag_ids {
        let id = id.trim();
        if !id.is_empty() && !tag_ids.iter().any(|t| t == id) {
            tag_ids.push(id.to_string());
        }
    }
    if tag_ids.len() > MAX_TAGS_PER_TASK {
        return Err(AppError::validation(format!(
            "A task can have at most {MAX_TAGS_PER_TASK} tags"
        )));
    }
    Ok(ValidInput {
        title: v::required_text("Title", &input.title, MAX_TITLE)?,
        description: v::optional_text("Description", &input.description, MAX_DESCRIPTION)?,
        status: input.status,
        priority: input.priority,
        due_date: v::optional_date("Due date", input.due_date.as_deref())?,
        project_id: v::optional_id(input.project_id.as_deref()),
        category_id: v::optional_id(input.category_id.as_deref()),
        tag_ids,
    })
}

pub fn status_label(s: TaskStatus) -> &'static str {
    match s {
        TaskStatus::Backlog => "Backlog",
        TaskStatus::Todo => "To Do",
        TaskStatus::InProgress => "In Progress",
        TaskStatus::Completed => "Completed",
        TaskStatus::Cancelled => "Cancelled",
    }
}

/// Moves a record to `new`, maintaining `completed_at`.
fn apply_status(rec: &mut TaskRecord, new: TaskStatus, now: &str) {
    if rec.status != new {
        rec.completed_at = if new == TaskStatus::Completed { Some(now.to_string()) } else { None };
        rec.status = new;
    } else if new == TaskStatus::Completed && rec.completed_at.is_none() {
        rec.completed_at = Some(now.to_string());
    }
}

async fn log_status_change(
    conn: &mut sqlx::SqliteConnection,
    rec: &TaskRecord,
    old: TaskStatus,
) -> AppResult<()> {
    let (action, msg) = match (old, rec.status) {
        (_, TaskStatus::Completed) => ("completed", format!("Completed “{}”", rec.title)),
        (TaskStatus::Completed, s) if s.is_open() => ("reopened", format!("Reopened “{}”", rec.title)),
        (_, TaskStatus::Cancelled) => ("cancelled", format!("Cancelled “{}”", rec.title)),
        (_, s) => ("moved", format!("Moved “{}” to {}", rec.title, status_label(s))),
    };
    activity_repo::log(conn, "task", &rec.id, action, &msg).await
}

pub async fn create(pool: &SqlitePool, input: TaskInput) -> AppResult<Task> {
    let valid = validate(&input)?;
    let priority = match valid.priority {
        Some(p) => p,
        None => settings_service::default_priority(pool).await,
    };
    let status = valid.status.unwrap_or(TaskStatus::Todo);
    let now = now_utc_string();

    let mut tx = pool.begin().await?;
    let position = task_repo::max_position(&mut tx).await? + 1024.0;
    let rec = TaskRecord {
        id: Uuid::new_v4().to_string(),
        title: valid.title,
        description: valid.description,
        status,
        priority,
        due_date: valid.due_date,
        created_at: now.clone(),
        updated_at: now.clone(),
        completed_at: (status == TaskStatus::Completed).then(|| now.clone()),
        project_id: valid.project_id,
        category_id: valid.category_id,
        position,
    };
    task_repo::insert(&mut tx, &rec).await?;
    task_repo::set_tags(&mut tx, &rec.id, &valid.tag_ids).await?;
    activity_repo::log(&mut tx, "task", &rec.id, "created", &format!("Created “{}”", rec.title)).await?;
    let task = task_repo::get(&mut tx, &rec.id)
        .await?
        .ok_or_else(|| AppError::Internal("Task vanished after insert".into()))?;
    tx.commit().await?;
    Ok(task)
}

pub async fn update(pool: &SqlitePool, id: &str, input: TaskInput) -> AppResult<Task> {
    let valid = validate(&input)?;
    let now = now_utc_string();

    let mut tx = pool.begin().await?;
    let existing = task_repo::get(&mut tx, id).await?.ok_or_else(|| AppError::not_found("Task"))?;
    let old_status = existing.status;
    let mut rec = TaskRecord::from(&existing);
    rec.title = valid.title;
    rec.description = valid.description;
    rec.priority = valid.priority.unwrap_or(existing.priority);
    rec.due_date = valid.due_date;
    rec.project_id = valid.project_id;
    rec.category_id = valid.category_id;
    rec.updated_at = now.clone();
    apply_status(&mut rec, valid.status.unwrap_or(old_status), &now);

    task_repo::update(&mut tx, &rec).await?;
    task_repo::set_tags(&mut tx, id, &valid.tag_ids).await?;
    if rec.status != old_status {
        log_status_change(&mut tx, &rec, old_status).await?;
    } else {
        activity_repo::log(&mut tx, "task", id, "updated", &format!("Updated “{}”", rec.title)).await?;
    }
    let task = task_repo::get(&mut tx, id).await?.ok_or_else(|| AppError::not_found("Task"))?;
    tx.commit().await?;
    Ok(task)
}

/// Completes, reopens, cancels or moves a task to another status.
pub async fn set_status(pool: &SqlitePool, id: &str, status: TaskStatus) -> AppResult<Task> {
    move_task(pool, id, status, None).await
}

/// Kanban move: changes status and, optionally, the manual sort position.
pub async fn move_task(
    pool: &SqlitePool,
    id: &str,
    status: TaskStatus,
    position: Option<f64>,
) -> AppResult<Task> {
    if let Some(p) = position {
        if !p.is_finite() {
            return Err(AppError::validation("Position must be a finite number"));
        }
    }
    let now = now_utc_string();
    let mut tx = pool.begin().await?;
    let existing = task_repo::get(&mut tx, id).await?.ok_or_else(|| AppError::not_found("Task"))?;
    let old_status = existing.status;
    let mut rec = TaskRecord::from(&existing);
    apply_status(&mut rec, status, &now);
    if let Some(p) = position {
        rec.position = p;
    }
    if rec.status != old_status || position.is_some() {
        rec.updated_at = now;
        task_repo::update(&mut tx, &rec).await?;
        if rec.status != old_status {
            log_status_change(&mut tx, &rec, old_status).await?;
        }
    }
    let task = task_repo::get(&mut tx, id).await?.ok_or_else(|| AppError::not_found("Task"))?;
    tx.commit().await?;
    Ok(task)
}

pub async fn delete(pool: &SqlitePool, id: &str) -> AppResult<()> {
    let mut tx = pool.begin().await?;
    let existing = task_repo::get(&mut tx, id).await?.ok_or_else(|| AppError::not_found("Task"))?;
    task_repo::delete(&mut tx, id).await?;
    activity_repo::log(&mut tx, "task", id, "deleted", &format!("Deleted “{}”", existing.title)).await?;
    tx.commit().await?;
    Ok(())
}

pub async fn get(pool: &SqlitePool, id: &str) -> AppResult<Task> {
    let mut conn = pool.acquire().await?;
    task_repo::get(&mut conn, id).await?.ok_or_else(|| AppError::not_found("Task"))
}

pub async fn list(pool: &SqlitePool, filter: &TaskFilter) -> AppResult<Vec<Task>> {
    list_on(pool, filter, today_local()).await
}

pub async fn list_on(pool: &SqlitePool, filter: &TaskFilter, today: NaiveDate) -> AppResult<Vec<Task>> {
    let mut conn = pool.acquire().await?;
    task_repo::list(&mut conn, filter, &fmt_date(today)).await
}

const OPEN: [TaskStatus; 3] = [TaskStatus::Backlog, TaskStatus::Todo, TaskStatus::InProgress];

pub async fn today_overview(pool: &SqlitePool, today: NaiveDate) -> AppResult<TodayOverview> {
    let t = fmt_date(today);
    let scheduled = list_on(
        pool,
        &TaskFilter {
            statuses: OPEN.to_vec(),
            due_from: Some(t.clone()),
            due_to: Some(t.clone()),
            sort_by: Some("priority".into()),
            descending: true,
            ..Default::default()
        },
        today,
    )
    .await?;
    let overdue = list_on(
        pool,
        &TaskFilter { overdue_only: true, sort_by: Some("due_date".into()), ..Default::default() },
        today,
    )
    .await?;
    let completed: Vec<Task> = list_on(
        pool,
        &TaskFilter {
            statuses: vec![TaskStatus::Completed],
            completed_from: Some(coarse_utc_lower_bound(today)),
            sort_by: Some("updated_at".into()),
            descending: true,
            ..Default::default()
        },
        today,
    )
    .await?
    .into_iter()
    .filter(|task| task.completed_at.as_deref().and_then(local_date_of) == Some(today))
    .collect();

    let mut priorities: Vec<Task> = scheduled
        .iter()
        .chain(overdue.iter())
        .filter(|task| task.priority.rank() >= Priority::High.rank())
        .cloned()
        .collect();
    priorities.sort_by(|a, b| b.priority.rank().cmp(&a.priority.rank()).then(a.due_date.cmp(&b.due_date)));

    let remaining = (scheduled.len() + overdue.len()) as i64;
    let done = completed.len() as i64;
    let progress = if remaining + done > 0 { done as f64 * 100.0 / (remaining + done) as f64 } else { 0.0 };
    Ok(TodayOverview { date: t, scheduled, overdue, completed, priorities, remaining, done, progress })
}

/// Open tasks due from tomorrow through `days` days ahead.
pub async fn upcoming(pool: &SqlitePool, today: NaiveDate, days: i64, limit: i64) -> AppResult<Vec<Task>> {
    list_on(
        pool,
        &TaskFilter {
            statuses: OPEN.to_vec(),
            due_from: Some(fmt_date(today + Duration::days(1))),
            due_to: Some(fmt_date(today + Duration::days(days))),
            sort_by: Some("due_date".into()),
            limit: Some(limit),
            ..Default::default()
        },
        today,
    )
    .await
}
