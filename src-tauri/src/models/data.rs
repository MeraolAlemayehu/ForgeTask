use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use super::project::Project;
use super::task::{Priority, TaskStatus};
use super::taxonomy::Label;

pub const EXPORT_APP: &str = "ForgeTask";
pub const EXPORT_FORMAT_VERSION: u32 = 1;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportTask {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub description: String,
    pub status: TaskStatus,
    pub priority: Priority,
    pub due_date: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    pub completed_at: Option<String>,
    pub project_id: Option<String>,
    pub category_id: Option<String>,
    #[serde(default)]
    pub position: f64,
    #[serde(default)]
    pub tag_ids: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportActivity {
    pub entity_type: String,
    pub entity_id: String,
    pub action: String,
    pub message: String,
    pub created_at: String,
}

/// The complete JSON backup document.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportData {
    pub app: String,
    pub format_version: u32,
    pub exported_at: String,
    #[serde(default)]
    pub app_version: String,
    #[serde(default)]
    pub projects: Vec<Project>,
    #[serde(default)]
    pub categories: Vec<Label>,
    #[serde(default)]
    pub tags: Vec<Label>,
    #[serde(default)]
    pub tasks: Vec<ExportTask>,
    #[serde(default)]
    pub activity_logs: Vec<ExportActivity>,
    #[serde(default)]
    pub settings: HashMap<String, String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ImportMode {
    /// Add or update items by id; existing data is kept.
    Merge,
    /// Delete everything first, then load the backup.
    Replace,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct ImportSummary {
    pub mode: ImportMode,
    pub projects: usize,
    pub categories: usize,
    pub tags: usize,
    pub tasks: usize,
}
