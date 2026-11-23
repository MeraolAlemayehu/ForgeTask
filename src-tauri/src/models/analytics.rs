use serde::Serialize;

use super::task::{Priority, Task};
use super::{activity::ActivityLog, project::ProjectSummary};

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Totals {
    pub total: i64,
    pub completed: i64,
    pub pending: i64,
    pub overdue: i64,
    pub cancelled: i64,
    /// Completed ÷ (total − cancelled), 0–100.
    pub completion_rate: f64,
}

/// Completed / created counts for one day, week or month.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct PeriodStat {
    /// First day of the period (YYYY-MM-DD).
    pub start: String,
    pub completed: i64,
    pub created: i64,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct PriorityStat {
    pub priority: Priority,
    pub total: i64,
    pub completed: i64,
    pub pending: i64,
    pub overdue: i64,
    pub completion_rate: f64,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct NamedCount {
    pub name: String,
    pub color: Option<String>,
    pub count: i64,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct OverdueStats {
    pub count: i64,
    pub by_priority: Vec<(Priority, i64)>,
    pub by_project: Vec<NamedCount>,
    pub oldest_days: i64,
    pub average_days: f64,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct BestDay {
    pub date: String,
    pub count: i64,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Trends {
    pub completed_last_30: i64,
    pub completed_previous_30: i64,
    /// Percentage change versus the previous 30 days; `None` when there is nothing to compare.
    pub change_pct: Option<f64>,
    pub average_per_day: f64,
    /// Consecutive days (ending today or yesterday) with at least one completion.
    pub streak_days: i64,
    pub best_day: Option<BestDay>,
    /// Share of completed tasks with a due date that were finished on or before it.
    pub on_time_rate: Option<f64>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Analytics {
    pub today: String,
    pub totals: Totals,
    pub daily: Vec<PeriodStat>,
    pub weekly: Vec<PeriodStat>,
    pub monthly: Vec<PeriodStat>,
    pub priority: Vec<PriorityStat>,
    pub overdue: OverdueStats,
    pub trends: Trends,
    pub projects: Vec<ProjectSummary>,
}

#[derive(Debug, Clone, Serialize)]
pub struct DashboardData {
    pub today: String,
    pub totals: Totals,
    pub weekly: Vec<PeriodStat>,
    pub monthly: Vec<PeriodStat>,
    pub priority: Vec<PriorityStat>,
    pub today_priorities: Vec<Task>,
    pub upcoming: Vec<Task>,
    pub recent_activity: Vec<ActivityLog>,
    pub projects: Vec<ProjectSummary>,
}
