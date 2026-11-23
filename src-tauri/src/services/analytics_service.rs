//! Productivity statistics. The calculations are pure functions over `StatRow`s so they can be
//! tested without a database; `get` loads the rows and calls them.

use std::collections::{BTreeMap, HashMap};

use chrono::{Datelike, Duration, NaiveDate};
use sqlx::SqlitePool;

use crate::errors::AppResult;
use crate::models::analytics::*;
use crate::models::project::ProjectSummary;
use crate::models::task::{Priority, StatRow, TaskStatus};
use crate::repositories::{project_repo, task_repo};
use crate::utils::dates::{add_months, fmt_date, local_date_of, month_start, parse_date, week_start};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Period {
    Day,
    Week,
    Month,
}

fn pct(part: i64, whole: i64) -> f64 {
    if whole > 0 { part as f64 * 100.0 / whole as f64 } else { 0.0 }
}

fn is_overdue(r: &StatRow, today: &str) -> bool {
    r.status.is_open() && r.due_date.as_deref().map(|d| d < today).unwrap_or(false)
}

pub fn compute_totals(rows: &[StatRow], today: NaiveDate) -> Totals {
    let t = fmt_date(today);
    let total = rows.len() as i64;
    let completed = rows.iter().filter(|r| r.status == TaskStatus::Completed).count() as i64;
    let cancelled = rows.iter().filter(|r| r.status == TaskStatus::Cancelled).count() as i64;
    let pending = rows.iter().filter(|r| r.status.is_open()).count() as i64;
    let overdue = rows.iter().filter(|r| is_overdue(r, &t)).count() as i64;
    Totals { total, completed, pending, overdue, cancelled, completion_rate: pct(completed, total - cancelled) }
}

fn period_starts(period: Period, today: NaiveDate, count: usize) -> Vec<NaiveDate> {
    (0..count)
        .map(|i| {
            let back = (count - 1 - i) as i64;
            match period {
                Period::Day => today - Duration::days(back),
                Period::Week => week_start(today) - Duration::days(7 * back),
                Period::Month => add_months(month_start(today), -(back as i32)),
            }
        })
        .collect()
}

fn bucket(period: Period, first: NaiveDate, d: NaiveDate, count: usize) -> Option<usize> {
    if d < first {
        return None;
    }
    let idx = match period {
        Period::Day => (d - first).num_days(),
        Period::Week => (d - first).num_days() / 7,
        Period::Month => ((d.year() - first.year()) * 12 + d.month() as i32 - first.month() as i32) as i64,
    };
    (idx >= 0 && (idx as usize) < count).then_some(idx as usize)
}

/// `count` consecutive periods ending with the one that contains `today`.
pub fn period_series(rows: &[StatRow], period: Period, today: NaiveDate, count: usize) -> Vec<PeriodStat> {
    let starts = period_starts(period, today, count);
    let mut out: Vec<PeriodStat> = starts
        .iter()
        .map(|s| PeriodStat { start: fmt_date(*s), completed: 0, created: 0 })
        .collect();
    let Some(&first) = starts.first() else { return out };
    for r in rows {
        if let Some(i) = local_date_of(&r.created_at).and_then(|d| bucket(period, first, d, count)) {
            out[i].created += 1;
        }
        if r.status == TaskStatus::Completed {
            if let Some(i) = r.completed_at.as_deref().and_then(local_date_of).and_then(|d| bucket(period, first, d, count)) {
                out[i].completed += 1;
            }
        }
    }
    out
}

pub fn priority_stats(rows: &[StatRow], today: NaiveDate) -> Vec<PriorityStat> {
    let t = fmt_date(today);
    [Priority::Low, Priority::Medium, Priority::High, Priority::Critical]
        .into_iter()
        .map(|p| {
            let of: Vec<&StatRow> = rows.iter().filter(|r| r.priority == p && r.status != TaskStatus::Cancelled).collect();
            let completed = of.iter().filter(|r| r.status == TaskStatus::Completed).count() as i64;
            let pending = of.iter().filter(|r| r.status.is_open()).count() as i64;
            let overdue = of.iter().filter(|r| is_overdue(r, &t)).count() as i64;
            PriorityStat { priority: p, total: of.len() as i64, completed, pending, overdue, completion_rate: pct(completed, of.len() as i64) }
        })
        .collect()
}

