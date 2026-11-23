use serde::{Deserialize, Serialize};

use super::string_enum;

string_enum! {
    ProjectStatus {
        Active => "active",
        OnHold => "on_hold",
        Completed => "completed",
        Archived => "archived",
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Project {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub description: String,
    pub color: String,
    pub status: ProjectStatus,
    pub start_date: Option<String>,
    pub target_date: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct ProjectInput {
    pub name: String,
    pub description: String,
    pub color: Option<String>,
    pub status: Option<ProjectStatus>,
    pub start_date: Option<String>,
    pub target_date: Option<String>,
}

/// A project together with progress figures derived from its tasks.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct ProjectSummary {
    #[serde(flatten)]
    pub project: Project,
    pub total: i64,
    pub completed: i64,
    pub remaining: i64,
    pub overdue: i64,
    pub cancelled: i64,
    /// Completed ÷ (total − cancelled), as a percentage 0–100.
    pub progress: f64,
}
