mod common;
use common::*;
use forgetask_lib::errors::AppError;
use forgetask_lib::models::data::{ImportMode, EXPORT_FORMAT_VERSION};
use forgetask_lib::models::task::{TaskFilter, TaskStatus};
use forgetask_lib::models::taxonomy::LabelInput;
use forgetask_lib::repositories::taxonomy_repo::Kind;
use forgetask_lib::services::{data_service, demo_service, project_service, task_service, taxonomy_service};
use forgetask_lib::utils::dates::today_local;

async fn populated() -> sqlx::SqlitePool {
    let pool = pool().await;
    let p = project_service::create(&pool, project_input("Atlas")).await.unwrap();
    let c = taxonomy_service::create(&pool, Kind::Category, LabelInput { name: "Work".into(), color: None }).await.unwrap();
    let g = taxonomy_service::create(&pool, Kind::Tag, LabelInput { name: "deep".into(), color: None }).await.unwrap();
    task_with(&pool, "One", |i| {
        i.project_id = Some(p.project.id.clone());
        i.category_id = Some(c.id.clone());
        i.tag_ids = vec![g.id.clone()];
        i.due_date = Some(due_in(2));
        i.description = "ünïcödé ✓".into();
    })
    .await;
    let t = task(&pool, "Two").await;
    task_service::set_status(&pool, &t.id, TaskStatus::Completed).await.unwrap();
    pool
}

async fn all(pool: &sqlx::SqlitePool) -> Vec<forgetask_lib::models::task::Task> {
    let f = TaskFilter { sort_by: Some("title".into()), ..Default::default() };
    task_service::list(pool, &f).await.unwrap()
}

#[tokio::test]
async fn export_then_import_restores_everything() {
    let src = populated().await;
    let json = data_service::export_json(&src).await.unwrap();
    assert!(json.contains("\"app\": \"ForgeTask\""));

    let dst = pool().await;
    let summary = data_service::import_json(&dst, &json, ImportMode::Replace).await.unwrap();
    assert_eq!((summary.projects, summary.categories, summary.tags, summary.tasks), (1, 1, 1, 2));
    assert_eq!(all(&src).await, all(&dst).await, "tasks, tags, projects and timestamps round-trip exactly");
}

#[tokio::test]
async fn merge_import_is_idempotent_and_keeps_existing_data() {
    let src = populated().await;
    let json = data_service::export_json(&src).await.unwrap();
    let dst = pool().await;
    let existing = task(&dst, "Already here").await;
    data_service::import_json(&dst, &json, ImportMode::Merge).await.unwrap();
    data_service::import_json(&dst, &json, ImportMode::Merge).await.unwrap();
    let tasks = all(&dst).await;
    assert_eq!(tasks.len(), 3);
    assert!(tasks.iter().any(|t| t.id == existing.id));
    assert_eq!(project_service::list(&dst).await.unwrap().len(), 1);
}

#[tokio::test]
async fn merge_maps_labels_with_the_same_name_onto_existing_ones() {
    let src = populated().await;
    let json = data_service::export_json(&src).await.unwrap();
    let dst = pool().await;
    let local = taxonomy_service::create(&dst, Kind::Category, LabelInput { name: "work".into(), color: None }).await.unwrap();
    data_service::import_json(&dst, &json, ImportMode::Merge).await.unwrap();
    let cats = taxonomy_service::list(&dst, Kind::Category).await.unwrap();
    assert_eq!(cats.len(), 1);
    assert_eq!(cats[0].id, local.id);
    assert_eq!(cats[0].task_count, 1);
}

#[tokio::test]
async fn replace_import_removes_previous_data() {
    let src = populated().await;
    let json = data_service::export_json(&src).await.unwrap();
    let dst = pool().await;
    task(&dst, "Will be gone").await;
    data_service::import_json(&dst, &json, ImportMode::Replace).await.unwrap();
    assert!(all(&dst).await.iter().all(|t| t.title != "Will be gone"));
}

