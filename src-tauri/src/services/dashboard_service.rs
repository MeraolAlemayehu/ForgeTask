use chrono::NaiveDate;
use sqlx::SqlitePool;

use crate::errors::AppResult;
use crate::models::analytics::DashboardData;
use crate::models::project::ProjectStatus;
use crate::repositories::{activity_repo, project_repo, task_repo};
use crate::services::analytics_service::{self as an, Period};
use crate::services::task_service;
use crate::utils::dates::fmt_date;

pub async fn get(pool: &SqlitePool, today: NaiveDate) -> AppResult<DashboardData> {
    let overview = task_service::today_overview(pool, today).await?;
    let upcoming = task_service::upcoming(pool, today, 14, 6).await?;

    let mut conn = pool.acquire().await?;
    let rows = task_repo::stat_rows(&mut conn).await?;
    let recent_activity = activity_repo::recent(&mut conn, 8).await?;
    let projects: Vec<_> = project_repo::list_summaries(&mut conn, &fmt_date(today), None)
        .await?
        .into_iter()
        .filter(|p| matches!(p.project.status, ProjectStatus::Active | ProjectStatus::OnHold))
        .take(6)
        .collect();

    let mut today_priorities: Vec<_> = overview.overdue.iter().chain(overview.scheduled.iter()).cloned().collect();
    today_priorities.sort_by(|a, b| {
        b.priority.rank().cmp(&a.priority.rank()).then(a.due_date.cmp(&b.due_date))
    });
    today_priorities.truncate(5);

    Ok(DashboardData {
        today: fmt_date(today),
        totals: an::compute_totals(&rows, today),
        weekly: an::period_series(&rows, Period::Day, today, 7),
        monthly: an::period_series(&rows, Period::Month, today, 6),
        priority: an::priority_stats(&rows, today),
        today_priorities,
        upcoming,
        recent_activity,
        projects,
    })
}
