mod common;
use chrono::{Duration, NaiveDate};
use common::*;
use forgetask_lib::models::task::{Priority::*, TaskStatus::*};
use forgetask_lib::services::analytics_service::{self as an, Period};
use forgetask_lib::services::{dashboard_service, demo_service, task_service};

fn today() -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 3, 18).unwrap() // a Wednesday
}
fn ago(n: i64) -> NaiveDate {
    today() - Duration::days(n)
}

#[test]
fn totals_and_completion_rate() {
    let rows = vec![
        row(Completed, High, None, ago(5), Some(ago(1))),
        row(Completed, Low, None, ago(5), Some(ago(2))),
        row(Todo, Medium, Some(ago(1)), ago(3), None),       // overdue
        row(InProgress, Medium, Some(today()), ago(3), None), // due today: not overdue
        row(Backlog, Low, None, ago(3), None),
        row(Cancelled, Low, None, ago(3), None),
    ];
    let t = an::compute_totals(&rows, today());
    assert_eq!((t.total, t.completed, t.pending, t.overdue, t.cancelled), (6, 2, 3, 1, 1));
    assert_eq!(t.completion_rate, 40.0, "2 of 5 non-cancelled tasks");
}

#[test]
fn empty_data_yields_zeroes_not_nan() {
    let a = an::compute(&[], vec![], today());
    assert_eq!(a.totals.completion_rate, 0.0);
    assert_eq!(a.daily.len(), 30);
    assert_eq!(a.weekly.len(), 12);
    assert_eq!(a.monthly.len(), 12);
    assert!(a.trends.best_day.is_none() && a.trends.change_pct.is_none() && a.trends.on_time_rate.is_none());
    assert_eq!(a.trends.streak_days, 0);
}

#[test]
fn daily_series_buckets_by_day() {
    let rows = vec![
        row(Completed, Low, None, ago(2), Some(today())),
        row(Completed, Low, None, ago(2), Some(today())),
        row(Completed, Low, None, ago(9), Some(ago(1))),
        row(Todo, Low, None, ago(40), None), // older than the window
    ];
    let s = an::period_series(&rows, Period::Day, today(), 7);
    assert_eq!(s.len(), 7);
    assert_eq!(s[6].start, "2026-03-18");
    assert_eq!(s[6].completed, 2);
    assert_eq!(s[5].completed, 1);
    assert_eq!(s[4].created, 2, "both created two days ago");
    assert_eq!(s.iter().map(|d| d.created).sum::<i64>(), 2);
}

#[test]
fn weekly_series_starts_on_monday() {
    let rows = vec![
        row(Completed, Low, None, ago(30), Some(NaiveDate::from_ymd_opt(2026, 3, 16).unwrap())), // Monday this week
        row(Completed, Low, None, ago(30), Some(NaiveDate::from_ymd_opt(2026, 3, 15).unwrap())), // Sunday last week
    ];
    let s = an::period_series(&rows, Period::Week, today(), 4);
    assert_eq!(s[3].start, "2026-03-16");
    assert_eq!(s[2].start, "2026-03-09");
    assert_eq!((s[3].completed, s[2].completed), (1, 1));
}

#[test]
fn monthly_series_crosses_year_boundaries() {
    let jan = NaiveDate::from_ymd_opt(2026, 1, 20).unwrap();
    let dec = NaiveDate::from_ymd_opt(2025, 12, 31).unwrap();
    let rows = vec![row(Completed, Low, None, dec, Some(jan)), row(Completed, Low, None, dec, Some(dec))];
    let s = an::period_series(&rows, Period::Month, today(), 4);
    let starts: Vec<_> = s.iter().map(|p| p.start.as_str()).collect();
    assert_eq!(starts, ["2025-12-01", "2026-01-01", "2026-02-01", "2026-03-01"]);
    assert_eq!((s[0].completed, s[1].completed), (1, 1));
    assert_eq!(s[0].created, 2);
}

#[test]
fn priority_distribution_ignores_cancelled() {
    let rows = vec![
        row(Completed, Critical, None, ago(3), Some(ago(1))),
        row(Todo, Critical, Some(ago(2)), ago(3), None),
        row(Todo, Low, None, ago(3), None),
        row(Cancelled, Low, None, ago(3), None),
    ];
    let p = an::priority_stats(&rows, today());
    let crit = p.iter().find(|s| s.priority == Critical).unwrap();
    assert_eq!((crit.total, crit.completed, crit.pending, crit.overdue, crit.completion_rate), (2, 1, 1, 1, 50.0));
    let low = p.iter().find(|s| s.priority == Low).unwrap();
    assert_eq!(low.total, 1);
    assert_eq!(p.len(), 4);
}