pub fn overdue_stats(rows: &[StatRow], projects: &[ProjectSummary], today: NaiveDate) -> OverdueStats {
    let t = fmt_date(today);
    let overdue: Vec<(&StatRow, i64)> = rows
        .iter()
        .filter(|r| is_overdue(r, &t))
        .filter_map(|r| {
            let due = r.due_date.as_deref().and_then(parse_date)?;
            Some((r, (today - due).num_days()))
        })
        .collect();
    let by_priority = [Priority::Critical, Priority::High, Priority::Medium, Priority::Low]
        .into_iter()
        .map(|p| (p, overdue.iter().filter(|(r, _)| r.priority == p).count() as i64))
        .collect();
    let mut per_project: HashMap<Option<&str>, i64> = HashMap::new();
    for (r, _) in &overdue {
        *per_project.entry(r.project_id.as_deref()).or_default() += 1;
    }
    let mut by_project: Vec<NamedCount> = per_project
        .into_iter()
        .map(|(id, count)| match id.and_then(|id| projects.iter().find(|p| p.project.id == id)) {
            Some(p) => NamedCount { name: p.project.name.clone(), color: Some(p.project.color.clone()), count },
            None => NamedCount { name: "No project".into(), color: None, count },
        })
        .collect();
    by_project.sort_by(|a, b| b.count.cmp(&a.count).then(a.name.cmp(&b.name)));
    let sum: i64 = overdue.iter().map(|(_, d)| d).sum();
    OverdueStats {
        count: overdue.len() as i64,
        by_priority,
        by_project,
        oldest_days: overdue.iter().map(|(_, d)| *d).max().unwrap_or(0),
        average_days: if overdue.is_empty() { 0.0 } else { sum as f64 / overdue.len() as f64 },
    }
}

pub fn trends(rows: &[StatRow], today: NaiveDate) -> Trends {
    let mut per_day: BTreeMap<NaiveDate, i64> = BTreeMap::new();
    let mut with_due = 0;
    let mut on_time = 0;
    for r in rows.iter().filter(|r| r.status == TaskStatus::Completed) {
        let Some(done) = r.completed_at.as_deref().and_then(local_date_of) else { continue };
        *per_day.entry(done).or_default() += 1;
        if let Some(due) = r.due_date.as_deref().and_then(parse_date) {
            with_due += 1;
            if done <= due {
                on_time += 1;
            }
        }
    }
    let sum_range = |from: NaiveDate, to: NaiveDate| -> i64 { per_day.range(from..=to).map(|(_, c)| c).sum() };
    let last = sum_range(today - Duration::days(29), today);
    let prev = sum_range(today - Duration::days(59), today - Duration::days(30));
    let mut cursor = if per_day.get(&today).copied().unwrap_or(0) > 0 { today } else { today - Duration::days(1) };
    let mut streak = 0;
    while per_day.get(&cursor).copied().unwrap_or(0) > 0 {
        streak += 1;
        cursor -= Duration::days(1);
    }
    let best_day = per_day
        .iter()
        .max_by_key(|(d, c)| (**c, **d))
        .map(|(d, c)| BestDay { date: fmt_date(*d), count: *c });
    Trends {
        completed_last_30: last,
        completed_previous_30: prev,
        change_pct: (prev > 0).then(|| (last - prev) as f64 * 100.0 / prev as f64),
        average_per_day: last as f64 / 30.0,
        streak_days: streak,
        best_day,
        on_time_rate: (with_due > 0).then(|| on_time as f64 * 100.0 / with_due as f64),
    }
}

pub fn compute(rows: &[StatRow], projects: Vec<ProjectSummary>, today: NaiveDate) -> Analytics {
    Analytics {
        today: fmt_date(today),
        totals: compute_totals(rows, today),
        daily: period_series(rows, Period::Day, today, 30),
        weekly: period_series(rows, Period::Week, today, 12),
        monthly: period_series(rows, Period::Month, today, 12),
        priority: priority_stats(rows, today),
        overdue: overdue_stats(rows, &projects, today),
        trends: trends(rows, today),
        projects,
    }
}

pub async fn get(pool: &SqlitePool, today: NaiveDate) -> AppResult<Analytics> {
    let mut conn = pool.acquire().await?;
    let rows = task_repo::stat_rows(&mut conn).await?;
    let projects = project_repo::list_summaries(&mut conn, &fmt_date(today), None).await?;
    Ok(compute(&rows, projects, today))
}
