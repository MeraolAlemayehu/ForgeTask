//! Optional sample workspace so the dashboard and charts have something to show.
//! Generated deterministically (simple LCG) relative to `today`.

use chrono::{Duration, Local, NaiveDate, TimeZone, Utc};
use sqlx::SqlitePool;
use uuid::Uuid;

use crate::errors::{AppError, AppResult};
use crate::models::data::*;
use crate::models::project::{Project, ProjectStatus};
use crate::models::task::{Priority, TaskStatus};
use crate::models::taxonomy::Label;
use crate::services::data_service;
use crate::utils::dates::fmt_date;

struct Lcg(u64);
impl Lcg {
    fn next(&mut self, n: u64) -> u64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (self.0 >> 33) % n.max(1)
    }
}

fn stamp(d: NaiveDate, hour: u32, min: u32) -> String {
    let naive = d.and_hms_opt(hour, min, 0).unwrap_or_default();
    let utc = Local
        .from_local_datetime(&naive)
        .earliest()
        .map(|l| l.with_timezone(&Utc))
        .unwrap_or_else(|| Utc.from_utc_datetime(&naive));
    utc.to_rfc3339_opts(chrono::SecondsFormat::Millis, true)
}

pub async fn is_empty(pool: &SqlitePool) -> AppResult<bool> {
    let n: i64 = sqlx::query_scalar("SELECT (SELECT COUNT(*) FROM tasks) + (SELECT COUNT(*) FROM projects)")
        .fetch_one(pool)
        .await?;
    Ok(n == 0)
}

