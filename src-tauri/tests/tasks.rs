mod common;
use common::*;
use forgetask_lib::errors::AppError;
use forgetask_lib::models::task::{Priority, TaskFilter, TaskStatus};
use forgetask_lib::models::taxonomy::LabelInput;
use forgetask_lib::repositories::taxonomy_repo::Kind;
use forgetask_lib::services::{project_service, settings_service, task_service, taxonomy_service};
use forgetask_lib::utils::dates::today_local;
use std::collections::HashMap;

fn is_validation<T: std::fmt::Debug>(r: Result<T, AppError>) -> bool {
    matches!(r, Err(AppError::Validation(_)))
}

#[tokio::test]
async fn creates_a_task_with_sensible_defaults() {
    let pool = pool().await;
    let t = task(&pool, "  Write report  ").await;
    assert_eq!(t.title, "Write report");
    assert_eq!(t.status, TaskStatus::Todo);
    assert_eq!(t.priority, Priority::Medium);
    assert!(t.completed_at.is_none());
    assert_eq!(t.created_at, t.updated_at);
    assert!(uuid::Uuid::parse_str(&t.id).is_ok());
    assert!(t.position > 0.0);
}

#[tokio::test]
async fn new_tasks_use_the_default_priority_setting() {
    let pool = pool().await;
    settings_service::update(&pool, HashMap::from([("default_priority".into(), "high".into())])).await.unwrap();
    assert_eq!(task(&pool, "A").await.priority, Priority::High);
    let explicit = task_with(&pool, "B", |i| i.priority = Some(Priority::Low)).await;
    assert_eq!(explicit.priority, Priority::Low);
}

#[tokio::test]
async fn edits_a_task() {
    let pool = pool().await;
    let t = task(&pool, "Draft").await;
    tokio::time::sleep(std::time::Duration::from_millis(5)).await;
    let mut i = input("Final draft");
    i.description = "Polish the intro".into();
    i.priority = Some(Priority::Critical);
    i.due_date = Some(due_in(3));
    let u = task_service::update(&pool, &t.id, i).await.unwrap();
    assert_eq!(u.title, "Final draft");
    assert_eq!(u.description, "Polish the intro");
    assert_eq!(u.priority, Priority::Critical);
    assert_eq!(u.due_date, Some(due_in(3)));
    assert_eq!(u.status, TaskStatus::Todo, "status is kept when omitted");
    assert_eq!(u.created_at, t.created_at);
    assert!(u.updated_at > t.updated_at);
    // clearing the due date
    let cleared = task_service::update(&pool, &t.id, input("Final draft")).await.unwrap();
    assert_eq!(cleared.due_date, None);
}

#[tokio::test]
async fn editing_a_missing_task_is_not_found() {
    let pool = pool().await;
    let r = task_service::update(&pool, "00000000-0000-0000-0000-000000000000", input("x")).await;
    assert!(matches!(r, Err(AppError::NotFound(_))));
}

#[tokio::test]
async fn deletes_a_task_and_its_tag_links() {
    let pool = pool().await;
    let tag = taxonomy_service::create(&pool, Kind::Tag, LabelInput { name: "x".into(), color: None }).await.unwrap();
    let t = task_with(&pool, "Temp", |i| i.tag_ids = vec![tag.id.clone()]).await;
    task_service::delete(&pool, &t.id).await.unwrap();
    assert!(matches!(task_service::get(&pool, &t.id).await, Err(AppError::NotFound(_))));
    let links: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM task_tags").fetch_one(&pool).await.unwrap();
    assert_eq!(links, 0);
    assert!(matches!(task_service::delete(&pool, &t.id).await, Err(AppError::NotFound(_))));
}

#[tokio::test]
async fn completes_and_reopens_a_task() {
    let pool = pool().await;
    let t = task(&pool, "Ship it").await;
    let done = task_service::set_status(&pool, &t.id, TaskStatus::Completed).await.unwrap();
    assert_eq!(done.status, TaskStatus::Completed);
    assert!(done.completed_at.is_some());
    let again = task_service::set_status(&pool, &t.id, TaskStatus::Completed).await.unwrap();
    assert_eq!(again.completed_at, done.completed_at, "completing twice keeps the first timestamp");
    let reopened = task_service::set_status(&pool, &t.id, TaskStatus::Todo).await.unwrap();
    assert_eq!(reopened.status, TaskStatus::Todo);
    assert!(reopened.completed_at.is_none());
}

