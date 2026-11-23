use std::collections::HashMap;
use std::str::FromStr;

use sqlx::{FromRow, QueryBuilder, Row, Sqlite, SqliteConnection};

use crate::errors::{AppError, AppResult};
use crate::models::task::{Priority, StatRow, Task, TaskFilter, TaskRecord, TaskStatus};
use crate::models::taxonomy::TagRef;

const BASE_SELECT: &str = "SELECT t.id, t.title, t.description, t.status, t.priority, t.due_date,
        t.created_at, t.updated_at, t.completed_at, t.project_id, t.category_id, t.position,
        p.name AS project_name, p.color AS project_color,
        c.name AS category_name, c.color AS category_color
    FROM tasks t
    LEFT JOIN projects p ON p.id = t.project_id
    LEFT JOIN categories c ON c.id = t.category_id";

#[derive(FromRow)]
struct TaskRow {
    id: String,
    title: String,
    description: String,
    status: String,
    priority: String,
    due_date: Option<String>,
    created_at: String,
    updated_at: String,
    completed_at: Option<String>,
    project_id: Option<String>,
    category_id: Option<String>,
    position: f64,
    project_name: Option<String>,
    project_color: Option<String>,
    category_name: Option<String>,
    category_color: Option<String>,
}

impl TaskRow {
    fn into_task(self, tags: Vec<TagRef>) -> AppResult<Task> {
        Ok(Task {
            id: self.id,
            title: self.title,
            description: self.description,
            status: TaskStatus::from_str(&self.status)?,
            priority: Priority::from_str(&self.priority)?,
            due_date: self.due_date,
            created_at: self.created_at,
            updated_at: self.updated_at,
            completed_at: self.completed_at,
            project_id: self.project_id,
            project_name: self.project_name,
            project_color: self.project_color,
            category_id: self.category_id,
            category_name: self.category_name,
            category_color: self.category_color,
            position: self.position,
            tags,
        })
    }
}

pub async fn insert(conn: &mut SqliteConnection, r: &TaskRecord) -> AppResult<()> {
    sqlx::query(
        "INSERT INTO tasks (id, title, description, status, priority, due_date, created_at,
                            updated_at, completed_at, project_id, category_id, position)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&r.id)
    .bind(&r.title)
    .bind(&r.description)
    .bind(r.status.as_str())
    .bind(r.priority.as_str())
    .bind(&r.due_date)
    .bind(&r.created_at)
    .bind(&r.updated_at)
    .bind(&r.completed_at)
    .bind(&r.project_id)
    .bind(&r.category_id)
    .bind(r.position)
    .execute(conn)
    .await?;
    Ok(())
}

/// Insert, or overwrite every column when the id already exists (used by import).
pub async fn upsert(conn: &mut SqliteConnection, r: &TaskRecord) -> AppResult<()> {
    sqlx::query(
        "INSERT INTO tasks (id, title, description, status, priority, due_date, created_at,
                            updated_at, completed_at, project_id, category_id, position)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
         ON CONFLICT(id) DO UPDATE SET
            title = excluded.title, description = excluded.description,
            status = excluded.status, priority = excluded.priority, due_date = excluded.due_date,
            created_at = excluded.created_at, updated_at = excluded.updated_at,
            completed_at = excluded.completed_at, project_id = excluded.project_id,
            category_id = excluded.category_id, position = excluded.position",
    )
    .bind(&r.id)
    .bind(&r.title)
    .bind(&r.description)
    .bind(r.status.as_str())
    .bind(r.priority.as_str())
    .bind(&r.due_date)
    .bind(&r.created_at)
    .bind(&r.updated_at)
    .bind(&r.completed_at)
    .bind(&r.project_id)
    .bind(&r.category_id)
    .bind(r.position)
    .execute(conn)
    .await?;
    Ok(())
}

pub async fn update(conn: &mut SqliteConnection, r: &TaskRecord) -> AppResult<bool> {
    let res = sqlx::query(
        "UPDATE tasks SET title = ?, description = ?, status = ?, priority = ?, due_date = ?,
                updated_at = ?, completed_at = ?, project_id = ?, category_id = ?, position = ?
         WHERE id = ?",
    )
    .bind(&r.title)
    .bind(&r.description)
    .bind(r.status.as_str())
    .bind(r.priority.as_str())
    .bind(&r.due_date)
    .bind(&r.updated_at)
    .bind(&r.completed_at)
    .bind(&r.project_id)
    .bind(&r.category_id)
    .bind(r.position)
    .bind(&r.id)
    .execute(conn)
    .await?;
    Ok(res.rows_affected() > 0)
}

pub async fn delete(conn: &mut SqliteConnection, id: &str) -> AppResult<bool> {
    let res = sqlx::query("DELETE FROM tasks WHERE id = ?").bind(id).execute(conn).await?;
    Ok(res.rows_affected() > 0)
}

