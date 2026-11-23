use std::str::FromStr;

use sqlx::{FromRow, SqliteConnection};

use crate::errors::AppResult;
use crate::models::project::{Project, ProjectStatus, ProjectSummary};

#[derive(FromRow)]
struct ProjectRow {
    id: String,
    name: String,
    description: String,
    color: String,
    status: String,
    start_date: Option<String>,
    target_date: Option<String>,
    created_at: String,
}

impl ProjectRow {
    fn into_project(self) -> AppResult<Project> {
        Ok(Project {
            id: self.id,
            name: self.name,
            description: self.description,
            color: self.color,
            status: ProjectStatus::from_str(&self.status)?,
            start_date: self.start_date,
            target_date: self.target_date,
            created_at: self.created_at,
        })
    }
}

#[derive(FromRow)]
struct SummaryRow {
    id: String,
    name: String,
    description: String,
    color: String,
    status: String,
    start_date: Option<String>,
    target_date: Option<String>,
    created_at: String,
    total: i64,
    completed: i64,
    cancelled: i64,
    remaining: i64,
    overdue: i64,
}

const PROJECT_COLUMNS: &str =
    "id, name, description, color, status, start_date, target_date, created_at";

pub async fn insert(conn: &mut SqliteConnection, p: &Project) -> AppResult<()> {
    sqlx::query(
        "INSERT INTO projects (id, name, description, color, status, start_date, target_date, created_at)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&p.id)
    .bind(&p.name)
    .bind(&p.description)
    .bind(&p.color)
    .bind(p.status.as_str())
    .bind(&p.start_date)
    .bind(&p.target_date)
    .bind(&p.created_at)
    .execute(conn)
    .await?;
    Ok(())
}

pub async fn upsert(conn: &mut SqliteConnection, p: &Project) -> AppResult<()> {
    sqlx::query(
        "INSERT INTO projects (id, name, description, color, status, start_date, target_date, created_at)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?)
         ON CONFLICT(id) DO UPDATE SET
            name = excluded.name, description = excluded.description, color = excluded.color,
            status = excluded.status, start_date = excluded.start_date,
            target_date = excluded.target_date",
    )
    .bind(&p.id)
    .bind(&p.name)
    .bind(&p.description)
    .bind(&p.color)
    .bind(p.status.as_str())
    .bind(&p.start_date)
    .bind(&p.target_date)
    .bind(&p.created_at)
    .execute(conn)
    .await?;
    Ok(())
}

pub async fn update(conn: &mut SqliteConnection, p: &Project) -> AppResult<bool> {
    let res = sqlx::query(
        "UPDATE projects SET name = ?, description = ?, color = ?, status = ?,
                start_date = ?, target_date = ? WHERE id = ?",
    )
    .bind(&p.name)
    .bind(&p.description)
    .bind(&p.color)
    .bind(p.status.as_str())
    .bind(&p.start_date)
    .bind(&p.target_date)
    .bind(&p.id)
    .execute(conn)
    .await?;
    Ok(res.rows_affected() > 0)
}

pub async fn delete(conn: &mut SqliteConnection, id: &str) -> AppResult<bool> {
    let res = sqlx::query("DELETE FROM projects WHERE id = ?").bind(id).execute(conn).await?;
    Ok(res.rows_affected() > 0)
}

pub async fn delete_all(conn: &mut SqliteConnection) -> AppResult<()> {
    sqlx::query("DELETE FROM projects").execute(conn).await?;
    Ok(())
}

pub async fn get(conn: &mut SqliteConnection, id: &str) -> AppResult<Option<Project>> {
    let sql = format!("SELECT {PROJECT_COLUMNS} FROM projects WHERE id = ?");
    sqlx::query_as::<_, ProjectRow>(&sql)
        .bind(id)
        .fetch_optional(conn)
        .await?
        .map(ProjectRow::into_project)
        .transpose()
}

pub async fn list_all(conn: &mut SqliteConnection) -> AppResult<Vec<Project>> {
    let sql = format!("SELECT {PROJECT_COLUMNS} FROM projects ORDER BY created_at, id");
    sqlx::query_as::<_, ProjectRow>(&sql)
        .fetch_all(conn)
        .await?
        .into_iter()
        .map(ProjectRow::into_project)
        .collect()
}

const OPEN: &str = "t.status IN ('backlog', 'todo', 'in_progress')";

/// Projects with task counts. `today` (YYYY-MM-DD) decides what is overdue.
pub async fn list_summaries(
    conn: &mut SqliteConnection,
    today: &str,
    only_id: Option<&str>,
) -> AppResult<Vec<ProjectSummary>> {
    let sql = format!(
        "SELECT p.id, p.name, p.description, p.color, p.status, p.start_date, p.target_date, p.created_at,
                COUNT(t.id) AS total,
                COALESCE(SUM(t.status = 'completed'), 0) AS completed,
                COALESCE(SUM(t.status = 'cancelled'), 0) AS cancelled,
                COALESCE(SUM({OPEN}), 0) AS remaining,
                COALESCE(SUM({OPEN} AND t.due_date IS NOT NULL AND t.due_date < ?), 0) AS overdue
         FROM projects p LEFT JOIN tasks t ON t.project_id = p.id
         WHERE (? IS NULL OR p.id = ?)
         GROUP BY p.id
         ORDER BY CASE p.status WHEN 'active' THEN 0 WHEN 'on_hold' THEN 1
                                WHEN 'completed' THEN 2 ELSE 3 END,
                  p.name COLLATE NOCASE"
    );
    let rows = sqlx::query_as::<_, SummaryRow>(&sql)
        .bind(today)
        .bind(only_id)
        .bind(only_id)
        .fetch_all(conn)
        .await?;
    rows.into_iter()
        .map(|r| {
            let counted = r.total - r.cancelled;
            let progress = if counted > 0 { r.completed as f64 * 100.0 / counted as f64 } else { 0.0 };
            Ok(ProjectSummary {
                project: ProjectRow {
                    id: r.id,
                    name: r.name,
                    description: r.description,
                    color: r.color,
                    status: r.status,
                    start_date: r.start_date,
                    target_date: r.target_date,
                    created_at: r.created_at,
                }
                .into_project()?,
                total: r.total,
                completed: r.completed,
                remaining: r.remaining,
                overdue: r.overdue,
                cancelled: r.cancelled,
                progress,
            })
        })
        .collect()
}