#[tokio::test]
async fn status_changes_are_written_to_the_activity_log() {
    let pool = pool().await;
    let t = task(&pool, "Logged").await;
    task_service::set_status(&pool, &t.id, TaskStatus::Completed).await.unwrap();
    task_service::set_status(&pool, &t.id, TaskStatus::InProgress).await.unwrap();
    let actions: Vec<String> = sqlx::query_scalar("SELECT action FROM activity_logs ORDER BY id").fetch_all(&pool).await.unwrap();
    assert_eq!(actions, ["created", "completed", "reopened"]);
}

#[tokio::test]
async fn kanban_move_persists_status_and_position() {
    let pool = pool().await;
    let t = task(&pool, "Card").await;
    let moved = task_service::move_task(&pool, &t.id, TaskStatus::InProgress, Some(12.5)).await.unwrap();
    assert_eq!(moved.status, TaskStatus::InProgress);
    assert_eq!(moved.position, 12.5);
    let fresh = task_service::get(&pool, &t.id).await.unwrap();
    assert_eq!((fresh.status, fresh.position), (TaskStatus::InProgress, 12.5));
    assert!(is_validation(task_service::move_task(&pool, &t.id, TaskStatus::Todo, Some(f64::NAN)).await));
}

#[tokio::test]
async fn sorts_by_priority_and_due_date() {
    let pool = pool().await;
    task_with(&pool, "low", |i| i.priority = Some(Priority::Low)).await;
    task_with(&pool, "crit", |i| i.priority = Some(Priority::Critical)).await;
    task_with(&pool, "high", |i| i.priority = Some(Priority::High)).await;
    let f = TaskFilter { sort_by: Some("priority".into()), descending: true, ..Default::default() };
    let titles: Vec<_> = task_service::list(&pool, &f).await.unwrap().into_iter().map(|t| t.title).collect();
    assert_eq!(titles, ["crit", "high", "low"]);

    task_with(&pool, "later", |i| i.due_date = Some(due_in(9))).await;
    task_with(&pool, "soon", |i| i.due_date = Some(due_in(1))).await;
    let f = TaskFilter { sort_by: Some("due_date".into()), ..Default::default() };
    let titles: Vec<_> = task_service::list(&pool, &f).await.unwrap().into_iter().map(|t| t.title).collect();
    assert_eq!(&titles[..2], ["soon", "later"], "undated tasks sort last");
}

#[tokio::test]
async fn associates_tasks_with_projects() {
    let pool = pool().await;
    let p = project_service::create(&pool, project_input("Launch")).await.unwrap();
    let a = task_with(&pool, "In project", |i| i.project_id = Some(p.project.id.clone())).await;
    let b = task_with(&pool, "Done in project", |i| {
        i.project_id = Some(p.project.id.clone());
        i.status = Some(TaskStatus::Completed);
    })
    .await;
    task(&pool, "Loose").await;
    assert_eq!(a.project_name.as_deref(), Some("Launch"));
    assert_eq!(b.status, TaskStatus::Completed);

    let by_project = TaskFilter { project_id: Some(p.project.id.clone()), ..Default::default() };
    assert_eq!(task_service::list(&pool, &by_project).await.unwrap().len(), 2);
    let none = TaskFilter { project_id: Some("none".into()), ..Default::default() };
    assert_eq!(task_service::list(&pool, &none).await.unwrap()[0].title, "Loose");

    let s = project_service::get(&pool, &p.project.id).await.unwrap();
    assert_eq!((s.total, s.completed, s.remaining, s.overdue), (2, 1, 1, 0));
    assert_eq!(s.progress, 50.0);

    // Deleting the project keeps the tasks.
    project_service::delete(&pool, &p.project.id).await.unwrap();
    let kept = task_service::get(&pool, &a.id).await.unwrap();
    assert_eq!(kept.project_id, None);
}

#[tokio::test]
async fn project_overdue_counts_only_open_tasks() {
    let pool = pool().await;
    let p = project_service::create(&pool, project_input("P")).await.unwrap();
    let pid = Some(p.project.id.clone());
    task_with(&pool, "late", |i| { i.project_id = pid.clone(); i.due_date = Some(due_in(-2)); }).await;
    task_with(&pool, "late but done", |i| { i.project_id = pid.clone(); i.due_date = Some(due_in(-2)); i.status = Some(TaskStatus::Completed); }).await;
    task_with(&pool, "future", |i| { i.project_id = pid.clone(); i.due_date = Some(due_in(2)); }).await;
    assert_eq!(project_service::get(&pool, &p.project.id).await.unwrap().overdue, 1);
}