pub async fn delete_all(conn: &mut SqliteConnection) -> AppResult<()> {
    sqlx::query("DELETE FROM tasks").execute(conn).await?;
    Ok(())
}

pub async fn max_position(conn: &mut SqliteConnection) -> AppResult<f64> {
    let v: Option<f64> = sqlx::query_scalar("SELECT MAX(position) FROM tasks")
        .fetch_one(conn)
        .await?;
    Ok(v.unwrap_or(0.0))
}

/// Replaces the tag set of a task.
pub async fn set_tags(conn: &mut SqliteConnection, task_id: &str, tag_ids: &[String]) -> AppResult<()> {
    sqlx::query("DELETE FROM task_tags WHERE task_id = ?")
        .bind(task_id)
        .execute(&mut *conn)
        .await?;
    for tag_id in tag_ids {
        sqlx::query("INSERT OR IGNORE INTO task_tags (task_id, tag_id) VALUES (?, ?)")
            .bind(task_id)
            .bind(tag_id)
            .execute(&mut *conn)
            .await?;
    }
    Ok(())
}

pub async fn delete_all_task_tags(conn: &mut SqliteConnection) -> AppResult<()> {
    sqlx::query("DELETE FROM task_tags").execute(conn).await?;
    Ok(())
}

/// `task_id → tag ids` for every task (used by export).
pub async fn all_task_tag_ids(conn: &mut SqliteConnection) -> AppResult<HashMap<String, Vec<String>>> {
    let rows = sqlx::query("SELECT task_id, tag_id FROM task_tags ORDER BY task_id, tag_id")
        .fetch_all(conn)
        .await?;
    let mut map: HashMap<String, Vec<String>> = HashMap::new();
    for r in rows {
        map.entry(r.get::<String, _>("task_id")).or_default().push(r.get::<String, _>("tag_id"));
    }
    Ok(map)
}

