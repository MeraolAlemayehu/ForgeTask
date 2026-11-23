//! JSON export / import with validation. Imports run in a single transaction: either the
//! whole backup is applied or nothing is.

use std::collections::{HashMap, HashSet};

use sqlx::SqlitePool;

use crate::errors::{AppError, AppResult};
use crate::models::data::*;
use crate::models::task::{TaskFilter, TaskRecord, TaskStatus};
use crate::repositories::taxonomy_repo::{self as taxonomy, Kind};
use crate::repositories::{activity_repo, project_repo, settings_repo, task_repo};
use crate::services::{project_service, settings_service};
use crate::utils::dates::{normalize_timestamp, now_utc_string};
use crate::utils::validation::{self as v, MAX_DESCRIPTION, MAX_LABEL, MAX_NAME, MAX_TITLE};

pub const MAX_IMPORT_BYTES: u64 = 50 * 1024 * 1024;

pub async fn export(pool: &SqlitePool) -> AppResult<ExportData> {
    let mut conn = pool.acquire().await?;
    let projects = project_repo::list_all(&mut conn).await?;
    let categories = taxonomy::list(&mut conn, Kind::Category).await?;
    let tags = taxonomy::list(&mut conn, Kind::Tag).await?;
    let tasks = task_repo::list(&mut conn, &TaskFilter::default(), "9999-12-31").await?;
    let activity = activity_repo::all(&mut conn).await?;
    let stored = settings_repo::get_all(&mut conn).await?;
    drop(conn);

    let settings = settings_service::get_all(pool)
        .await?
        .into_iter()
        .filter(|(k, _)| stored.contains_key(k))
        .collect();

    Ok(ExportData {
        app: EXPORT_APP.into(),
        format_version: EXPORT_FORMAT_VERSION,
        exported_at: now_utc_string(),
        app_version: env!("CARGO_PKG_VERSION").into(),
        projects,
        categories,
        tags,
        tasks: tasks
            .into_iter()
            .map(|t| ExportTask {
                id: t.id,
                title: t.title,
                description: t.description,
                status: t.status,
                priority: t.priority,
                due_date: t.due_date,
                created_at: t.created_at,
                updated_at: t.updated_at,
                completed_at: t.completed_at,
                project_id: t.project_id,
                category_id: t.category_id,
                position: t.position,
                tag_ids: t.tags.into_iter().map(|g| g.id).collect(),
            })
            .collect(),
        activity_logs: activity
            .into_iter()
            .map(|a| ExportActivity {
                entity_type: a.entity_type,
                entity_id: a.entity_id,
                action: a.action,
                message: a.message,
                created_at: a.created_at,
            })
            .collect(),
        settings,
    })
}

pub async fn export_json(pool: &SqlitePool) -> AppResult<String> {
    Ok(serde_json::to_string_pretty(&export(pool).await?)?)
}

fn unique_ids<'a>(label: &str, ids: impl Iterator<Item = &'a str>) -> AppResult<()> {
    let mut seen = HashSet::new();
    for id in ids {
        v::require_uuid(label, id)?;
        if !seen.insert(id.to_string()) {
            return Err(AppError::validation(format!("The backup contains duplicate {label} id '{id}'")));
        }
    }
    Ok(())
}

fn ts(label: &str, value: &str) -> AppResult<String> {
    normalize_timestamp(value)
        .ok_or_else(|| AppError::validation(format!("{label} '{value}' is not a valid timestamp")))
}

