//! Categories and tags share the same shape, so one set of functions serves both.

use sqlx::SqliteConnection;

use crate::errors::AppResult;
use crate::models::taxonomy::Label;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Category,
    Tag,
}

impl Kind {
    fn table(self) -> &'static str {
        match self {
            Kind::Category => "categories",
            Kind::Tag => "tags",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Kind::Category => "Category",
            Kind::Tag => "Tag",
        }
    }

    fn select(self) -> &'static str {
        match self {
            Kind::Category => {
                "SELECT x.id, x.name, x.color, x.created_at,
                        (SELECT COUNT(*) FROM tasks t WHERE t.category_id = x.id) AS task_count
                 FROM categories x"
            }
            Kind::Tag => {
                "SELECT x.id, x.name, x.color, x.created_at,
                        (SELECT COUNT(*) FROM task_tags tt WHERE tt.tag_id = x.id) AS task_count
                 FROM tags x"
            }
        }
    }
}

pub async fn list(conn: &mut SqliteConnection, kind: Kind) -> AppResult<Vec<Label>> {
    let sql = format!("{} ORDER BY x.name COLLATE NOCASE", kind.select());
    Ok(sqlx::query_as::<_, Label>(&sql).fetch_all(conn).await?)
}

pub async fn get(conn: &mut SqliteConnection, kind: Kind, id: &str) -> AppResult<Option<Label>> {
    let sql = format!("{} WHERE x.id = ?", kind.select());
    Ok(sqlx::query_as::<_, Label>(&sql).bind(id).fetch_optional(conn).await?)
}

pub async fn find_id_by_name(
    conn: &mut SqliteConnection,
    kind: Kind,
    name: &str,
) -> AppResult<Option<String>> {
    let sql = format!("SELECT id FROM {} WHERE name = ? COLLATE NOCASE", kind.table());
    Ok(sqlx::query_scalar::<_, String>(&sql).bind(name).fetch_optional(conn).await?)
}

pub async fn insert(
    conn: &mut SqliteConnection,
    kind: Kind,
    id: &str,
    name: &str,
    color: &str,
    created_at: &str,
) -> AppResult<()> {
    let sql = format!(
        "INSERT INTO {} (id, name, color, created_at) VALUES (?, ?, ?, ?)",
        kind.table()
    );
    sqlx::query(&sql)
        .bind(id)
        .bind(name)
        .bind(color)
        .bind(created_at)
        .execute(conn)
        .await?;
    Ok(())
}

pub async fn upsert(
    conn: &mut SqliteConnection,
    kind: Kind,
    id: &str,
    name: &str,
    color: &str,
    created_at: &str,
) -> AppResult<()> {
    let sql = format!(
        "INSERT INTO {} (id, name, color, created_at) VALUES (?, ?, ?, ?)
         ON CONFLICT(id) DO UPDATE SET name = excluded.name, color = excluded.color",
        kind.table()
    );
    sqlx::query(&sql)
        .bind(id)
        .bind(name)
        .bind(color)
        .bind(created_at)
        .execute(conn)
        .await?;
    Ok(())
}

pub async fn update(
    conn: &mut SqliteConnection,
    kind: Kind,
    id: &str,
    name: &str,
    color: &str,
) -> AppResult<bool> {
    let sql = format!("UPDATE {} SET name = ?, color = ? WHERE id = ?", kind.table());
    let res = sqlx::query(&sql).bind(name).bind(color).bind(id).execute(conn).await?;
    Ok(res.rows_affected() > 0)
}

pub async fn delete(conn: &mut SqliteConnection, kind: Kind, id: &str) -> AppResult<bool> {
    let sql = format!("DELETE FROM {} WHERE id = ?", kind.table());
    let res = sqlx::query(&sql).bind(id).execute(conn).await?;
    Ok(res.rows_affected() > 0)
}

pub async fn delete_all(conn: &mut SqliteConnection, kind: Kind) -> AppResult<()> {
    let sql = format!("DELETE FROM {}", kind.table());
    sqlx::query(&sql).execute(conn).await?;
    Ok(())
}
