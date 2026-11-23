#![allow(dead_code)]
use chrono::{Duration, Local, NaiveDate, TimeZone, Utc};
use forgetask_lib::database;
use forgetask_lib::models::project::ProjectInput;
use forgetask_lib::models::task::{Priority, StatRow, Task, TaskInput, TaskStatus};
use forgetask_lib::services::task_service;
use forgetask_lib::utils::dates::{fmt_date, today_local};
use sqlx::SqlitePool;

pub async fn pool() -> SqlitePool {
    database::connect_in_memory().await.expect("in-memory database")
}

pub fn input(title: &str) -> TaskInput {
    TaskInput { title: title.into(), ..Default::default() }
}

pub fn due_in(days: i64) -> String {
    fmt_date(today_local() + Duration::days(days))
}

pub async fn task(pool: &SqlitePool, title: &str) -> Task {
    task_service::create(pool, input(title)).await.expect("create task")
}

pub async fn task_with(pool: &SqlitePool, title: &str, f: impl FnOnce(&mut TaskInput)) -> Task {
    let mut i = input(title);
    f(&mut i);
    task_service::create(pool, i).await.expect("create task")
}

pub fn project_input(name: &str) -> ProjectInput {
    ProjectInput { name: name.into(), ..Default::default() }
}

/// Local-time noon on `d` as a UTC RFC 3339 timestamp (stable regardless of the machine's zone).
pub fn noon(d: NaiveDate) -> String {
    let naive = d.and_hms_opt(12, 0, 0).unwrap();
    Local
        .from_local_datetime(&naive)
        .earliest()
        .map(|l| l.with_timezone(&Utc))
        .unwrap_or_else(|| Utc.from_utc_datetime(&naive))
        .to_rfc3339_opts(chrono::SecondsFormat::Millis, true)
}

pub fn row(status: TaskStatus, priority: Priority, due: Option<NaiveDate>, created: NaiveDate, completed: Option<NaiveDate>) -> StatRow {
    StatRow {
        status,
        priority,
        due_date: due.map(fmt_date),
        project_id: None,
        created_at: noon(created),
        completed_at: completed.map(noon),
    }
}