/// Checks a backup document and returns a normalised copy (trimmed text, upper-case colours,
/// UTC timestamps). Nothing is written.
pub fn validate(mut data: ExportData, mode: ImportMode) -> AppResult<ExportData> {
    if data.app != EXPORT_APP {
        return Err(AppError::validation("This file is not a ForgeTask backup"));
    }
    if data.format_version == 0 || data.format_version > EXPORT_FORMAT_VERSION {
        return Err(AppError::validation(format!(
            "Backup format version {} is not supported by this version of ForgeTask",
            data.format_version
        )));
    }
    unique_ids("project", data.projects.iter().map(|p| p.id.as_str()))?;
    unique_ids("category", data.categories.iter().map(|p| p.id.as_str()))?;
    unique_ids("tag", data.tags.iter().map(|p| p.id.as_str()))?;
    unique_ids("task", data.tasks.iter().map(|p| p.id.as_str()))?;

    for p in &mut data.projects {
        p.name = v::required_text("Project name", &p.name, MAX_NAME)?;
        p.description = v::optional_text("Project description", &p.description, MAX_DESCRIPTION)?;
        p.color = v::color(Some(&p.color), project_service::DEFAULT_COLOR)?;
        p.start_date = v::optional_date("Project start date", p.start_date.as_deref())?;
        p.target_date = v::optional_date("Project target date", p.target_date.as_deref())?;
        project_service::check_dates(p.start_date.as_deref(), p.target_date.as_deref())?;
        p.created_at = ts("Project created_at", &p.created_at)?;
    }
    for (kind, list) in [("Category", &mut data.categories), ("Tag", &mut data.tags)] {
        let mut names = HashSet::new();
        for l in list.iter_mut() {
            l.name = v::required_text(&format!("{kind} name"), &l.name, MAX_LABEL)?;
            l.color = v::color(Some(&l.color), "#8B7CFF")?;
            l.created_at = ts(&format!("{kind} created_at"), &l.created_at)?;
            if !names.insert(l.name.to_lowercase()) {
                return Err(AppError::validation(format!("The backup contains two {}s named “{}”", kind.to_lowercase(), l.name)));
            }
        }
    }

    let project_ids: HashSet<&str> = data.projects.iter().map(|p| p.id.as_str()).collect();
    let category_ids: HashSet<&str> = data.categories.iter().map(|p| p.id.as_str()).collect();
    let tag_ids: HashSet<&str> = data.tags.iter().map(|p| p.id.as_str()).collect();
    let strict = mode == ImportMode::Replace;

    let mut cleaned = Vec::with_capacity(data.tasks.len());
    for t in &data.tasks {
        let mut t = t.clone();
        t.title = v::required_text("Task title", &t.title, MAX_TITLE)?;
        t.description = v::optional_text("Task description", &t.description, MAX_DESCRIPTION)?;
        t.due_date = v::optional_date("Task due date", t.due_date.as_deref())?;
        t.created_at = ts("Task created_at", &t.created_at)?;
        t.updated_at = ts("Task updated_at", &t.updated_at)?;
        t.completed_at = match (&t.completed_at, t.status) {
            (_, s) if s != TaskStatus::Completed => None,
            (Some(c), _) => Some(ts("Task completed_at", c)?),
            (None, _) => Some(t.updated_at.clone()),
        };
        t.project_id = v::optional_id(t.project_id.as_deref());
        t.category_id = v::optional_id(t.category_id.as_deref());
        if !t.position.is_finite() {
            t.position = 0.0;
        }
        if strict {
            if let Some(p) = &t.project_id {
                if !project_ids.contains(p.as_str()) {
                    return Err(AppError::validation(format!("Task “{}” refers to a project that is not in the backup", t.title)));
                }
            }
            if let Some(c) = &t.category_id {
                if !category_ids.contains(c.as_str()) {
                    return Err(AppError::validation(format!("Task “{}” refers to a category that is not in the backup", t.title)));
                }
            }
            if let Some(g) = t.tag_ids.iter().find(|g| !tag_ids.contains(g.as_str())) {
                return Err(AppError::validation(format!("Task “{}” refers to an unknown tag ({g})", t.title)));
            }
        }
        cleaned.push(t);
    }
    data.tasks = cleaned;

    for a in &mut data.activity_logs {
        a.created_at = ts("Activity created_at", &a.created_at)?;
    }
    for (k, val) in &data.settings {
        if settings_service::is_user_key(k) {
            settings_service::validate(k, val)?;
        }
    }
    Ok(data)
}

pub fn parse(json: &str) -> AppResult<ExportData> {
    serde_json::from_str::<ExportData>(json)
        .map_err(|e| AppError::validation(format!("This file is not a valid ForgeTask backup ({e})")))
}

