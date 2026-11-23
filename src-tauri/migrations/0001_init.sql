-- ForgeTask schema v1
-- Dates (due_date, start_date, target_date) are local calendar dates: YYYY-MM-DD.
-- Timestamps (created_at, updated_at, completed_at) are UTC RFC 3339 with millisecond precision.

CREATE TABLE projects (
    id          TEXT PRIMARY KEY NOT NULL,
    name        TEXT NOT NULL CHECK (length(trim(name)) > 0),
    description TEXT NOT NULL DEFAULT '',
    color       TEXT NOT NULL DEFAULT '#8B7CFF',
    status      TEXT NOT NULL DEFAULT 'active'
                CHECK (status IN ('active', 'on_hold', 'completed', 'archived')),
    start_date  TEXT,
    target_date TEXT,
    created_at  TEXT NOT NULL
);

CREATE TABLE categories (
    id         TEXT PRIMARY KEY NOT NULL,
    name       TEXT NOT NULL COLLATE NOCASE UNIQUE CHECK (length(trim(name)) > 0),
    color      TEXT NOT NULL DEFAULT '#42D9C8',
    created_at TEXT NOT NULL
);

CREATE TABLE tags (
    id         TEXT PRIMARY KEY NOT NULL,
    name       TEXT NOT NULL COLLATE NOCASE UNIQUE CHECK (length(trim(name)) > 0),
    color      TEXT NOT NULL DEFAULT '#8B7CFF',
    created_at TEXT NOT NULL
);

CREATE TABLE tasks (
    id           TEXT PRIMARY KEY NOT NULL,
    title        TEXT NOT NULL CHECK (length(trim(title)) > 0),
    description  TEXT NOT NULL DEFAULT '',
    status       TEXT NOT NULL DEFAULT 'todo'
                 CHECK (status IN ('backlog', 'todo', 'in_progress', 'completed', 'cancelled')),
    priority     TEXT NOT NULL DEFAULT 'medium'
                 CHECK (priority IN ('low', 'medium', 'high', 'critical')),
    due_date     TEXT,
    created_at   TEXT NOT NULL,
    updated_at   TEXT NOT NULL,
    completed_at TEXT,
    project_id   TEXT REFERENCES projects (id) ON DELETE SET NULL,
    category_id  TEXT REFERENCES categories (id) ON DELETE SET NULL,
    position     REAL NOT NULL DEFAULT 0
);

CREATE TABLE task_tags (
    task_id TEXT NOT NULL REFERENCES tasks (id) ON DELETE CASCADE,
    tag_id  TEXT NOT NULL REFERENCES tags (id) ON DELETE CASCADE,
    PRIMARY KEY (task_id, tag_id)
);

CREATE TABLE activity_logs (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    entity_type TEXT NOT NULL,
    entity_id   TEXT NOT NULL,
    action      TEXT NOT NULL,
    message     TEXT NOT NULL,
    created_at  TEXT NOT NULL
);

CREATE TABLE settings (
    key        TEXT PRIMARY KEY NOT NULL,
    value      TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE INDEX idx_tasks_status       ON tasks (status);
CREATE INDEX idx_tasks_due_date     ON tasks (due_date);
CREATE INDEX idx_tasks_priority     ON tasks (priority);
CREATE INDEX idx_tasks_project      ON tasks (project_id);
CREATE INDEX idx_tasks_category     ON tasks (category_id);
CREATE INDEX idx_tasks_completed_at ON tasks (completed_at);
CREATE INDEX idx_tasks_position     ON tasks (status, position);
CREATE INDEX idx_task_tags_tag      ON task_tags (tag_id);
CREATE INDEX idx_activity_created   ON activity_logs (created_at DESC);