#[tokio::test]
async fn categories_and_tags_can_be_managed_and_assigned() {
    let pool = pool().await;
    let cat = taxonomy_service::create(&pool, Kind::Category, LabelInput { name: "Work".into(), color: Some("#abcdef".into()) }).await.unwrap();
    assert_eq!(cat.color, "#ABCDEF");
    assert!(matches!(
        taxonomy_service::create(&pool, Kind::Category, LabelInput { name: "work".into(), color: None }).await,
        Err(AppError::Conflict(_))
    ), "names are unique ignoring case");
    let tag = taxonomy_service::create(&pool, Kind::Tag, LabelInput { name: "urgent".into(), color: None }).await.unwrap();
    let t = task_with(&pool, "Tagged", |i| { i.category_id = Some(cat.id.clone()); i.tag_ids = vec![tag.id.clone(), tag.id.clone()]; }).await;
    assert_eq!(t.category_name.as_deref(), Some("Work"));
    assert_eq!(t.tags.len(), 1, "duplicate tag ids collapse");

    let renamed = taxonomy_service::update(&pool, Kind::Tag, &tag.id, LabelInput { name: "ASAP".into(), color: Some("#F06A78".into()) }).await.unwrap();
    assert_eq!((renamed.name.as_str(), renamed.task_count), ("ASAP", 1));
    assert_eq!(task_service::get(&pool, &t.id).await.unwrap().tags[0].name, "ASAP");

    let by_tag = TaskFilter { tag_id: Some(tag.id.clone()), ..Default::default() };
    assert_eq!(task_service::list(&pool, &by_tag).await.unwrap().len(), 1);

    taxonomy_service::delete(&pool, Kind::Tag, &tag.id).await.unwrap();
    taxonomy_service::delete(&pool, Kind::Category, &cat.id).await.unwrap();
    let after = task_service::get(&pool, &t.id).await.unwrap();
    assert!(after.tags.is_empty() && after.category_id.is_none());
}

#[tokio::test]
async fn searches_title_description_project_category_and_tag() {
    let pool = pool().await;
    let p = project_service::create(&pool, project_input("Zephyr launch")).await.unwrap();
    let c = taxonomy_service::create(&pool, Kind::Category, LabelInput { name: "Quartz".into(), color: None }).await.unwrap();
    let g = taxonomy_service::create(&pool, Kind::Tag, LabelInput { name: "umbrella".into(), color: None }).await.unwrap();
    task(&pool, "alpha title").await;
    task_with(&pool, "b", |i| i.description = "contains needle text".into()).await;
    task_with(&pool, "c", |i| i.project_id = Some(p.project.id.clone())).await;
    task_with(&pool, "d", |i| i.category_id = Some(c.id.clone())).await;
    task_with(&pool, "e", |i| i.tag_ids = vec![g.id.clone()]).await;
    let search = |q: &str| {
        let pool = pool.clone();
        let f = TaskFilter { search: Some(q.into()), ..Default::default() };
        async move { task_service::list(&pool, &f).await.unwrap().into_iter().map(|t| t.title).collect::<Vec<_>>() }
    };
    assert_eq!(search("ALPHA").await, ["alpha title"]);
    assert_eq!(search("needle").await, ["b"]);
    assert_eq!(search("zephyr").await, ["c"]);
    assert_eq!(search("quartz").await, ["d"]);
    assert_eq!(search("umbrel").await, ["e"]);
    assert!(search("nothing-matches").await.is_empty());
}

#[tokio::test]
async fn search_treats_wildcards_literally() {
    let pool = pool().await;
    task(&pool, "100% done").await;
    task(&pool, "plain").await;
    let f = TaskFilter { search: Some("%".into()), ..Default::default() };
    let r = task_service::list(&pool, &f).await.unwrap();
    assert_eq!(r.len(), 1);
    assert_eq!(r[0].title, "100% done");
    let injection = TaskFilter { search: Some("'; DROP TABLE tasks; --".into()), ..Default::default() };
    assert!(task_service::list(&pool, &injection).await.unwrap().is_empty());
    assert_eq!(task_service::list(&pool, &TaskFilter::default()).await.unwrap().len(), 2);
}