pub fn build(today: NaiveDate) -> ExportData {
    let new_id = || Uuid::new_v4().to_string();
    let created = stamp(today - Duration::days(80), 9, 0);

    let projects: Vec<Project> = [
        ("Ship ForgeTask 1.0", "Everything needed for the first public release.", "#8B7CFF", 70, 20),
        ("Home studio", "Desk, lighting and acoustic treatment.", "#42D9C8", 40, 35),
        ("Learn Rust", "Work through the book and build two small tools.", "#F5B94C", 60, 90),
    ]
    .iter()
    .map(|(name, desc, color, start, target)| Project {
        id: new_id(),
        name: name.to_string(),
        description: desc.to_string(),
        color: color.to_string(),
        status: ProjectStatus::Active,
        start_date: Some(fmt_date(today - Duration::days(*start))),
        target_date: Some(fmt_date(today + Duration::days(*target))),
        created_at: created.clone(),
    })
    .collect();

    let label = |name: &str, color: &str| Label {
        id: new_id(),
        name: name.into(),
        color: color.into(),
        created_at: created.clone(),
        task_count: 0,
    };
    let categories = vec![
        label("Work", "#8B7CFF"),
        label("Personal", "#42D9C8"),
        label("Health", "#35C98A"),
        label("Learning", "#F5B94C"),
        label("Finance", "#F06A78"),
    ];
    let tags = vec![
        label("quick win", "#35C98A"),
        label("deep work", "#8B7CFF"),
        label("waiting", "#F5B94C"),
        label("errand", "#42D9C8"),
        label("review", "#F06A78"),
    ];

    use Priority::*;
    use TaskStatus::*;
    // (title, description, project, category, tag, priority, status, due offset in days)
    let open: &[(&str, &str, Option<usize>, usize, Option<usize>, Priority, TaskStatus, Option<i64>)] = &[
        ("Fix sync bug in export dialog", "Large backups time out on slow disks.", Some(0), 0, Some(1), Critical, InProgress, Some(-3)),
        ("Write release notes", "Highlights, known limitations, upgrade steps.", Some(0), 0, Some(4), High, Todo, Some(-1)),
        ("Review installer screenshots", "", Some(0), 0, Some(4), Medium, Todo, Some(0)),
        ("Reply to beta tester feedback", "Six unanswered emails.", Some(0), 0, Some(0), High, Todo, Some(0)),
        ("Design empty states for Projects", "", Some(0), 0, Some(1), Medium, InProgress, Some(1)),
        ("Record two-minute product tour", "", Some(0), 0, None, Low, Backlog, Some(9)),
        ("Prepare launch checklist", "Store listing, changelog, announcement post.", Some(0), 0, None, High, Todo, Some(4)),
        ("Mount acoustic panels", "Four panels behind the monitor.", Some(1), 1, Some(3), Medium, Todo, Some(2)),
        ("Order cable management kit", "", Some(1), 1, Some(3), Low, Todo, Some(-2)),
        ("Pick warm desk lamp", "Compare three options under $80.", Some(1), 1, Some(0), Low, Backlog, None),
        ("Chapter 10: generics and traits", "Do the exercises too.", Some(2), 3, Some(1), Medium, InProgress, Some(3)),
        ("Build a CLI that renames photos", "", Some(2), 3, Some(1), Medium, Backlog, Some(18)),
        ("Read the async book", "", Some(2), 3, None, Low, Backlog, Some(30)),
        ("Book dentist appointment", "", None, 2, Some(3), Medium, Todo, Some(5)),
        ("Renew passport", "Photos and form already in the drawer.", None, 1, Some(3), High, Todo, Some(12)),
        ("Quarterly tax estimate", "", None, 4, Some(2), High, Todo, Some(7)),
        ("Morning run, 5 km", "", None, 2, Some(0), Low, Todo, Some(0)),
        ("Plan next month's budget", "", None, 4, None, Medium, Backlog, Some(14)),
    ];
    let done_titles = [
        "Triage open issues", "Sketch kanban interactions", "Set up CI pipeline", "Write migration tests",
        "Draft onboarding copy", "Review pull request", "Update dependencies", "Weekly planning",
        "Gym session", "Pay electricity bill", "Refactor settings page", "Call the accountant",
        "Clean up the inbox", "Backup the laptop", "Sand the desk", "Read two chapters",
        "Fix calendar navigation", "Polish dashboard spacing", "Test on a small screen", "Meal prep",
    ];

    let mut rng = Lcg(0x5EED_F04E);
    let mut tasks: Vec<ExportTask> = Vec::new();
    let mut logs: Vec<ExportActivity> = Vec::new();
    let mut position = 1024.0;
    let mut add = |tasks: &mut Vec<ExportTask>, title: &str, desc: &str, project: Option<usize>, cat: usize,
                   tag: Option<usize>, priority: Priority, status: TaskStatus, due: Option<NaiveDate>,
                   created: String, completed: Option<String>| {
        position += 1024.0;
        tasks.push(ExportTask {
            id: new_id(),
            title: title.into(),
            description: desc.into(),
            status,
            priority,
            due_date: due.map(fmt_date),
            created_at: created.clone(),
            updated_at: completed.clone().unwrap_or(created),
            completed_at: completed,
            project_id: project.map(|i| projects[i].id.clone()),
            category_id: Some(categories[cat].id.clone()),
            position,
            tag_ids: tag.map(|i| vec![tags[i].id.clone()]).unwrap_or_default(),
        });
    };

    // Completed history over the past ~10 weeks, busier on weekdays.
    let mut n = 0;
    for back in (1..=70).rev() {
        let day = today - Duration::days(back);
        let weekday = day.format("%u").to_string().parse::<u32>().unwrap_or(1);
        let count = if weekday >= 6 { rng.next(2) } else { rng.next(4) };
        for _ in 0..count {
            let title = done_titles[n % done_titles.len()];
            n += 1;
            let project = if rng.next(3) == 0 { None } else { Some(rng.next(3) as usize) };
            let prio = [Low, Medium, Medium, High, Critical][rng.next(5) as usize];
            let created_day = day - Duration::days(rng.next(6) as i64);
            let due = if rng.next(3) == 0 { None } else { Some(day + Duration::days(rng.next(4) as i64 - 1)) };
            let done_at = stamp(day, 9 + rng.next(9) as u32, rng.next(60) as u32);
            add(&mut tasks, title, "", project, rng.next(5) as usize, None, prio, Completed, due,
                stamp(created_day, 8, 30), Some(done_at.clone()));
            if back <= 6 {
                logs.push(ExportActivity {
                    entity_type: "task".into(),
                    entity_id: tasks.last().map(|t| t.id.clone()).unwrap_or_default(),
                    action: "completed".into(),
                    message: format!("Completed “{title}”"),
                    created_at: done_at,
                });
            }
        }
    }
    for (title, desc, project, cat, tag, prio, status, due) in open {
        add(&mut tasks, title, desc, *project, *cat, *tag, *prio, *status,
            due.map(|d| today + Duration::days(d)),
            stamp(today - Duration::days(1 + rng.next(10) as i64), 10, 0), None);
    }
    // Two completed today so the Today view has progress.
    for title in ["Plan the day", "Inbox zero"] {
        let t = stamp(today, 8, 45);
        add(&mut tasks, title, "", None, 0, Some(0), Medium, Completed, Some(today), t.clone(), Some(t));
    }

    ExportData {
        app: EXPORT_APP.into(),
        format_version: EXPORT_FORMAT_VERSION,
        exported_at: stamp(today, 8, 0),
        app_version: env!("CARGO_PKG_VERSION").into(),
        projects,
        categories,
        tags,
        tasks,
        activity_logs: logs,
        settings: Default::default(),
    }
}

/// Loads sample data into an empty workspace.
pub async fn seed(pool: &SqlitePool, today: NaiveDate) -> AppResult<ImportSummary> {
    if !is_empty(pool).await? {
        return Err(AppError::validation("Sample data can only be loaded into an empty workspace"));
    }
    data_service::import(pool, build(today), ImportMode::Merge).await
}
