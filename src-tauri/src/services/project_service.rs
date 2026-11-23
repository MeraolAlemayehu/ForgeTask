use sqlx::SqlitePool;
use uuid::Uuid;

use crate::errors::{AppError, AppResult};
use crate::models::project::{Project, ProjectInput, ProjectStatus, ProjectSummary};
use crate::repositories::{activity_repo, project_repo};
use crate::utils::dates::{fmt_date, now_utc_string, parse_date, today_local};
use crate::utils::validation::{self as v, MAX_DESCRIPTION, MAX_NAME};

pub const DEFAULT_COLOR: &str = "#8B7CFF";

/// Target date may not precede the start date.
pub fn check_dates(start: Option<&str>, target: Option<&str>) -> AppResult<()> {
    if let (Some(s), Some(t)) = (start.and_then(parse_date), target.and_then(parse_date)) {
        if t < s {
            return Err(AppError::validation("Target date must not be before the start date"));
        }
    }
    Ok(())
}

struct Valid {
    name: String,
    description: String,
    color: String,
    start_date: Option<String>,
    target_date: Option<String>,
}

fn validate(input: &ProjectInput) -> AppResult<Valid> {
    let start_date = v::optional_date("Start date", input.start_date.as_deref())?;
    let target_date = v::optional_date("Target date", input.target_date.as_deref())?;
    check_dates(start_date.as_deref(), target_date.as_deref())?;
    Ok(Valid {
        name: v::required_text("Project name", &input.name, MAX_NAME)?,
        description: v::optional_text("Description", &input.description, MAX_DESCRIPTION)?,
        color: v::color(input.color.as_deref(), DEFAULT_COLOR)?,
        start_date,
        target_date,
    })
}

pub async fn create(pool: &SqlitePool, input: ProjectInput) -> AppResult<ProjectSummary> {
    let valid = validate(&input)?;
    let project = Project {
        id: Uuid::new_v4().to_string(),
        name: valid.name,
        description: valid.description,
        color: valid.color,
        status: input.status.unwrap_or(ProjectStatus::Active),
        start_date: valid.start_date,
        target_date: valid.target_date,
        created_at: now_utc_string(),
    };
    let mut tx = pool.begin().await?;
    project_repo::insert(&mut tx, &project).await?;
    activity_repo::log(&mut tx, "project", &project.id, "created", &format!("Created project “{}”", project.name)).await?;
    let summary = summary_of(&mut tx, &project.id).await?;
    tx.commit().await?;
    Ok(summary)
}

pub async fn update(pool: &SqlitePool, id: &str, input: ProjectInput) -> AppResult<ProjectSummary> {
    let valid = validate(&input)?;
    let mut tx = pool.begin().await?;
    let existing = project_repo::get(&mut tx, id).await?.ok_or_else(|| AppError::not_found("Project"))?;
    let project = Project {
        id: existing.id.clone(),
        name: valid.name,
        description: valid.description,
        color: valid.color,
        status: input.status.unwrap_or(existing.status),
        start_date: valid.start_date,
        target_date: valid.target_date,
        created_at: existing.created_at,
    };
    project_repo::update(&mut tx, &project).await?;
    activity_repo::log(&mut tx, "project", id, "updated", &format!("Updated project “{}”", project.name)).await?;
    let summary = summary_of(&mut tx, id).await?;
    tx.commit().await?;
    Ok(summary)
}

/// Deleting a project keeps its tasks; they simply lose the project link.
pub async fn delete(pool: &SqlitePool, id: &str) -> AppResult<()> {
    let mut tx = pool.begin().await?;
    let existing = project_repo::get(&mut tx, id).await?.ok_or_else(|| AppError::not_found("Project"))?;
    project_repo::delete(&mut tx, id).await?;
    activity_repo::log(&mut tx, "project", id, "deleted", &format!("Deleted project “{}”", existing.name)).await?;
    tx.commit().await?;
    Ok(())
}

async fn summary_of(conn: &mut sqlx::SqliteConnection, id: &str) -> AppResult<ProjectSummary> {
    project_repo::list_summaries(conn, &fmt_date(today_local()), Some(id))
        .await?
        .into_iter()
        .next()
        .ok_or_else(|| AppError::not_found("Project"))
}

pub async fn get(pool: &SqlitePool, id: &str) -> AppResult<ProjectSummary> {
    let mut conn = pool.acquire().await?;
    summary_of(&mut conn, id).await
}

pub async fn list(pool: &SqlitePool) -> AppResult<Vec<ProjectSummary>> {
    let mut conn = pool.acquire().await?;
    project_repo::list_summaries(&mut conn, &fmt_date(today_local()), None).await
}
