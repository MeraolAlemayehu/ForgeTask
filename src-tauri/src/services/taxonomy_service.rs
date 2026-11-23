//! Categories and tags.

use sqlx::SqlitePool;
use uuid::Uuid;

use crate::errors::{AppError, AppResult};
use crate::models::taxonomy::{Label, LabelInput};
use crate::repositories::taxonomy_repo::{self as repo, Kind};
use crate::repositories::activity_repo;
use crate::utils::dates::now_utc_string;
use crate::utils::validation::{self as v, MAX_LABEL};

fn default_color(kind: Kind) -> &'static str {
    match kind {
        Kind::Category => "#42D9C8",
        Kind::Tag => "#8B7CFF",
    }
}

fn validate(kind: Kind, input: &LabelInput) -> AppResult<(String, String)> {
    let name = v::required_text(&format!("{} name", kind.label()), &input.name, MAX_LABEL)?;
    let color = v::color(input.color.as_deref(), default_color(kind))?;
    Ok((name, color))
}

pub async fn list(pool: &SqlitePool, kind: Kind) -> AppResult<Vec<Label>> {
    let mut conn = pool.acquire().await?;
    repo::list(&mut conn, kind).await
}

pub async fn create(pool: &SqlitePool, kind: Kind, input: LabelInput) -> AppResult<Label> {
    let (name, color) = validate(kind, &input)?;
    let id = Uuid::new_v4().to_string();
    let mut tx = pool.begin().await?;
    if repo::find_id_by_name(&mut tx, kind, &name).await?.is_some() {
        return Err(AppError::Conflict(format!("A {} named “{}” already exists", kind.label().to_lowercase(), name)));
    }
    repo::insert(&mut tx, kind, &id, &name, &color, &now_utc_string()).await?;
    let label = repo::get(&mut tx, kind, &id).await?.ok_or_else(|| AppError::not_found(kind.label()))?;
    tx.commit().await?;
    Ok(label)
}

pub async fn update(pool: &SqlitePool, kind: Kind, id: &str, input: LabelInput) -> AppResult<Label> {
    let (name, color) = validate(kind, &input)?;
    let mut tx = pool.begin().await?;
    if let Some(other) = repo::find_id_by_name(&mut tx, kind, &name).await? {
        if other != id {
            return Err(AppError::Conflict(format!("A {} named “{}” already exists", kind.label().to_lowercase(), name)));
        }
    }
    if !repo::update(&mut tx, kind, id, &name, &color).await? {
        return Err(AppError::not_found(kind.label()));
    }
    let label = repo::get(&mut tx, kind, id).await?.ok_or_else(|| AppError::not_found(kind.label()))?;
    tx.commit().await?;
    Ok(label)
}

/// Tasks keep existing; they just lose the category or tag.
pub async fn delete(pool: &SqlitePool, kind: Kind, id: &str) -> AppResult<()> {
    let mut tx = pool.begin().await?;
    let existing = repo::get(&mut tx, kind, id).await?.ok_or_else(|| AppError::not_found(kind.label()))?;
    repo::delete(&mut tx, kind, id).await?;
    activity_repo::log(
        &mut tx,
        &kind.label().to_lowercase(),
        id,
        "deleted",
        &format!("Deleted {} “{}”", kind.label().to_lowercase(), existing.name),
    )
    .await?;
    tx.commit().await?;
    Ok(())
}