#[test]
fn overdue_statistics() {
    let rows = vec![
        row(Todo, High, Some(ago(10)), ago(20), None),
        row(Todo, High, Some(ago(2)), ago(20), None),
        row(Todo, Low, Some(ago(3)), ago(20), None),
        row(Completed, Low, Some(ago(30)), ago(40), Some(ago(29))), // not overdue
        row(Todo, Low, Some(today()), ago(2), None),                // not overdue
    ];
    let o = an::overdue_stats(&rows, &[], today());
    assert_eq!(o.count, 3);
    assert_eq!(o.oldest_days, 10);
    assert_eq!(o.average_days, 5.0);
    assert_eq!(o.by_priority.iter().find(|(p, _)| *p == High).unwrap().1, 2);
    assert_eq!(o.by_project[0].name, "No project");
}

#[test]
fn productivity_trends() {
    let mut rows = Vec::new();
    // last 30 days: 3 completions (today, yesterday, 2 days ago); previous 30: 1.
    for d in [0, 1, 2] {
        rows.push(row(Completed, Low, Some(ago(d)), ago(10), Some(ago(d))));
    }
    rows.push(row(Completed, Low, Some(ago(40)), ago(50), Some(ago(35))));
    rows.push(row(Completed, Low, Some(ago(5)), ago(10), Some(ago(3)))); // one more, 3 days ago
    let t = an::trends(&rows, today());
    assert_eq!((t.completed_last_30, t.completed_previous_30), (4, 1));
    assert_eq!(t.change_pct, Some(300.0));
    assert_eq!(t.streak_days, 4, "today back through 3 days ago");
    assert!((t.average_per_day - 4.0 / 30.0).abs() < 1e-9);
    assert_eq!(t.best_day.as_ref().unwrap().count, 1);
    // On time: completed on/before due for every row except the one finished 3 days ago
    // (due 5 days ago) — i.e. all five are on time except the one due ago(40) completed ago(35).
    assert_eq!(t.on_time_rate, Some(60.0));
}

#[test]
fn streak_survives_a_day_without_completions_yet() {
    let rows = vec![row(Completed, Low, None, ago(5), Some(ago(1))), row(Completed, Low, None, ago(5), Some(ago(2)))];
    assert_eq!(an::trends(&rows, today()).streak_days, 2);
}

#[tokio::test]
async fn dashboard_reads_real_database_values() {
    let pool = pool().await;
    let a = task_with(&pool, "today", |i| { i.due_date = Some(due_in(0)); i.priority = Some(High); }).await;
    task_with(&pool, "late", |i| i.due_date = Some(due_in(-2))).await;
    task_with(&pool, "next week", |i| i.due_date = Some(due_in(5))).await;
    let done = task(&pool, "done").await;
    task_service::set_status(&pool, &done.id, Completed).await.unwrap();

    let d = dashboard_service::get(&pool, forgetask_lib::utils::dates::today_local()).await.unwrap();
    assert_eq!((d.totals.total, d.totals.completed, d.totals.pending, d.totals.overdue), (4, 1, 3, 1));
    assert_eq!(d.totals.completion_rate, 25.0);
    assert_eq!(d.weekly.len(), 7);
    assert_eq!(d.weekly[6].completed, 1);
    assert_eq!(d.monthly.len(), 6);
    assert_eq!(d.today_priorities.len(), 2);
    assert_eq!(d.today_priorities[0].id, a.id, "highest priority first");
    assert_eq!(d.upcoming.len(), 1);
    assert!(!d.recent_activity.is_empty());
}

#[tokio::test]
async fn demo_data_populates_every_chart() {
    let pool = pool().await;
    let today = forgetask_lib::utils::dates::today_local();
    let summary = demo_service::seed(&pool, today).await.unwrap();
    assert!(summary.tasks > 40 && summary.projects == 3);
    assert!(demo_service::seed(&pool, today).await.is_err(), "refuses a non-empty workspace");
    let a = an::get(&pool, today).await.unwrap();
    assert!(a.totals.completed > 20 && a.totals.overdue > 0);
    assert!(a.weekly.iter().any(|w| w.completed > 0));
    assert!(a.projects.iter().all(|p| p.total > 0));
    let o = task_service::today_overview(&pool, today).await.unwrap();
    assert!(o.done >= 2 && !o.scheduled.is_empty());
}
