use serde::{Deserialize, Serialize};

use super::string_enum;
use super::taxonomy::TagRef;

string_enum! {
    TaskStatus {
        Backlog => "backlog",
        Todo => "todo",
        InProgress => "in_progress",
        Completed => "completed",
        Cancelled => "cancelled",
    }
}

string_enum! {
    Priority {
        Low => "low",
        Medium => "medium",
        High => "high",
        Critical => "critical",
    }
}

impl TaskStatus {
    /// Open tasks still need work: backlog, todo or in progress.
    pub fn is_open(&self) -> bool {
        matches!(self, TaskStatus::Backlog | TaskStatus::Todo | TaskStatus::InProgress)
    }
}

impl Priority {
    /// 0 (low) … 3 (critical)
    pub fn rank(&self) -> u8 {
        match self {
            Priority::Low => 0,
            Priority::Medium => 1,
            Priority::High => 2,
            Priority::Critical => 3,
        }
    }
}

/// A task as presented to the UI, with joined project / category / tag data.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Task {
    pub id: String,
    pub title: String,
    pub description: String,
    pub status: TaskStatus,
    pub priority: Priority,
    pub due_date: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    pub completed_at: Option<String>,
    pub project_id: Option<String>,
    pub project_name: Option<String>,
    pub project_color: Option<String>,
    pub category_id: Option<String>,
    pub category_name: Option<String>,
    pub category_color: Option<String>,
    pub position: f64,
    pub tags: Vec<TagRef>,
}

/// The persisted columns of a task (what the `tasks` table stores).
#[derive(Debug, Clone)]
pub struct TaskRecord {
    pub id: String,
    pub title: String,
    pub description: String,
    pub status: TaskStatus,
    pub priority: Priority,
    pub due_date: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    pub completed_at: Option<String>,
    pub project_id: Option<String>,
    pub category_id: Option<String>,
    pub position: f64,
}

impl From<&Task> for TaskRecord {
    fn from(t: &Task) -> Self {
        TaskRecord {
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
            category_id: t.category_id.clone(),
            position: t.position,
        }
    }
}

/// Payload for creating or editing a task.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct TaskInput {
    pub title: String,
    pub description: String,
    /// Defaults to `todo` on create; unchanged on update when omitted.
    pub status: Option<TaskStatus>,
    /// Defaults to the "default priority" setting on create; unchanged on update when omitted.
    pub priority: Option<Priority>,
    pub due_date: Option<String>,
    pub project_id: Option<String>,
    pub category_id: Option<String>,
    pub tag_ids: Vec<String>,
}

/// Query options for listing tasks.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct TaskFilter {
    /// Matches title, description, project name, category name and tag names.
    pub search: Option<String>,
    pub statuses: Vec<TaskStatus>,
    pub priorities: Vec<Priority>,
    /// A project id, or `"none"` for tasks without a project.
    pub project_id: Option<String>,
    /// A category id, or `"none"` for tasks without a category.
    pub category_id: Option<String>,
    pub tag_id: Option<String>,
    pub due_from: Option<String>,
    pub due_to: Option<String>,
    /// Only tasks with a due date before today that are still open.
    pub overdue_only: bool,
    /// Only tasks without a due date.
    pub no_due_date: bool,
    /// UTC timestamp lower bound for `completed_at`.
    pub completed_from: Option<String>,
    /// One of: created_at, updated_at, due_date, priority, title, status, position.
    pub sort_by: Option<String>,
    pub descending: bool,
    pub limit: Option<i64>,
}

/// Lightweight row used by analytics and notifications.
#[derive(Debug, Clone)]
pub struct StatRow {
    pub status: TaskStatus,
    pub priority: Priority,
    pub due_date: Option<String>,
    pub project_id: Option<String>,
    pub created_at: String,
    pub completed_at: Option<String>,
}

/// Result of the "Today" view.
#[derive(Debug, Clone, Serialize)]
pub struct TodayOverview {
    pub date: String,
    pub scheduled: Vec<Task>,
    pub overdue: Vec<Task>,
    pub completed: Vec<Task>,
    pub priorities: Vec<Task>,
    pub remaining: i64,
    pub done: i64,
    pub progress: f64,
}