pub async fn import_json(pool: &SqlitePool, json: &str, mode: ImportMode) -> AppResult<ImportSummary> {
    import(pool, parse(json)?, mode).await
}

pub async fn import(pool: &SqlitePool, data: ExportData, mode: ImportMode) -> AppResult<ImportSummary> {
    let data = validate(data, mode)?;
    let mut tx = pool.begin().await?;

    if mode == ImportMode::Replace {
        task_repo::delete_all(&mut tx).await?;
        task_repo::delete_all_task_tags(&mut tx).await?;
        project_repo::delete_all(&mut tx).await?;
        taxonomy::delete_all(&mut tx, Kind::Category).await?;
        taxonomy::delete_all(&mut tx, Kind::Tag).await?;
        activity_repo::delete_all(&mut tx).await?;
    }

    for p in &data.projects {
        project_repo::upsert(&mut tx, p).await?;
    }

    // When merging, a label whose name already exists under another id is mapped onto it.
    let mut category_map: HashMap<String, String> = HashMap::new();
    let mut tag_map: HashMap<String, String> = HashMap::new();
    for (kind, labels, map) in [
        (Kind::Category, &data.categories, &mut category_map),
        (Kind::Tag, &data.tags, &mut tag_map),
    ] {
        for l in labels {
            if let Some(existing) = taxonomy::find_id_by_name(&mut tx, kind, &l.name).await? {
                if existing != l.id {
                    map.insert(l.id.clone(), existing);
                    continue;
                }
            }
            taxonomy::upsert(&mut tx, kind, &l.id, &l.name, &l.color, &l.created_at).await?;
        }
    }

    for t in &data.tasks {
        let rec = TaskRecord {
            id: t.id.clone(),
            title: t.title.clone(),
            description: t.description.clone(),
            status: t.status,
            priority: t.priority,
            due_date: t.due_date.clone(),
            created_at: t.created_at.clone(),
            updated_at: t.updated_at.clone(),
            completed_at: t.completed_at.clone(),
            project_id: t.project_id.clone(),
            category_id: t.category_id.as_ref().map(|c| category_map.get(c).unwrap_or(c).clone()),
            position: t.position,
        };
        task_repo::upsert(&mut tx, &rec).await?;
        let tags: Vec<String> = t.tag_ids.iter().map(|g| tag_map.get(g).unwrap_or(g).clone()).collect();
        task_repo::set_tags(&mut tx, &rec.id, &tags).await?;
    }

    if mode == ImportMode::Replace {
        for a in &data.activity_logs {
            activity_repo::insert_raw(&mut tx, &a.entity_type, &a.entity_id, &a.action, &a.message, &a.created_at).await?;
        }
        settings_repo::delete_all(&mut tx).await?;
        for (k, val) in &data.settings {
            if settings_service::is_user_key(k) {
                settings_repo::set(&mut tx, k, &settings_service::validate(k, val)?).await?;
            }
        }
    }
    activity_repo::log(
        &mut tx,
        "data",
        "import",
        "imported",
        &format!("Imported {} tasks from a backup", data.tasks.len()),
    )
    .await?;
    tx.commit().await?;

    Ok(ImportSummary {
        mode,
        projects: data.projects.len(),
        categories: data.categories.len(),
        tags: data.tags.len(),
        tasks: data.tasks.len(),
    })
}

/// Removes every task, project, label, log entry and setting.
pub async fn clear_all(pool: &SqlitePool) -> AppResult<()> {
    let mut tx = pool.begin().await?;
    task_repo::delete_all(&mut tx).await?;
    task_repo::delete_all_task_tags(&mut tx).await?;
    project_repo::delete_all(&mut tx).await?;
    taxonomy::delete_all(&mut tx, Kind::Category).await?;
    taxonomy::delete_all(&mut tx, Kind::Tag).await?;
    activity_repo::delete_all(&mut tx).await?;
    settings_repo::delete_all(&mut tx).await?;
    tx.commit().await?;
    Ok(())
}