#[tokio::test]
async fn filters_by_status_priority_due_range_and_overdue() {
    let pool = pool().await;
    task_with(&pool, "late", |i| i.due_date = Some(due_in(-1))).await;
    task_with(&pool, "late done", |i| { i.due_date = Some(due_in(-1)); i.status = Some(TaskStatus::Completed); }).await;
    task_with(&pool, "soon", |i| { i.due_date = Some(due_in(2)); i.priority = Some(Priority::High); }).await;
    task(&pool, "undated").await;
    let titles = |f: TaskFilter| {
        let pool = pool.clone();
        async move { let mut v: Vec<_> = task_service::list(&pool, &f).await.unwrap().into_iter().map(|t| t.title).collect(); v.sort(); v }
    };
    assert_eq!(titles(TaskFilter { overdue_only: true, ..Default::default() }).await, ["late"]);
    assert_eq!(titles(TaskFilter { statuses: vec![TaskStatus::Completed], ..Default::default() }).await, ["late done"]);
    assert_eq!(titles(TaskFilter { priorities: vec![Priority::High], ..Default::default() }).await, ["soon"]);
    assert_eq!(titles(TaskFilter { due_from: Some(due_in(0)), due_to: Some(due_in(7)), ..Default::default() }).await, ["soon"]);
    assert_eq!(titles(TaskFilter { no_due_date: true, ..Default::default() }).await, ["undated"]);
}

#[tokio::test]
async fn today_overview_groups_tasks() {
    let pool = pool().await;
    task_with(&pool, "due today", |i| { i.due_date = Some(due_in(0)); i.priority = Some(Priority::High); }).await;
    task_with(&pool, "overdue", |i| i.due_date = Some(due_in(-3))).await;
    task_with(&pool, "tomorrow", |i| i.due_date = Some(due_in(1))).await;
    let finished = task(&pool, "finished today").await;
    task_service::set_status(&pool, &finished.id, TaskStatus::Completed).await.unwrap();
    let o = task_service::today_overview(&pool, today_local()).await.unwrap();
    assert_eq!(o.scheduled.len(), 1);
    assert_eq!(o.overdue.len(), 1);
    assert_eq!(o.completed.len(), 1);
    assert_eq!(o.priorities.len(), 1);
    assert_eq!((o.remaining, o.done), (2, 1));
    assert!((o.progress - 100.0 / 3.0).abs() < 0.01);
}

#[tokio::test]
async fn validates_task_input() {
    let pool = pool().await;
    assert!(is_validation(task_service::create(&pool, input("   ")).await));
    assert!(is_validation(task_service::create(&pool, input(&"x".repeat(201))).await));
    assert!(task_service::create(&pool, input(&"x".repeat(200))).await.is_ok());
    let mut bad_date = input("t");
    bad_date.due_date = Some("2026-13-45".into());
    assert!(is_validation(task_service::create(&pool, bad_date).await));
    let mut bad_project = input("t");
    bad_project.project_id = Some("does-not-exist".into());
    assert!(is_validation(task_service::create(&pool, bad_project).await), "foreign keys are enforced");
    let mut many = input("t");
    many.tag_ids = (0..21).map(|i| format!("tag{i}")).collect();
    assert!(is_validation(task_service::create(&pool, many).await));
    let mut long = input("t");
    long.description = "d".repeat(10_001);
    assert!(is_validation(task_service::create(&pool, long).await));
    // a failed create leaves nothing behind
    let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM tasks").fetch_one(&pool).await.unwrap();
    assert_eq!(n, 1);
}

#[tokio::test]
async fn validates_projects_labels_and_settings() {
    let pool = pool().await;
    assert!(is_validation(project_service::create(&pool, project_input("")).await));
    let mut bad_color = project_input("P");
    bad_color.color = Some("purple".into());
    assert!(is_validation(project_service::create(&pool, bad_color).await));
    let mut bad_range = project_input("P");
    bad_range.start_date = Some("2026-05-10".into());
    bad_range.target_date = Some("2026-05-01".into());
    assert!(is_validation(project_service::create(&pool, bad_range).await));
    assert!(is_validation(taxonomy_service::create(&pool, Kind::Tag, LabelInput { name: "x".repeat(41), color: None }).await));
    assert!(is_validation(settings_service::update(&pool, HashMap::from([("theme".into(), "neon".into())])).await));
    assert!(is_validation(settings_service::update(&pool, HashMap::from([("notify_days_before".into(), "99".into())])).await));
    assert!(is_validation(settings_service::update(&pool, HashMap::from([("nope".into(), "1".into())])).await));
}

#[tokio::test]
async fn settings_persist_over_defaults() {
    let pool = pool().await;
    let before = settings_service::get_all(&pool).await.unwrap();
    assert_eq!(before["theme"], "dark");
    assert_eq!(before["notifications_enabled"], "true");
    let after = settings_service::update(&pool, HashMap::from([("theme".into(), "Light".into()), ("display_name".into(), "  Sam ".into())])).await.unwrap();
    assert_eq!((after["theme"].as_str(), after["display_name"].as_str()), ("light", "Sam"));
}
