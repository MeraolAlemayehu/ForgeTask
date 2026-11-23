mod common;
use common::*;
use forgetask_lib::database::{self, MIGRATOR};
use forgetask_lib::models::task::{Priority, TaskStatus};
use forgetask_lib::services::{notification_service, project_service, settings_service, task_service};
use forgetask_lib::utils::dates::today_local;
use std::collections::HashMap;

#[tokio::test]
async fn migrations_create_the_expected_schema() {
    let pool = pool().await;
    let tables: Vec<String> = sqlx::query_scalar("SELECT name FROM sqlite_master WHERE type='table' AND name NOT LIKE 'sqlite_%' AND name NOT LIKE '\\_sqlx%' ESCAPE '\\' ORDER BY name")
        .fetch_all(&pool).await.unwrap();
    assert_eq!(tables, ["activity_logs", "categories", "projects", "settings", "tags", "task_tags", "tasks"]);
    let indexes: Vec<String> = sqlx::query_scalar("SELECT name FROM sqlite_master WHERE type='index' AND name LIKE 'idx_%'")
        .fetch_all(&pool).await.unwrap();
    for needed in ["idx_tasks_status", "idx_tasks_due_date", "idx_tasks_project", "idx_task_tags_tag", "idx_tasks_completed_at"] {
        assert!(indexes.iter().any(|i| i == needed), "missing {needed}");
    }
    let fk: i64 = sqlx::query_scalar("PRAGMA foreign_keys").fetch_one(&pool).await.unwrap();
    assert_eq!(fk, 1);
    let applied: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM _sqlx_migrations WHERE success = 1").fetch_one(&pool).await.unwrap();
    assert_eq!(applied as usize, MIGRATOR.migrations.len());
}

#[tokio::test]
async fn migrations_are_idempotent() {
    let pool = pool().await;
    task(&pool, "survives").await;
    MIGRATOR.run(&pool).await.unwrap();
    MIGRATOR.run(&pool).await.unwrap();
    assert_eq!(task_service::list(&pool, &Default::default()).await.unwrap().len(), 1);
}

#[tokio::test]
async fn database_constraints_reject_bad_rows() {
    let pool = pool().await;
    let r = sqlx::query("INSERT INTO tasks (id,title,status,priority,created_at,updated_at) VALUES ('a','t','bogus','low','x','x')").execute(&pool).await;
    assert!(r.is_err(), "status CHECK constraint");
    let r = sqlx::query("INSERT INTO tasks (id,title,created_at,updated_at) VALUES ('b','   ','x','x')").execute(&pool).await;
    assert!(r.is_err(), "blank title CHECK constraint");
}

#[tokio::test]
async fn data_survives_closing_and_reopening_the_database() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("nested").join("forgetask.db");

    let (task_id, project_id) = {
        let pool = database::connect(&path).await.unwrap();
        let p = project_service::create(&pool, project_input("Persistent")).await.unwrap();
        let t = task_with(&pool, "Remember me", |i| {
            i.priority = Some(Priority::High);
            i.due_date = Some(due_in(4));
            i.project_id = Some(p.project.id.clone());
        })
        .await;
        task_service::set_status(&pool, &t.id, TaskStatus::InProgress).await.unwrap();
        settings_service::update(&pool, HashMap::from([("theme".into(), "light".into())])).await.unwrap();
        pool.close().await; // simulates quitting the app
        (t.id, p.project.id)
    };

    let pool = database::connect(&path).await.unwrap(); // simulates the next launch
    let t = task_service::get(&pool, &task_id).await.unwrap();
    assert_eq!(t.title, "Remember me");
    assert_eq!(t.status, TaskStatus::InProgress);
    assert_eq!(t.priority, Priority::High);
    assert_eq!(t.project_id.as_deref(), Some(project_id.as_str()));
    assert_eq!(settings_service::get_all(&pool).await.unwrap()["theme"], "light");
    // migrations on an existing database do not wipe it
    assert_eq!(task_service::list(&pool, &Default::default()).await.unwrap().len(), 1);
    pool.close().await;
}

#[test]
fn data_dir_override_is_respected() {
    let default = std::path::PathBuf::from("/default/appdata");
    std::env::remove_var("FORGETASK_DATA_DIR");
    assert_eq!(database::resolve_data_dir(default.clone()), default);
    std::env::set_var("FORGETASK_DATA_DIR", "/custom/dir");
    assert_eq!(database::resolve_data_dir(default), std::path::PathBuf::from("/custom/dir"));
    std::env::remove_var("FORGETASK_DATA_DIR");
}

#[tokio::test]
async fn deadline_digest_summarises_and_is_sent_once_per_day() {
    let pool = pool().await;
    assert!(notification_service::due_digest(&pool, today_local()).await.unwrap().is_none(), "nothing due");
    task_with(&pool, "Pay rent", |i| i.due_date = Some(due_in(-1))).await;
    task_with(&pool, "Call Sam", |i| i.due_date = Some(due_in(0))).await;
    task_with(&pool, "Dentist", |i| i.due_date = Some(due_in(1))).await;
    task_with(&pool, "Far away", |i| i.due_date = Some(due_in(20))).await;
    let done = task_with(&pool, "Done already", |i| i.due_date = Some(due_in(0))).await;
    task_service::set_status(&pool, &done.id, TaskStatus::Completed).await.unwrap();

    let d = notification_service::due_digest(&pool, today_local()).await.unwrap().unwrap();
    assert_eq!((d.overdue, d.due_today, d.upcoming), (1, 1, 1));
    assert_eq!(d.title, "3 tasks need your attention");
    assert!(d.body.contains("1 overdue") && d.body.contains("Pay rent"), "{}", d.body);

    notification_service::mark_sent(&pool, today_local()).await.unwrap();
    assert!(notification_service::due_digest(&pool, today_local()).await.unwrap().is_none(), "once per day");
}

#[tokio::test]
async fn notifications_can_be_disabled_and_the_horizon_adjusted() {
    let pool = pool().await;
    task_with(&pool, "Tomorrow", |i| i.due_date = Some(due_in(1))).await;
    settings_service::update(&pool, HashMap::from([("notify_days_before".into(), "0".into())])).await.unwrap();
    assert!(notification_service::due_digest(&pool, today_local()).await.unwrap().is_none(), "tomorrow is outside a 0-day horizon");
    settings_service::update(&pool, HashMap::from([("notify_days_before".into(), "2".into())])).await.unwrap();
    assert!(notification_service::due_digest(&pool, today_local()).await.unwrap().is_some());
    settings_service::update(&pool, HashMap::from([("notifications_enabled".into(), "false".into())])).await.unwrap();
    assert!(notification_service::due_digest(&pool, today_local()).await.unwrap().is_none(), "disabled");
}