async fn load_tags(
    conn: &mut SqliteConnection,
    ids: &[String],
) -> AppResult<HashMap<String, Vec<TagRef>>> {
    let mut map: HashMap<String, Vec<TagRef>> = HashMap::new();
    for chunk in ids.chunks(400) {
        let mut qb = QueryBuilder::<Sqlite>::new(
            "SELECT tt.task_id AS task_id, g.id AS id, g.name AS name, g.color AS color
             FROM task_tags tt JOIN tags g ON g.id = tt.tag_id WHERE tt.task_id IN (",
        );
        {
            let mut sep = qb.separated(", ");
            for id in chunk {
                sep.push_bind(id.as_str());
            }
        }
        qb.push(") ORDER BY g.name COLLATE NOCASE");
        for r in qb.build().fetch_all(&mut *conn).await? {
            map.entry(r.get::<String, _>("task_id")).or_default().push(TagRef {
                id: r.get("id"),
                name: r.get("name"),
                color: r.get("color"),
            });
        }
    }
    Ok(map)
}

async fn hydrate(conn: &mut SqliteConnection, rows: Vec<TaskRow>) -> AppResult<Vec<Task>> {
    let ids: Vec<String> = rows.iter().map(|r| r.id.clone()).collect();
    let mut tags = load_tags(conn, &ids).await?;
    rows.into_iter()
        .map(|r| {
            let t = tags.remove(&r.id).unwrap_or_default();
            r.into_task(t)
        })
        .collect()
}

pub async fn get(conn: &mut SqliteConnection, id: &str) -> AppResult<Option<Task>> {
    let sql = format!("{BASE_SELECT} WHERE t.id = ?");
    let row = sqlx::query_as::<_, TaskRow>(&sql).bind(id).fetch_optional(&mut *conn).await?;
    match row {
        None => Ok(None),
        Some(r) => Ok(hydrate(conn, vec![r]).await?.pop()),
    }
}

/// Escapes `%`, `_` and `\` so user input is matched literally by `LIKE … ESCAPE '\'`.
fn like_pattern(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('%');
    for ch in s.chars() {
        if matches!(ch, '%' | '_' | '\\') {
            out.push('\\');
        }
        out.push(ch);
    }
    out.push('%');
    out
}

const PRIORITY_RANK: &str =
    "CASE t.priority WHEN 'critical' THEN 3 WHEN 'high' THEN 2 WHEN 'medium' THEN 1 ELSE 0 END";
const STATUS_RANK: &str = "CASE t.status WHEN 'backlog' THEN 0 WHEN 'todo' THEN 1
    WHEN 'in_progress' THEN 2 WHEN 'completed' THEN 3 ELSE 4 END";

pub async fn list(conn: &mut SqliteConnection, f: &TaskFilter, today: &str) -> AppResult<Vec<Task>> {
    let mut qb = QueryBuilder::<Sqlite>::new(BASE_SELECT);
    qb.push(" WHERE 1 = 1");

    if let Some(search) = f.search.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        let pat = like_pattern(search);
        qb.push(" AND (t.title LIKE ").push_bind(pat.clone()).push(" ESCAPE '\\'");
        qb.push(" OR t.description LIKE ").push_bind(pat.clone()).push(" ESCAPE '\\'");
        qb.push(" OR p.name LIKE ").push_bind(pat.clone()).push(" ESCAPE '\\'");
        qb.push(" OR c.name LIKE ").push_bind(pat.clone()).push(" ESCAPE '\\'");
        qb.push(" OR EXISTS (SELECT 1 FROM task_tags sx JOIN tags sg ON sg.id = sx.tag_id
                             WHERE sx.task_id = t.id AND sg.name LIKE ")
            .push_bind(pat)
            .push(" ESCAPE '\\'))");
    }
    if !f.statuses.is_empty() {
        qb.push(" AND t.status IN (");
        let mut sep = qb.separated(", ");
        for s in &f.statuses {
            sep.push_bind(s.as_str());
        }
        sep.push_unseparated(")");
    }
    if !f.priorities.is_empty() {
        qb.push(" AND t.priority IN (");
        let mut sep = qb.separated(", ");
        for p in &f.priorities {
            sep.push_bind(p.as_str());
        }
        sep.push_unseparated(")");
    }
    match f.project_id.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        Some("none") => {
            qb.push(" AND t.project_id IS NULL");
        }
        Some(id) => {
            qb.push(" AND t.project_id = ").push_bind(id.to_string());
        }
        None => {}
    }
    match f.category_id.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        Some("none") => {
            qb.push(" AND t.category_id IS NULL");
        }
        Some(id) => {
            qb.push(" AND t.category_id = ").push_bind(id.to_string());
        }
        None => {}
    }
    if let Some(tag) = f.tag_id.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        qb.push(" AND EXISTS (SELECT 1 FROM task_tags fx WHERE fx.task_id = t.id AND fx.tag_id = ")
            .push_bind(tag.to_string())
            .push(")");
    }
    if let Some(from) = f.due_from.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        qb.push(" AND t.due_date >= ").push_bind(from.to_string());
    }
    if let Some(to) = f.due_to.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        qb.push(" AND t.due_date <= ").push_bind(to.to_string());
    }
    if f.no_due_date {
        qb.push(" AND t.due_date IS NULL");
    }
    if f.overdue_only {
        qb.push(" AND t.due_date IS NOT NULL AND t.due_date < ")
            .push_bind(today.to_string())
            .push(" AND t.status IN ('backlog', 'todo', 'in_progress')");
    }
    if let Some(from) = f.completed_from.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        qb.push(" AND t.completed_at >= ").push_bind(from.to_string());
    }

    let dir = if f.descending { "DESC" } else { "ASC" };
    let order = match f.sort_by.as_deref().unwrap_or("created_at") {
        "due_date" => format!("t.due_date IS NULL, t.due_date {dir}, {PRIORITY_RANK} DESC"),
        "priority" => format!("{PRIORITY_RANK} {dir}, t.due_date IS NULL, t.due_date"),
        "title" => format!("t.title COLLATE NOCASE {dir}"),
        "status" => format!("{STATUS_RANK} {dir}"),
        "updated_at" => format!("t.updated_at {dir}"),
        "position" => format!("t.position {dir}"),
        _ => format!("t.created_at {dir}"),
    };
    qb.push(" ORDER BY ").push(order).push(", t.id");

    if let Some(limit) = f.limit.filter(|l| *l > 0) {
        qb.push(" LIMIT ").push_bind(limit.min(5000));
    }

    let rows = qb.build_query_as::<TaskRow>().fetch_all(&mut *conn).await?;
    hydrate(conn, rows).await
}

/// Minimal projection for analytics and notifications.
pub async fn stat_rows(conn: &mut SqliteConnection) -> AppResult<Vec<StatRow>> {
    let rows = sqlx::query(
        "SELECT status, priority, due_date, project_id, created_at, completed_at FROM tasks",
    )
    .fetch_all(conn)
    .await?;
    rows.into_iter()
        .map(|r| {
            Ok(StatRow {
                status: TaskStatus::from_str(&r.get::<String, _>("status"))?,
                priority: Priority::from_str(&r.get::<String, _>("priority"))?,
                due_date: r.get("due_date"),
                project_id: r.get("project_id"),
                created_at: r.get("created_at"),
                completed_at: r.get("completed_at"),
            })
        })
        .collect::<Result<Vec<_>, AppError>>()
}