#[tokio::test]
async fn rejects_files_that_are_not_valid_backups() {
    let pool = pool().await;
    let good = data_service::export_json(&populated().await).await.unwrap();
    let mut doc: serde_json::Value = serde_json::from_str(&good).unwrap();
    let bad = |mutate: &dyn Fn(&mut serde_json::Value)| {
        let mut d = doc.clone();
        mutate(&mut d);
        d.to_string()
    };
    let cases: Vec<(&str, String)> = vec![
        ("not json", "this is not json".into()),
        ("empty object", "{}".into()),
        ("wrong app", bad(&|d| d["app"] = "Other".into())),
        ("future version", bad(&|d| d["format_version"] = (EXPORT_FORMAT_VERSION + 1).into())),
        ("bad status", bad(&|d| d["tasks"][0]["status"] = "weird".into())),
        ("bad date", bad(&|d| d["tasks"][0]["due_date"] = "31/12/2026".into())),
        ("empty title", bad(&|d| d["tasks"][0]["title"] = "  ".into())),
        ("bad timestamp", bad(&|d| d["tasks"][0]["created_at"] = "yesterday".into())),
        ("bad id", bad(&|d| d["tasks"][0]["id"] = "123".into())),
        ("bad colour", bad(&|d| d["projects"][0]["color"] = "red".into())),
        ("dangling project", bad(&|d| d["tasks"][0]["project_id"] = "11111111-1111-4111-8111-111111111111".into())),
        ("duplicate task ids", bad(&|d| { let id = d["tasks"][0]["id"].clone(); d["tasks"][1]["id"] = id; })),
    ];
    for (name, json) in cases {
        let r = data_service::import_json(&pool, &json, ImportMode::Replace).await;
        assert!(matches!(r, Err(AppError::Validation(_))), "{name} should be rejected, got {r:?}");
    }
    doc["tasks"] = serde_json::json!([]);
    assert!(all(&pool).await.is_empty(), "rejected imports write nothing");
}

#[tokio::test]
async fn a_failing_import_is_rolled_back_completely() {
    let pool = pool().await;
    task(&pool, "Keep me").await;
    let mut data = data_service::export(&populated().await).await.unwrap();
    // In merge mode a reference to a project that exists nowhere only fails at the database.
    data.tasks[1].project_id = Some("22222222-2222-4222-8222-222222222222".into());
    let r = data_service::import(&pool, data, ImportMode::Merge).await;
    assert!(r.is_err());
    let titles: Vec<_> = all(&pool).await.into_iter().map(|t| t.title).collect();
    assert_eq!(titles, ["Keep me"], "nothing from the failed import is left behind");
    assert!(project_service::list(&pool).await.unwrap().is_empty());
}

#[tokio::test]
async fn import_normalises_timestamps_and_completion() {
    let pool = pool().await;
    let mut data = data_service::export(&populated().await).await.unwrap();
    data.tasks[0].created_at = "2026-03-01T12:00:00+02:00".into();
    data.tasks[0].status = TaskStatus::Todo;
    data.tasks[0].completed_at = Some("2026-03-02T00:00:00Z".into()); // stale: not completed
    let done = data.tasks.iter().position(|t| t.status == TaskStatus::Completed).unwrap();
    data.tasks[done].completed_at = None; // missing: must be filled in
    data_service::import(&pool, data, ImportMode::Replace).await.unwrap();
    let tasks = all(&pool).await;
    let one = tasks.iter().find(|t| t.title == "One").unwrap();
    assert_eq!(one.created_at, "2026-03-01T10:00:00.000Z");
    assert!(one.completed_at.is_none());
    assert!(tasks.iter().find(|t| t.title == "Two").unwrap().completed_at.is_some());
}

#[tokio::test]
async fn clear_all_empties_the_workspace() {
    let pool = populated().await;
    data_service::clear_all(&pool).await.unwrap();
    assert!(demo_service::is_empty(&pool).await.unwrap());
    for table in ["categories", "tags", "task_tags", "activity_logs", "settings"] {
        let n: i64 = sqlx::query_scalar(&format!("SELECT COUNT(*) FROM {table}")).fetch_one(&pool).await.unwrap();
        assert_eq!(n, 0, "{table}");
    }
    let _ = today_local();
}
