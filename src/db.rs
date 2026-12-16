//! SQLite persistence. One file, portable next to the executable when possible.

use anyhow::Result;
use chrono::{Duration, Local, NaiveDate};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

use crate::model::{
    Account, Attachment, Category, Habit, HabitLog, Journey, JourneyEntry, MoodEntry, NotificationItem,
    Profile, Project, ReadingItem, ReadingList, Reminder, Snapshot, Status, TaskItem, TaskPriority,
    HabitPause, ReviewEntry, SavedView, TaskTemplate, TimeEntry, CustomStatusDef,
    TrashItem, TrashKind, Workspace,
};

const SCHEMA: &str = r#"
CREATE TABLE IF NOT EXISTS accounts (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    name        TEXT NOT NULL,
    email       TEXT NOT NULL UNIQUE COLLATE NOCASE,
    pass_hash   TEXT NOT NULL,
    salt        TEXT NOT NULL,
    created_at  TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS profiles (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    account_id  INTEGER NOT NULL DEFAULT 1,
    name        TEXT NOT NULL,
    tone        TEXT NOT NULL DEFAULT 'accent',
    position    INTEGER NOT NULL DEFAULT 0,
    is_default  INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE IF NOT EXISTS workspaces (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    account_id  INTEGER NOT NULL DEFAULT 1,
    profile_id  INTEGER REFERENCES profiles(id) ON DELETE SET NULL,
    name        TEXT NOT NULL,
    position    INTEGER NOT NULL DEFAULT 0,
    is_default  INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE IF NOT EXISTS projects (
    id           INTEGER PRIMARY KEY AUTOINCREMENT,
    account_id   INTEGER NOT NULL DEFAULT 1,
    workspace_id INTEGER REFERENCES workspaces(id) ON DELETE SET NULL,
    name         TEXT NOT NULL,
    tone         TEXT NOT NULL DEFAULT 'accent',
    position     INTEGER NOT NULL DEFAULT 0,
    is_default   INTEGER NOT NULL DEFAULT 0
);

-- A workspace can live in several profiles, a project in several workspaces,
-- a task in several projects. These tables are the truth; the *_id columns
-- above are only a legacy mirror of the first membership.
CREATE TABLE IF NOT EXISTS profile_workspaces (
    profile_id   INTEGER NOT NULL REFERENCES profiles(id) ON DELETE CASCADE,
    workspace_id INTEGER NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
    position     INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY (profile_id, workspace_id)
);

CREATE TABLE IF NOT EXISTS workspace_projects (
    workspace_id INTEGER NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
    project_id   INTEGER NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    position     INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY (workspace_id, project_id)
);

CREATE TABLE IF NOT EXISTS categories (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    account_id  INTEGER NOT NULL DEFAULT 1,
    name        TEXT NOT NULL,
    icon        TEXT NOT NULL DEFAULT 'dots',
    color       TEXT NOT NULL DEFAULT 'clay',
    position    INTEGER NOT NULL DEFAULT 0,
    created_at  TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS tags (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    name        TEXT NOT NULL UNIQUE
);

CREATE TABLE IF NOT EXISTS task_tags (
    task_id     INTEGER NOT NULL REFERENCES tasks(id) ON DELETE CASCADE,
    tag_id      INTEGER NOT NULL REFERENCES tags(id) ON DELETE CASCADE,
    PRIMARY KEY (task_id, tag_id)
);

CREATE TABLE IF NOT EXISTS tasks (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    account_id  INTEGER NOT NULL DEFAULT 1,
    parent_id   INTEGER REFERENCES tasks(id) ON DELETE CASCADE,
    project_id  INTEGER REFERENCES projects(id) ON DELETE SET NULL,
    title       TEXT NOT NULL,
    description TEXT NOT NULL DEFAULT '',
    status      TEXT NOT NULL DEFAULT 'todo',
    priority    TEXT NOT NULL DEFAULT 'unset',
    area        TEXT NOT NULL DEFAULT '',
    tag         TEXT NOT NULL DEFAULT '',
    time_label  TEXT NOT NULL DEFAULT '',
    note        TEXT NOT NULL DEFAULT '',
    position    INTEGER NOT NULL DEFAULT 0,
    pinned      INTEGER NOT NULL DEFAULT 0,
    category_id INTEGER REFERENCES categories(id) ON DELETE SET NULL,
    repeat      TEXT NOT NULL DEFAULT 'none',
    repeat_interval INTEGER NOT NULL DEFAULT 1,
    repeat_days INTEGER NOT NULL DEFAULT 0,
    repeat_anchor TEXT NOT NULL DEFAULT '',
    due_date    TEXT NOT NULL DEFAULT '',
    start_date  TEXT NOT NULL DEFAULT '',
    snooze_until TEXT NOT NULL DEFAULT '',
    created_at  TEXT NOT NULL,
    updated_at  TEXT NOT NULL,
    done_at     TEXT
);
CREATE INDEX IF NOT EXISTS idx_tasks_parent ON tasks(parent_id);

CREATE TABLE IF NOT EXISTS task_projects (
    task_id     INTEGER NOT NULL REFERENCES tasks(id) ON DELETE CASCADE,
    project_id  INTEGER NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    PRIMARY KEY (task_id, project_id)
);

-- Everything removed rests here first; snapshots carry its exact place.
CREATE TABLE IF NOT EXISTS trash (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    account_id  INTEGER NOT NULL DEFAULT 1,
    kind        TEXT NOT NULL,
    entity_id   INTEGER NOT NULL,
    label       TEXT NOT NULL,
    detail      TEXT NOT NULL DEFAULT '',
    snapshot    TEXT NOT NULL,
    deleted_at  TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS habits (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    account_id  INTEGER NOT NULL DEFAULT 1,
    name        TEXT NOT NULL,
    unit        TEXT NOT NULL DEFAULT 'times',
    goal        REAL NOT NULL DEFAULT 1,
    step        REAL NOT NULL DEFAULT 1,
    tone        TEXT NOT NULL DEFAULT 'accent',
    position    INTEGER NOT NULL DEFAULT 0,
    note        TEXT NOT NULL DEFAULT '',
    reminder    TEXT NOT NULL DEFAULT '',
    reminder_days INTEGER NOT NULL DEFAULT 127,
    last_notified TEXT NOT NULL DEFAULT '',
    category_id INTEGER REFERENCES categories(id) ON DELETE SET NULL,
    mode        TEXT NOT NULL DEFAULT 'quantity',
    parent_id   INTEGER REFERENCES habits(id) ON DELETE CASCADE,
    created_at  TEXT NOT NULL,
    grace_days  INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE IF NOT EXISTS habit_logs (
    habit_id    INTEGER NOT NULL REFERENCES habits(id) ON DELETE CASCADE,
    day         TEXT NOT NULL,
    amount      REAL NOT NULL DEFAULT 0,
    PRIMARY KEY (habit_id, day)
);

CREATE TABLE IF NOT EXISTS reminders (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    account_id  INTEGER NOT NULL DEFAULT 1,
    kind        TEXT NOT NULL,
    owner_id    INTEGER NOT NULL,
    at          TEXT NOT NULL,
    note        TEXT NOT NULL DEFAULT '',
    last_fired  TEXT NOT NULL DEFAULT '',
    position    INTEGER NOT NULL DEFAULT 0,
    created_at  TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_reminders_owner ON reminders(kind, owner_id);

CREATE TABLE IF NOT EXISTS moods (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    account_id  INTEGER NOT NULL DEFAULT 1,
    ts          TEXT NOT NULL,
    day         TEXT NOT NULL,
    key         TEXT NOT NULL,
    emoji       TEXT NOT NULL DEFAULT '',
    note        TEXT NOT NULL DEFAULT '',
    svg         TEXT
);
CREATE INDEX IF NOT EXISTS idx_moods_day ON moods(day);

CREATE TABLE IF NOT EXISTS settings (
    key         TEXT PRIMARY KEY,
    value       TEXT NOT NULL
);

-- One column per status on the Kanban board; seeded per account on first load.
CREATE TABLE IF NOT EXISTS board_columns (
    account_id  INTEGER NOT NULL,
    status      TEXT NOT NULL,
    position    INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY (account_id, status)
);

-- Account-defined statuses; each one automatically gets a board column.
CREATE TABLE IF NOT EXISTS custom_statuses (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    account_id  INTEGER NOT NULL,
    name        TEXT NOT NULL,
    glyph       TEXT NOT NULL DEFAULT '◆',
    icon        TEXT NOT NULL DEFAULT '',
    tone        TEXT NOT NULL DEFAULT 'accent',
    group_key   TEXT NOT NULL DEFAULT 'motion',
    settled     INTEGER NOT NULL DEFAULT 0,
    position    INTEGER NOT NULL DEFAULT 0,
    created_at  TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_custom_statuses_account ON custom_statuses(account_id);

-- Every toast and reminder fired for an account; the bell shows a red dot
-- until they are read. Kept as a scrollable notification log.
CREATE TABLE IF NOT EXISTS notifications (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    account_id  INTEGER NOT NULL,
    kind        TEXT NOT NULL DEFAULT 'toast',
    text        TEXT NOT NULL,
    at          TEXT NOT NULL,
    read        INTEGER NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS idx_notifications_account ON notifications(account_id, id);

-- Tracked time, one row per span. ended_at NULL means the timer is running.
CREATE TABLE IF NOT EXISTS task_time (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    account_id  INTEGER NOT NULL,
    task_id     INTEGER REFERENCES tasks(id) ON DELETE CASCADE,
    project_id  INTEGER REFERENCES projects(id) ON DELETE CASCADE,
    started_at  TEXT NOT NULL,
    ended_at    TEXT,
    seconds     INTEGER NOT NULL DEFAULT 0,
    note        TEXT NOT NULL DEFAULT ''
);
CREATE INDEX IF NOT EXISTS idx_task_time_account ON task_time(account_id);
CREATE INDEX IF NOT EXISTS idx_task_time_task ON task_time(task_id);

-- Saving things to read, grouped into lists that can also be created by the
-- browser extension through the local bridge.
CREATE TABLE IF NOT EXISTS reading_lists (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    account_id  INTEGER NOT NULL,
    name        TEXT NOT NULL,
    position    INTEGER NOT NULL DEFAULT 0,
    created_at  TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS reading_items (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    account_id  INTEGER NOT NULL,
    list_id     INTEGER REFERENCES reading_lists(id) ON DELETE SET NULL,
    title       TEXT NOT NULL,
    url         TEXT NOT NULL,
    note        TEXT NOT NULL DEFAULT '',
    read        INTEGER NOT NULL DEFAULT 0,
    progress    INTEGER NOT NULL DEFAULT 0,
    highlights  TEXT NOT NULL DEFAULT '',
    position    INTEGER NOT NULL DEFAULT 0,
    created_at  TEXT NOT NULL,
    UNIQUE(account_id, list_id, url)
);
CREATE INDEX IF NOT EXISTS idx_reading_items_list ON reading_items(list_id);

-- Journeys are timelines of things done: a collection with dated entries.
CREATE TABLE IF NOT EXISTS journeys (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    account_id  INTEGER NOT NULL,
    name        TEXT NOT NULL,
    note        TEXT NOT NULL DEFAULT '',
    color       TEXT NOT NULL DEFAULT 'accent',
    position    INTEGER NOT NULL DEFAULT 0,
    created_at  TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS journey_entries (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    account_id  INTEGER NOT NULL,
    journey_id  INTEGER NOT NULL REFERENCES journeys(id) ON DELETE CASCADE,
    title       TEXT NOT NULL,
    note        TEXT NOT NULL DEFAULT '',
    url         TEXT NOT NULL DEFAULT '',
    happened_on TEXT NOT NULL,
    position    INTEGER NOT NULL DEFAULT 0,
    created_at  TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_journey_entries ON journey_entries(journey_id, happened_on);

-- Optional files. Tasks attach generally; habits attach to one day; moods
-- attach to the entry (which already has a day).
CREATE TABLE IF NOT EXISTS attachments (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    account_id  INTEGER NOT NULL,
    kind        TEXT NOT NULL CHECK(kind IN ('task','habit','mood')),
    owner_id    INTEGER NOT NULL,
    day         TEXT NOT NULL DEFAULT '',
    name        TEXT NOT NULL,
    file        TEXT NOT NULL,
    size        INTEGER NOT NULL DEFAULT 0,
    created_at  TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_attachments_owner ON attachments(kind, owner_id, day);
CREATE VIRTUAL TABLE IF NOT EXISTS search_index USING fts5(
    account_id UNINDEXED,
    entity_kind UNINDEXED,
    entity_id UNINDEXED,
    title,
    body,
    tokenize='unicode61'
);
CREATE TABLE IF NOT EXISTS revisions (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    account_id  INTEGER NOT NULL,
    kind        TEXT NOT NULL,
    entity_id   INTEGER NOT NULL,
    payload     TEXT NOT NULL,
    created_at  TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_revisions_entity ON revisions(kind, entity_id, id);
CREATE TABLE IF NOT EXISTS saved_views (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    account_id  INTEGER NOT NULL,
    name        TEXT NOT NULL,
    payload     TEXT NOT NULL,
    created_at  TEXT NOT NULL,
    UNIQUE(account_id, name)
);
CREATE TABLE IF NOT EXISTS habit_skips (
    habit_id    INTEGER NOT NULL REFERENCES habits(id) ON DELETE CASCADE,
    day         TEXT NOT NULL,
    PRIMARY KEY (habit_id, day)
);
CREATE TABLE IF NOT EXISTS wellbeing_pauses (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    account_id  INTEGER NOT NULL,
    start_day   TEXT NOT NULL,
    end_day     TEXT NOT NULL,
    label       TEXT NOT NULL DEFAULT '',
    created_at  TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS automation_rules (
    account_id  INTEGER NOT NULL,
    rule_key    TEXT NOT NULL,
    enabled     INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY (account_id, rule_key)
);
CREATE TABLE IF NOT EXISTS reviews (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    account_id  INTEGER NOT NULL,
    week_start  TEXT NOT NULL,
    note        TEXT NOT NULL,
    created_at  TEXT NOT NULL,
    UNIQUE(account_id, week_start)
);
CREATE TABLE IF NOT EXISTS task_templates (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    account_id  INTEGER NOT NULL,
    name        TEXT NOT NULL,
    payload     TEXT NOT NULL,
    created_at  TEXT NOT NULL,
    UNIQUE(account_id, name)
);
CREATE TABLE IF NOT EXISTS task_dependencies (
    task_id       INTEGER NOT NULL REFERENCES tasks(id) ON DELETE CASCADE,
    depends_on_id INTEGER NOT NULL REFERENCES tasks(id) ON DELETE CASCADE,
    PRIMARY KEY (task_id, depends_on_id)
);
CREATE INDEX IF NOT EXISTS idx_task_dependencies_blocker ON task_dependencies(depends_on_id);

"#;

pub struct Database {
    pub conn: Connection,
    pub path: PathBuf,
}

fn data_dir() -> PathBuf {
    if let Ok(custom) = std::env::var("LATTICE_DATA") {
        let p = PathBuf::from(custom);
        let _ = std::fs::create_dir_all(&p);
        return p;
    }

    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|p| p.to_path_buf()));

    if let Some(dir) = &exe_dir {
        if dir.join("lattice.db").exists() {
            return dir.clone();
        }
        let probe = dir.join(".lattice-write-probe");
        if std::fs::write(&probe, b"ok").is_ok() {
            let _ = std::fs::remove_file(&probe);
            return dir.clone();
        }
    }

    let base = std::env::var("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|_| std::env::temp_dir());
    let dir = base.join("Lattice");
    let _ = std::fs::create_dir_all(&dir);
    dir
}

fn now_stamp() -> String {
    Local::now().format("%Y-%m-%dT%H:%M:%S").to_string()
}

fn table_columns(conn: &Connection, schema: &str, table: &str) -> Vec<String> {
    let sql = format!("PRAGMA {schema}.table_info({table})");
    let Ok(mut stmt) = conn.prepare(&sql) else {
        return Vec::new();
    };
    let Ok(rows) = stmt.query_map([], |r| r.get::<_, String>(1)) else {
        return Vec::new();
    };
    rows.flatten().collect()
}

fn elapsed_seconds(start: &str) -> i64 {
    chrono::NaiveDateTime::parse_from_str(start, "%Y-%m-%dT%H:%M:%S")
        .map(|start| (Local::now().naive_local() - start).num_seconds().max(0))
        .unwrap_or(0)
}

fn day_stamp(days_ago: i64) -> String {
    (Local::now() - Duration::days(days_ago))
        .format("%Y-%m-%d")
        .to_string()
}

fn ts_at(days_ago: i64, hour: u32, minute: u32) -> String {
    let date = (Local::now() - Duration::days(days_ago)).date_naive();
    let t = chrono::NaiveTime::from_hms_opt(hour, minute, 0).unwrap();
    chrono::NaiveDateTime::new(date, t)
        .format("%Y-%m-%dT%H:%M:%S")
        .to_string()
}

impl Database {
    pub fn open() -> Result<Self> {
        let dir = data_dir();
        Self::open_at(&dir.join("lattice.db"))
    }

    fn open_at(path: &Path) -> Result<Self> {
        let conn = Connection::open(path)?;
        conn.execute_batch(
            "PRAGMA foreign_keys = ON; PRAGMA journal_mode = WAL; PRAGMA synchronous = NORMAL; PRAGMA cache_size = -8000; PRAGMA temp_store = MEMORY;",
        )?;
        let mut db = Self { conn, path: path.to_path_buf() };
        db.conn.execute_batch(SCHEMA)?;
        db.migrate()?;
        let _ = db.conn.execute_batch(
            "CREATE INDEX IF NOT EXISTS idx_tasks_parent ON tasks(parent_id, position);
             CREATE INDEX IF NOT EXISTS idx_habit_logs_habit ON habit_logs(habit_id, day);
             CREATE INDEX IF NOT EXISTS idx_moods_account_day ON moods(account_id, day);
             CREATE INDEX IF NOT EXISTS idx_reminders_owner ON reminders(kind, owner_id);
             PRAGMA optimize;",
        );
        db.migrate_habit_reminders()?;
        db.seed_accounts()?;
        db.seed_if_empty()?;
        db.seed_org()?;
        db.backfill_links()?;
        db.mark_defaults()?;
        db.keep_demo_fresh()?;
        Ok(db)
    }

    /// Add columns and link tables introduced after the first preview without
    /// losing data. The link tables become the truth; the old *_id columns are
    /// kept as a mirror so nothing that reads them breaks.
    fn migrate(&mut self) -> Result<()> {
        let columns: [(&str, &str); 33] = [
            ("tasks", "account_id INTEGER NOT NULL DEFAULT 1"),
            ("profiles", "account_id INTEGER NOT NULL DEFAULT 1"),
            ("workspaces", "account_id INTEGER NOT NULL DEFAULT 1"),
            ("projects", "account_id INTEGER NOT NULL DEFAULT 1"),
            ("habits", "account_id INTEGER NOT NULL DEFAULT 1"),
            ("moods", "account_id INTEGER NOT NULL DEFAULT 1"),
            ("profiles", "is_default INTEGER NOT NULL DEFAULT 0"),
            ("workspaces", "is_default INTEGER NOT NULL DEFAULT 0"),
            ("projects", "is_default INTEGER NOT NULL DEFAULT 0"),
            ("tasks", "project_id INTEGER REFERENCES projects(id) ON DELETE SET NULL"),
            ("tasks", "priority TEXT NOT NULL DEFAULT 'unset'"),
            ("tasks", "area TEXT NOT NULL DEFAULT ''"),
            ("tasks", "description TEXT NOT NULL DEFAULT ''"),
            ("habits", "note TEXT NOT NULL DEFAULT ''"),
            ("habits", "reminder TEXT NOT NULL DEFAULT ''"),
            ("habits", "reminder_days INTEGER NOT NULL DEFAULT 127"),
            ("habits", "last_notified TEXT NOT NULL DEFAULT ''"),
            ("tasks", "pinned INTEGER NOT NULL DEFAULT 0"),
            ("tasks", "category_id INTEGER REFERENCES categories(id) ON DELETE SET NULL"),
            ("habits", "category_id INTEGER REFERENCES categories(id) ON DELETE SET NULL"),
            ("tasks", "repeat TEXT NOT NULL DEFAULT 'none'"),
            ("tasks", "repeat_interval INTEGER NOT NULL DEFAULT 1"),
            ("tasks", "repeat_days INTEGER NOT NULL DEFAULT 0"),
            ("tasks", "repeat_anchor TEXT NOT NULL DEFAULT ''"),
            ("habits", "mode TEXT NOT NULL DEFAULT 'quantity'"),
            ("habits", "parent_id INTEGER REFERENCES habits(id) ON DELETE CASCADE"),
            ("custom_statuses", "icon TEXT NOT NULL DEFAULT ''"),
            ("reading_items", "progress INTEGER NOT NULL DEFAULT 0"),
            ("reading_items", "highlights TEXT NOT NULL DEFAULT ''"),
            ("tasks", "due_date TEXT NOT NULL DEFAULT ''"),
            ("tasks", "start_date TEXT NOT NULL DEFAULT ''"),
            ("tasks", "snooze_until TEXT NOT NULL DEFAULT ''"),
            ("habits", "grace_days INTEGER NOT NULL DEFAULT 0"),
        ];
        for (table, decl) in columns {
            let mut present = false;
            {
                let mut stmt = self.conn.prepare(&format!("PRAGMA table_info({table})"))?;
                let rows = stmt.query_map([], |r| r.get::<_, String>(1))?;
                for name in rows.flatten() {
                    if decl.split_whitespace().next() == Some(name.as_str()) {
                        present = true;
                    }
                }
            }
            if !present {
                let _ = self
                    .conn
                    .execute_batch(&format!("ALTER TABLE {table} ADD COLUMN {decl};"));
            }
        }

        self.conn.execute_batch(
            "CREATE INDEX IF NOT EXISTS idx_tasks_project ON tasks(project_id);
             CREATE INDEX IF NOT EXISTS idx_tasks_account ON tasks(account_id);
             CREATE INDEX IF NOT EXISTS idx_profiles_account ON profiles(account_id);
             CREATE INDEX IF NOT EXISTS idx_workspaces_account ON workspaces(account_id);
             CREATE INDEX IF NOT EXISTS idx_projects_account ON projects(account_id);
             CREATE INDEX IF NOT EXISTS idx_habits_account ON habits(account_id);
             CREATE INDEX IF NOT EXISTS idx_moods_account ON moods(account_id);
             CREATE INDEX IF NOT EXISTS idx_trash_account ON trash(account_id);",
        )?;
        Ok(())
    }

    /// One demo account signs the preview in. New accounts are made on the
    /// sign-up screen, each with its own profiles, workspaces and projects.
    fn seed_accounts(&mut self) -> Result<()> {
        let count: i64 = self
            .conn
            .query_row("SELECT COUNT(*) FROM accounts", [], |r| r.get(0))?;
        if count == 0 {
            let salt = random_salt();
            self.conn.execute(
                "INSERT INTO accounts (name,email,pass_hash,salt,created_at)
                 VALUES (?1,?2,?3,?4,?5)",
                params![
                    "Amara",
                    "amara@lattice.local",
                    hash_password("lattice", &salt),
                    salt,
                    now_stamp()
                ],
            )?;
        }
        self.conn.execute(
            "UPDATE profiles SET account_id=1 WHERE account_id IS NULL OR account_id=0",
            [],
        )?;
        self.conn.execute(
            "UPDATE workspaces SET account_id=1 WHERE account_id IS NULL OR account_id=0",
            [],
        )?;
        self.conn.execute(
            "UPDATE projects SET account_id=1 WHERE account_id IS NULL OR account_id=0",
            [],
        )?;
        self.conn.execute(
            "UPDATE tasks SET account_id=1 WHERE account_id IS NULL OR account_id=0",
            [],
        )?;
        self.conn.execute(
            "UPDATE habits SET account_id=1 WHERE account_id IS NULL OR account_id=0",
            [],
        )?;
        self.conn.execute(
            "UPDATE moods SET account_id=1 WHERE account_id IS NULL OR account_id=0",
            [],
        )?;
        Ok(())
    }

    /// Fold the legacy single-parent columns into the link tables, once.
    fn backfill_links(&mut self) -> Result<()> {
        if self.get_setting("links_v1").as_deref() == Some("1") {
            return Ok(());
        }
        self.conn.execute_batch(
            "INSERT OR IGNORE INTO profile_workspaces (profile_id, workspace_id)
                 SELECT profile_id, id FROM workspaces WHERE profile_id IS NOT NULL;
             INSERT OR IGNORE INTO workspace_projects (workspace_id, project_id)
                 SELECT workspace_id, id FROM projects WHERE workspace_id IS NOT NULL;
             INSERT OR IGNORE INTO task_projects (task_id, project_id)
                 SELECT id, project_id FROM tasks WHERE project_id IS NOT NULL;",
        )?;
        self.set_setting("links_v1", "1");
        Ok(())
    }

    /// Every account keeps one default profile, workspace and project. Deleting
    /// anything above them re-homes the contents here instead of losing them.
    fn mark_defaults(&mut self) -> Result<()> {
        let accounts: Vec<i64> = {
            let mut stmt = self.conn.prepare("SELECT id FROM accounts")?;
            let rows = stmt.query_map([], |r| r.get::<_, i64>(0))?;
            rows.flatten().collect()
        };
        for account in accounts {
            let profile: Option<i64> = self
                .conn
                .query_row(
                    "SELECT id FROM profiles WHERE account_id=?1 AND is_default=1 LIMIT 1",
                    params![account],
                    |r| r.get(0),
                )
                .optional()?;
            let profile = match profile {
                Some(id) => id,
                None => {
                    let first: Option<i64> = self
                        .conn
                        .query_row(
                            "SELECT id FROM profiles WHERE account_id=?1 ORDER BY position,id LIMIT 1",
                            params![account],
                            |r| r.get(0),
                        )
                        .optional()?;
                    match first {
                        Some(id) => {
                            self.conn.execute(
                                "UPDATE profiles SET is_default=1 WHERE id=?1",
                                params![id],
                            )?;
                            id
                        }
                        None => continue,
                    }
                }
            };
            let workspace: Option<i64> = self
                .conn
                .query_row(
                    "SELECT id FROM workspaces WHERE account_id=?1 AND is_default=1 LIMIT 1",
                    params![account],
                    |r| r.get(0),
                )
                .optional()?;
            let workspace = match workspace {
                Some(id) => id,
                None => {
                    let first: Option<i64> = self
                        .conn
                        .query_row(
                            "SELECT w.id FROM workspaces w
                             JOIN profile_workspaces pw ON pw.workspace_id=w.id
                             WHERE w.account_id=?1 AND pw.profile_id=?2
                             ORDER BY w.position,w.id LIMIT 1",
                            params![account, profile],
                            |r| r.get(0),
                        )
                        .optional()?;
                    match first {
                        Some(id) => {
                            self.conn.execute(
                                "UPDATE workspaces SET is_default=1 WHERE id=?1",
                                params![id],
                            )?;
                            id
                        }
                        None => continue,
                    }
                }
            };
            let project: Option<i64> = self
                .conn
                .query_row(
                    "SELECT id FROM projects WHERE account_id=?1 AND is_default=1 LIMIT 1",
                    params![account],
                    |r| r.get(0),
                )
                .optional()?;
            if project.is_none() {
                let first: Option<i64> = self
                    .conn
                    .query_row(
                        "SELECT p.id FROM projects p
                         JOIN workspace_projects wp ON wp.project_id=p.id
                         WHERE p.account_id=?1 AND wp.workspace_id=?2
                         ORDER BY p.position,p.id LIMIT 1",
                        params![account, workspace],
                        |r| r.get(0),
                    )
                    .optional()?;
                if let Some(id) = first {
                    self.conn.execute(
                        "UPDATE projects SET is_default=1 WHERE id=?1",
                        params![id],
                    )?;
                }
            }
        }
        Ok(())
    }

    /// The account's shape: profiles > workspaces > projects, plus tags.
    /// Seeded once; existing tasks are folded into it by their old area names.
    fn seed_org(&mut self) -> Result<()> {
        let profiles: i64 = self
            .conn
            .query_row("SELECT COUNT(*) FROM profiles WHERE account_id=1", [], |r| r.get(0))?;
        if profiles > 0 {
            return Ok(());
        }

        let now = now_stamp();
        let insert_profile = |name: &str, tone: &str, pos: i64| -> Result<i64> {
            self.conn.execute(
                "INSERT INTO profiles (account_id,name,tone,position) VALUES (1,?1,?2,?3)",
                params![name, tone, pos],
            )?;
            Ok(self.conn.last_insert_rowid())
        };
        let personal = insert_profile("Personal", "clay", 0)?;
        let atelier = insert_profile("Atelier", "blue", 1)?;

        let insert_ws = |profile: i64, name: &str, pos: i64| -> Result<i64> {
            self.conn.execute(
                "INSERT INTO workspaces (account_id,profile_id,name,position) VALUES (1,?1,?2,?3)",
                params![profile, name, pos],
            )?;
            let id = self.conn.last_insert_rowid();
            self.conn.execute(
                "INSERT OR IGNORE INTO profile_workspaces (profile_id,workspace_id) VALUES (?1,?2)",
                params![profile, id],
            )?;
            Ok(id)
        };
        let everyday = insert_ws(personal, "Everyday", 0)?;
        let journeys = insert_ws(personal, "Journeys", 1)?;
        let studio = insert_ws(atelier, "Product studio", 0)?;
        let practice = insert_ws(atelier, "Practice", 1)?;

        let insert_project = |ws: i64, name: &str, tone: &str, pos: i64| -> Result<i64> {
            self.conn.execute(
                "INSERT INTO projects (account_id,workspace_id,name,tone,position) VALUES (1,?1,?2,?3,?4)",
                params![ws, name, tone, pos],
            )?;
            let id = self.conn.last_insert_rowid();
            self.conn.execute(
                "INSERT OR IGNORE INTO workspace_projects (workspace_id,project_id) VALUES (?1,?2)",
                params![ws, id],
            )?;
            Ok(id)
        };
        let home = insert_project(everyday, "Home", "clay", 0)?;
        let health = insert_project(everyday, "Health", "olive", 1)?;
        let reading = insert_project(everyday, "Reading", "plum", 2)?;
        let lisbon = insert_project(journeys, "Lisbon", "blue", 0)?;
        let lattice = insert_project(studio, "Lattice", "clay", 0)?;
        let design = insert_project(studio, "Design system", "plum", 1)?;
        let business = insert_project(practice, "Business", "teal", 0)?;
        let learning = insert_project(practice, "Learning", "blue", 1)?;

        let map: [(&str, i64); 11] = [
            ("Work", lattice),
            ("Personal", home),
            ("Travel", lisbon),
            ("Reading", reading),
            ("Health", health),
            ("Home", home),
            ("Reflection", home),
            ("Learning", learning),
            ("Product", lattice),
            ("Design", design),
            ("Business", business),
        ];

        for tag in [
            "work", "personal", "travel", "reading", "health", "home", "reflection",
            "learning", "product", "design", "business", "question", "idea", "savings",
            "quote", "urgent", "deep-work", "shipped",
        ] {
            self.conn.execute(
                "INSERT OR IGNORE INTO tags (name) VALUES (?1)",
                params![tag],
            )?;
        }

        let rows: Vec<(i64, String, String, String)> = {
            let mut stmt = self
                .conn
                .prepare("SELECT id,title,status,area FROM tasks")?;
            let mapped = stmt.query_map([], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, String>(3)?,
                ))
            })?;
            mapped.flatten().collect()
        };

        for (id, title, status_key, area) in rows {
            let status = Status::from_key(&status_key);
            let project = map
                .iter()
                .find(|(name, _)| *name == area)
                .map(|(_, id)| *id);
            let priority = TaskPriority::for_status(status);
            self.conn.execute(
                "UPDATE tasks SET project_id=?1, priority=?2, updated_at=?3 WHERE id=?4",
                params![project, priority.key(), now, id],
            )?;
            if let Some(project) = project {
                self.conn.execute(
                    "INSERT OR IGNORE INTO task_projects (task_id,project_id) VALUES (?1,?2)",
                    params![id, project],
                )?;
            }

            let mut tags: Vec<String> = Vec::new();
            if !area.is_empty() {
                tags.push(area.to_lowercase());
            }
            match status {
                Status::Question => tags.push("question".into()),
                Status::Idea => tags.push("idea".into()),
                Status::Savings => tags.push("savings".into()),
                Status::Quote => tags.push("quote".into()),
                Status::Fire | Status::Important => tags.push("urgent".into()),
                Status::Incomplete | Status::Star => tags.push("deep-work".into()),
                Status::Done => tags.push("shipped".into()),
                _ => {}
            }
            if title.to_lowercase().contains("design") {
                tags.push("design".into());
            }
            if title.to_lowercase().contains("lattice") {
                tags.push("product".into());
            }
            tags.sort();
            tags.dedup();
            for tag in tags {
                self.conn.execute(
                    "INSERT OR IGNORE INTO tags (name) VALUES (?1)",
                    params![tag],
                )?;
                let tag_id: i64 = self.conn.query_row(
                    "SELECT id FROM tags WHERE name=?1",
                    params![tag],
                    |r| r.get(0),
                )?;
                self.conn.execute(
                    "INSERT OR IGNORE INTO task_tags (task_id,tag_id) VALUES (?1,?2)",
                    params![id, tag_id],
                )?;
            }
        }
        Ok(())
    }

    fn seed_if_empty(&mut self) -> Result<()> {
        let count: i64 = self
            .conn
            .query_row("SELECT COUNT(*) FROM tasks", [], |r| r.get(0))?;
        if count > 0 {
            return Ok(());
        }
        self.seed()?;
        Ok(())
    }

    fn seed(&mut self) -> Result<()> {
        let now = now_stamp();
        let mut order = 0i64;

        // -- Tasks: every one of the 22 statuses appears at least once.
        let add = |parent: Option<i64>,
                       title: &str,
                       status: Status,
                       area: &str,
                       tag: &str,
                       time_label: &str,
                       note: &str,
                       done_ago: Option<i64>,
                       order: &mut i64|
         -> Result<i64> {
            *order += 1;
            let done_at = done_ago.map(|d| {
                let date = (Local::now() - Duration::days(d)).date_naive();
                let t = chrono::NaiveTime::from_hms_opt(9, 10, 0).unwrap();
                chrono::NaiveDateTime::new(date, t)
                    .format("%Y-%m-%dT%H:%M:%S")
                    .to_string()
            });
            self.conn.execute(
                "INSERT INTO tasks (parent_id,title,status,area,tag,time_label,note,position,created_at,updated_at,done_at)
                 VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?9,?10)",
                params![
                    parent,
                    title,
                    status.key(),
                    area,
                    tag,
                    time_label,
                    note,
                    *order,
                    now,
                    done_at
                ],
            )?;
            Ok(self.conn.last_insert_rowid())
        };

        let t1 = add(
            None,
            "Ship Lattice v0.1 preview to the team",
            Status::Done,
            "Work",
            "Work",
            "09:10",
            "",
            Some(0),
            &mut order,
        )?;
        let _ = t1;
        let t2 = add(
            None,
            "Design review \u{2014} task rows & the 22-status system",
            Status::Incomplete,
            "Work",
            "Work",
            "14:00",
            "1h 20m",
            None,
            &mut order,
        )?;
        let t2a = add(
            Some(t2),
            "Record the 90-second walkthrough",
            Status::Incomplete,
            "Work",
            "",
            "14:15",
            "3 takes",
            None,
            &mut order,
        )?;
        add(
            Some(t2a),
            "Trim the intro, keep the nesting demo",
            Status::Todo,
            "Work",
            "",
            "",
            "subtask \u{00B7} depth 2",
            None,
            &mut order,
        )?;
        add(
            Some(t2a),
            "Write the three talking points",
            Status::Done,
            "Work",
            "",
            "",
            "",
            Some(0),
            &mut order,
        )?;
        add(
            None,
            "Renew passport before the Lisbon trip",
            Status::Important,
            "Personal",
            "Personal",
            "due Friday",
            "",
            None,
            &mut order,
        )?;
        add(
            None,
            "Book flights to Lisbon",
            Status::Scheduling,
            "Travel",
            "Travel",
            "opens Wednesday",
            "",
            None,
            &mut order,
        )?;
        add(
            None,
            "Send Q1 roadmap to Priya",
            Status::Forwarded,
            "Work",
            "Work",
            "forwarded yesterday",
            "",
            None,
            &mut order,
        )?;
        add(
            None,
            "Rebuild the landing hero for the third time",
            Status::Canceled,
            "Work",
            "Work",
            "2 Dec",
            "",
            None,
            &mut order,
        )?;
        add(
            None,
            "Read 20 pages of The Creative Act",
            Status::Star,
            "Reading",
            "Reading",
            "20 of 50 pages",
            "",
            None,
            &mut order,
        )?;
        add(
            None,
            "Morning walk before coffee",
            Status::Done,
            "Health",
            "Health",
            "07:20",
            "",
            Some(0),
            &mut order,
        )?;
        add(
            None,
            "Water the fig tree",
            Status::Todo,
            "Home",
            "Home",
            "",
            "",
            None,
            &mut order,
        )?;
        add(
            None,
            "Ask Priya about the Q1 hiring plan",
            Status::Question,
            "Work",
            "Question",
            "",
            "",
            None,
            &mut order,
        )?;
        add(
            None,
            "The day is a page \u{2014} write only what you would read again",
            Status::Quote,
            "Reflection",
            "Quote",
            "",
            "",
            None,
            &mut order,
        )?;
        add(
            None,
            "Studio \u{2014} 14 Rue de Bretagne",
            Status::Location,
            "Travel",
            "Location",
            "",
            "",
            None,
            &mut order,
        )?;
        add(
            None,
            "Design systems reading list",
            Status::Bookmark,
            "Learning",
            "Bookmark",
            "",
            "",
            None,
            &mut order,
        )?;
        add(
            None,
            "Lattice sync is end-to-end encrypted",
            Status::Information,
            "Product",
            "Info",
            "",
            "",
            None,
            &mut order,
        )?;
        add(
            None,
            "Save 450 for the Lisbon trip",
            Status::Savings,
            "Travel",
            "Savings",
            "",
            "",
            None,
            &mut order,
        )?;
        add(
            None,
            "A tree view that folds like a notebook",
            Status::Idea,
            "Product",
            "Idea",
            "",
            "",
            None,
            &mut order,
        )?;
        add(
            None,
            "Custom units make habits honest",
            Status::Pros,
            "Product",
            "Pros",
            "",
            "",
            None,
            &mut order,
        )?;
        add(
            None,
            "Too many statuses can paralyze a list",
            Status::Cons,
            "Product",
            "Cons",
            "",
            "",
            None,
            &mut order,
        )?;
        add(
            None,
            "Ship the preview by Friday",
            Status::Fire,
            "Work",
            "Fire",
            "",
            "",
            None,
            &mut order,
        )?;
        add(
            None,
            "Nesting is the key insight",
            Status::Key,
            "Product",
            "Key",
            "",
            "",
            None,
            &mut order,
        )?;
        add(
            None,
            "First ten users said \u{201C}calm\u{201D}",
            Status::Win,
            "Product",
            "Win",
            "",
            "",
            None,
            &mut order,
        )?;
        add(
            None,
            "Raise prices next quarter",
            Status::Up,
            "Business",
            "Up",
            "",
            "",
            None,
            &mut order,
        )?;
        add(
            None,
            "Cut the onboarding tour",
            Status::Down,
            "Product",
            "Down",
            "",
            "",
            None,
            &mut order,
        )?;
        add(
            None,
            "Set up the SQLite schema",
            Status::Done,
            "Product",
            "Work",
            "",
            "",
            Some(1),
            &mut order,
        )?;
        add(
            None,
            "Sketch six art directions",
            Status::Done,
            "Design",
            "Design",
            "",
            "",
            Some(2),
            &mut order,
        )?;
        add(
            None,
            "Choose Organico + Midnight Brass",
            Status::Done,
            "Design",
            "Design",
            "",
            "",
            Some(3),
            &mut order,
        )?;
        add(
            None,
            "Wire the 22 statuses into the tree",
            Status::Done,
            "Product",
            "Work",
            "",
            "",
            Some(4),
            &mut order,
        )?;
        add(
            None,
            "Draft the habit tracker",
            Status::Done,
            "Product",
            "Health",
            "",
            "",
            Some(5),
            &mut order,
        )?;
        add(
            None,
            "Mood palette v1",
            Status::Done,
            "Design",
            "Design",
            "",
            "",
            Some(6),
            &mut order,
        )?;
        add(
            None,
            "Plan the Android port",
            Status::Todo,
            "Product",
            "Work",
            "",
            "",
            None,
            &mut order,
        )?;

        // -- Habits with custom units.
        let habits: [(&str, &str, f64, f64, &str); 5] = [
            ("Read", "pages", 50.0, 5.0, "accent"),
            ("Water", "bottles", 4.0, 1.0, "blue"),
            ("Walk", "min", 30.0, 5.0, "olive"),
            ("Journal", "entry", 1.0, 1.0, "plum"),
            ("Stretch", "min", 10.0, 5.0, "teal"),
        ];
        for (i, (name, unit, goal, step, tone)) in habits.iter().enumerate() {
            self.conn.execute(
                "INSERT INTO habits (name,unit,goal,step,tone,position,created_at)
                 VALUES (?1,?2,?3,?4,?5,?6,?7)",
                params![name, unit, goal, step, tone, i as i64, now],
            )?;
        }

        // -- Habit logs: 30 days of believable history, today partial.
        for habit in 1..=5i64 {
            for d in 1..30i64 {
                let h = pseudo(habit as u64 * 31 + d as u64 * 7);
                let goal = habits[(habit - 1) as usize].2;
                let step = habits[(habit - 1) as usize].3;
                let skip = h % 9 == 0;
                let amount = if skip {
                    0.0
                } else {
                    let steps = 1 + (h % 6);
                    (steps as f64 * step).min(goal)
                };
                if amount > 0.0 {
                    self.conn.execute(
                        "INSERT INTO habit_logs (habit_id,day,amount) VALUES (?1,?2,?3)",
                        params![habit, day_stamp(d), amount],
                    )?;
                }
            }
        }
        let today = day_stamp(0);
        for (habit, amount) in [(1i64, 20.0), (2, 2.0), (3, 15.0), (4, 1.0), (5, 0.0)] {
            if amount > 0.0 {
                self.conn.execute(
                    "INSERT INTO habit_logs (habit_id,day,amount) VALUES (?1,?2,?3)",
                    params![habit, today, amount],
                )?;
            }
        }

        // -- Moods: 30 days at 09:12, plus a second entry some days.
        let patterns = [
            "calm", "good", "flat", "calm", "great", "low", "calm", "good", "flat", "good",
            "calm", "great", "calm", "low", "good", "calm", "good", "flat", "calm", "great",
            "good", "calm", "low", "good", "calm", "great", "calm", "good", "flat", "calm",
        ];
        for (i, key) in patterns.iter().enumerate() {
            let def = crate::model::mood_def(key);
            let note = if i == 0 {
                "after a slow coffee"
            } else {
                ""
            };
            self.conn.execute(
                "INSERT INTO moods (ts,day,key,emoji,note,svg) VALUES (?1,?2,?3,?4,?5,NULL)",
                params![
                    ts_at(i as i64, 9, 12),
                    day_stamp(i as i64),
                    def.key,
                    def.emoji,
                    note
                ],
            )?;
        }
        self.conn.execute(
            "INSERT INTO moods (ts,day,key,emoji,note,svg) VALUES (?1,?2,?3,?4,?5,NULL)",
            params![
                ts_at(0, 13, 40),
                day_stamp(0),
                "good",
                crate::model::mood_def("good").emoji,
                "a long walk between meetings"
            ],
        )?;

        self.conn.execute(
            "INSERT INTO settings (key,value) VALUES ('skin','organico')
             ON CONFLICT(key) DO UPDATE SET value=excluded.value",
            [],
        )?;
        let _ = self.conn.execute(
            "INSERT INTO settings (key,value) VALUES ('demo','1')
             ON CONFLICT(key) DO UPDATE SET value=excluded.value",
            [],
        );
        let _ = self.conn.execute(
            "INSERT INTO settings (key,value) VALUES ('demo_day',?1)
             ON CONFLICT(key) DO UPDATE SET value=excluded.value",
            params![day_stamp(0)],
        );

        Ok(())
    }

    /// Keep the seeded preview alive: roll today's habit logs and mood forward
    /// when the clock passes midnight, so the ledger never opens empty.
    fn keep_demo_fresh(&mut self) -> Result<()> {
        if self.get_setting("demo").as_deref() != Some("1") {
            return Ok(());
        }
        let today = day_stamp(0);
        if self.get_setting("demo_day").as_deref() == Some(today.as_str()) {
            return Ok(());
        }
        let seeded: Vec<i64> = {
            let mut stmt = self.conn.prepare(
                "SELECT id FROM habits WHERE account_id=1 ORDER BY position,id LIMIT 4",
            )?;
            let rows = stmt.query_map([], |r| r.get::<_, i64>(0))?;
            rows.flatten().collect()
        };
        let amounts = [20.0f64, 2.0, 15.0, 1.0];
        for (habit, amount) in seeded.iter().zip(amounts) {
            self.conn.execute(
                "INSERT OR REPLACE INTO habit_logs (habit_id,day,amount) VALUES (?1,?2,?3)",
                params![habit, &today, amount],
            )?;
        }
        let moods_today: i64 = self.conn.query_row(
            "SELECT COUNT(*) FROM moods WHERE day=?1 AND account_id=1",
            params![&today],
            |r| r.get(0),
        )?;
        if moods_today == 0 {
            self.conn.execute(
                "INSERT INTO moods (account_id,ts,day,key,emoji,note,svg) VALUES (1,?1,?2,?3,?4,?5,NULL)",
                params![
                    ts_at(0, 13, 40),
                    &today,
                    "good",
                    crate::model::mood_def("good").emoji,
                    "a long walk between meetings"
                ],
            )?;
        }
        self.set_setting("demo_day", &today);
        Ok(())
    }

    // ---------------------------------------------------------------- tasks

    pub fn load_tasks(&self, account: i64) -> Result<Vec<TaskItem>> {
        let mut tags: std::collections::HashMap<i64, Vec<String>> = std::collections::HashMap::new();
        {
            let mut stmt = self.conn.prepare(
                "SELECT tt.task_id, t.name FROM task_tags tt
                 JOIN tags t ON t.id = tt.tag_id ORDER BY t.name",
            )?;
            let rows = stmt.query_map([], |r| {
                Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?))
            })?;
            for (id, name) in rows.flatten() {
                tags.entry(id).or_default().push(name);
            }
        }

        // Every project a task belongs to, in the projects' own order.
        let mut project_ids: std::collections::HashMap<i64, Vec<i64>> =
            std::collections::HashMap::new();
        let mut project_names: std::collections::HashMap<i64, Vec<String>> =
            std::collections::HashMap::new();
        {
            let mut stmt = self.conn.prepare(
                "SELECT tp.task_id, p.id, p.name
                 FROM task_projects tp
                 JOIN projects p ON p.id = tp.project_id
                 WHERE p.account_id = ?1
                 ORDER BY p.position, p.name",
            )?;
            let rows = stmt.query_map(params![account], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, i64>(1)?,
                    r.get::<_, String>(2)?,
                ))
            })?;
            for (task, project, name) in rows.flatten() {
                project_ids.entry(task).or_default().push(project);
                project_names.entry(task).or_default().push(name);
            }
        }

        let mut blocked: std::collections::HashMap<i64, Vec<i64>> =
            std::collections::HashMap::new();
        {
            let mut stmt = self.conn.prepare(
                "SELECT d.task_id, d.depends_on_id FROM task_dependencies d
                 JOIN tasks t ON t.id = d.task_id
                 WHERE t.account_id = ?1
                 ORDER BY d.depends_on_id",
            )?;
            let rows = stmt.query_map(params![account], |r| {
                Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?))
            })?;
            for (task, blocker) in rows.flatten() {
                blocked.entry(task).or_default().push(blocker);
            }
        }

        let pinned_first = self
            .get_setting("pinned_first")
            .map(|value| value != "0")
            .unwrap_or(true);
        let order = if pinned_first {
            "t.pinned DESC, t.position, t.id"
        } else {
            "t.position, t.id"
        };
        let mut stmt = self.conn.prepare(&format!(
            "SELECT t.id,t.parent_id,t.title,t.description,t.status,t.priority,t.time_label,t.note,
                    t.position,t.created_at,t.updated_at,t.done_at,t.pinned,t.category_id,
                    t.repeat,t.repeat_interval,t.repeat_days,t.repeat_anchor,t.due_date,t.start_date,t.snooze_until
             FROM tasks t
             WHERE t.account_id = ?1
             ORDER BY {order}",
        ))?;
        let rows = stmt.query_map(params![account], |r| {
            let id: i64 = r.get(0)?;
            let projects: Vec<String> = project_names.get(&id).cloned().unwrap_or_default();
            Ok(TaskItem {
                id,
                parent_id: r.get(1)?,
                project_ids: project_ids.get(&id).cloned().unwrap_or_default(),
                project: projects.first().cloned().unwrap_or_default(),
                title: r.get(2)?,
                description: r.get(3)?,
                status: Status::from_key(&r.get::<_, String>(4)?),
                priority: TaskPriority::from_key(&r.get::<_, String>(5)?),
                tags: tags.get(&id).cloned().unwrap_or_default(),
                time_label: r.get(6)?,
                note: r.get(7)?,
                position: r.get(8)?,
                pinned: r.get::<_, i64>(12)? != 0,
                category_id: r.get(13)?,
                repeat: r.get::<_, String>(14)?,
                repeat_interval: r.get::<_, i64>(15).unwrap_or(1),
                repeat_days: r.get::<_, i64>(16).unwrap_or(0) as u8,
                repeat_anchor: r.get(17)?,
                due_date: r.get(18)?,
                start_date: r.get(19)?,
                snooze_until: r.get(20)?,
                blocked_by: blocked.get(&id).cloned().unwrap_or_default(),
                created_at: r.get(9)?,
                updated_at: r.get(10)?,
                done_at: r.get(11)?,
            })
        })?;
        Ok(rows.flatten().collect())
    }

    pub fn insert_task(
        &self,
        account: i64,
        parent: Option<i64>,
        projects: &[i64],
        title: &str,
        priority: TaskPriority,
        tags: &[String],
    ) -> Result<i64> {
        self.insert_task_in_status(account, parent, projects, title, Status::Todo, priority, tags)
    }

    /// Same, but lands the task directly in a Kanban column's status.
    pub fn insert_task_in_status(
        &self,
        account: i64,
        parent: Option<i64>,
        projects: &[i64],
        title: &str,
        status: Status,
        priority: TaskPriority,
        tags: &[String],
    ) -> Result<i64> {
        let now = now_stamp();
        let pos: i64 = self.conn.query_row(
            "SELECT COALESCE(MAX(position),0)+1 FROM tasks WHERE parent_id IS ?1 AND account_id=?2",
            params![parent, account],
            |r| r.get(0),
        )?;
        let first = projects.first().copied();
        self.conn.execute(
            "INSERT INTO tasks (account_id,parent_id,project_id,title,description,status,priority,area,tag,time_label,note,position,created_at,updated_at,done_at)
             VALUES (?1,?2,?3,?4,'',?5,?6,'','','','',?7,?8,?8,NULL)",
            params![account, parent, first, title, status.key(), priority.key(), pos, now],
        )?;
        let id = self.conn.last_insert_rowid();
        for project in projects {
            self.conn.execute(
                "INSERT OR IGNORE INTO task_projects (task_id,project_id) VALUES (?1,?2)",
                params![id, project],
            )?;
        }
        for tag in tags {
            let clean = tag.trim().trim_start_matches('#').to_lowercase();
            if clean.is_empty() {
                continue;
            }
            self.conn.execute(
                "INSERT OR IGNORE INTO tags (name) VALUES (?1)",
                params![clean],
            )?;
            let tag_id: i64 = self.conn.query_row(
                "SELECT id FROM tags WHERE name=?1",
                params![clean],
                |r| r.get(0),
            )?;
            self.conn.execute(
                "INSERT OR IGNORE INTO task_tags (task_id,tag_id) VALUES (?1,?2)",
                params![id, tag_id],
            )?;
        }
        Ok(id)
    }

    /// Replace the set of projects a task belongs to.
    pub fn set_task_projects(&self, task: i64, projects: &[i64]) -> Result<()> {
        self.conn
            .execute("DELETE FROM task_projects WHERE task_id=?1", params![task])?;
        for project in projects {
            self.conn.execute(
                "INSERT OR IGNORE INTO task_projects (task_id,project_id) VALUES (?1,?2)",
                params![task, project],
            )?;
        }
        let first = projects.first().copied();
        self.conn.execute(
            "UPDATE tasks SET project_id=?1, updated_at=?2 WHERE id=?3",
            params![first, now_stamp(), task],
        )?;
        Ok(())
    }

    pub fn toggle_task_project(&self, task: i64, project: i64) -> Result<()> {
        let has: bool = self
            .conn
            .query_row(
                "SELECT COUNT(*) FROM task_projects WHERE task_id=?1 AND project_id=?2",
                params![task, project],
                |r| r.get::<_, i64>(0),
            )
            .map(|n| n > 0)?;
        if has {
            self.conn.execute(
                "DELETE FROM task_projects WHERE task_id=?1 AND project_id=?2",
                params![task, project],
            )?;
        } else {
            self.conn.execute(
                "INSERT OR IGNORE INTO task_projects (task_id,project_id) VALUES (?1,?2)",
                params![task, project],
            )?;
        }
        let first: Option<i64> = self
            .conn
            .query_row(
                "SELECT project_id FROM task_projects WHERE task_id=?1 LIMIT 1",
                params![task],
                |r| r.get(0),
            )
            .optional()?;
        self.conn.execute(
            "UPDATE tasks SET project_id=?1, updated_at=?2 WHERE id=?3",
            params![first, now_stamp(), task],
        )?;
        Ok(())
    }

    // ------------------------------------------------------------------ org

    pub fn load_org(
        &self,
        account: i64,
    ) -> Result<(Vec<Profile>, Vec<Workspace>, Vec<Project>)> {
        use std::collections::HashMap;

        let mut profile_links: HashMap<i64, Vec<i64>> = HashMap::new();
        {
            let mut stmt = self.conn.prepare(
                "SELECT pw.workspace_id, pw.profile_id FROM profile_workspaces pw
                 JOIN profiles p ON p.id = pw.profile_id WHERE p.account_id=?1",
            )?;
            let rows = stmt.query_map(params![account], |r| {
                Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?))
            })?;
            for (workspace, profile) in rows.flatten() {
                profile_links.entry(workspace).or_default().push(profile);
            }
        }
        let mut project_links: HashMap<i64, Vec<i64>> = HashMap::new();
        {
            let mut stmt = self.conn.prepare(
                "SELECT wp.project_id, wp.workspace_id FROM workspace_projects wp
                 JOIN projects p ON p.id = wp.project_id WHERE p.account_id=?1",
            )?;
            let rows = stmt.query_map(params![account], |r| {
                Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?))
            })?;
            for (project, workspace) in rows.flatten() {
                project_links.entry(project).or_default().push(workspace);
            }
        }

        let mut profiles = Vec::new();
        {
            let mut stmt = self.conn.prepare(
                "SELECT id,name,tone,is_default FROM profiles
                 WHERE account_id=?1 ORDER BY position,id",
            )?;
            let rows = stmt.query_map(params![account], |r| {
                Ok(Profile {
                    id: r.get(0)?,
                    name: r.get(1)?,
                    tone: r.get(2)?,
                    is_default: r.get::<_, i64>(3)? != 0,
                })
            })?;
            for row in rows.flatten() {
                profiles.push(row);
            }
        }

        let mut workspaces = Vec::new();
        {
            let mut stmt = self.conn.prepare(
                "SELECT id,name,is_default FROM workspaces
                 WHERE account_id=?1 ORDER BY position,id",
            )?;
            let rows = stmt.query_map(params![account], |r| {
                let id: i64 = r.get(0)?;
                Ok(Workspace {
                    id,
                    name: r.get(1)?,
                    profile_ids: profile_links.get(&id).cloned().unwrap_or_default(),
                    is_default: r.get::<_, i64>(2)? != 0,
                })
            })?;
            for row in rows.flatten() {
                workspaces.push(row);
            }
        }

        let mut projects = Vec::new();
        {
            let mut stmt = self.conn.prepare(
                "SELECT id,name,tone,is_default FROM projects
                 WHERE account_id=?1 ORDER BY position,id",
            )?;
            let rows = stmt.query_map(params![account], |r| {
                let id: i64 = r.get(0)?;
                Ok(Project {
                    id,
                    name: r.get(1)?,
                    tone: r.get(2)?,
                    workspace_ids: project_links.get(&id).cloned().unwrap_or_default(),
                    is_default: r.get::<_, i64>(3)? != 0,
                })
            })?;
            for row in rows.flatten() {
                projects.push(row);
            }
        }

        Ok((profiles, workspaces, projects))
    }

    // ---------------------------------------------------------------- create

    // ------------------------------------------------------------- categories

    pub fn categories(&self, account: i64) -> Result<Vec<Category>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, name, icon, color, position FROM categories
             WHERE account_id=?1 ORDER BY position, id",
        )?;
        let rows = stmt.query_map(params![account], |r| {
            Ok(Category {
                id: r.get(0)?,
                name: r.get(1)?,
                icon: r.get(2)?,
                color: r.get(3)?,
                position: r.get(4)?,
            })
        })?;
        Ok(rows.flatten().collect())
    }

    /// Seed the categories from the spec the first time an account is seen.
    pub fn ensure_categories(&self, account: i64) -> Result<()> {
        if !self.categories(account)?.is_empty() {
            return Ok(());
        }
        let defaults: [(&str, &str, &str); 15] = [
            ("Quit a bad habit", "ban", "olive"),
            ("Art", "palette", "plum"),
            ("Task", "check", "clay"),
            ("Meditation", "flower", "lavender"),
            ("Study", "book", "magenta"),
            ("Sports", "run", "coral"),
            ("Entertainment", "music", "rose"),
            ("Social", "users", "pink"),
            ("Finance", "coin", "amber"),
            ("Health", "heart", "rose"),
            ("Work", "briefcase", "plum"),
            ("Nutrition", "apple", "olive"),
            ("Home", "home", "clay"),
            ("Outdoor", "mountain", "lavender"),
            ("Other", "dots", "pink"),
        ];
        let now = now_stamp();
        for (index, (name, icon, color)) in defaults.iter().enumerate() {
            self.conn.execute(
                "INSERT INTO categories (account_id, name, icon, color, position, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![account, name, icon, color, index as i64, now],
            )?;
        }
        Ok(())
    }

    pub fn create_category(&self, account: i64, name: &str, icon: &str, color: &str) -> Result<i64> {
        let position = self.next_position("categories", account)?;
        self.conn.execute(
            "INSERT INTO categories (account_id, name, icon, color, position, created_at)
             VALUES (?1,?2,?3,?4,?5,?6)",
            params![account, name.trim(), icon, color, position, now_stamp()],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn update_category(&self, id: i64, name: &str, icon: &str, color: &str) -> Result<()> {
        self.conn.execute(
            "UPDATE categories SET name=?1, icon=?2, color=?3 WHERE id=?4",
            params![name.trim(), icon, color, id],
        )?;
        Ok(())
    }

    pub fn delete_category(&self, id: i64) -> Result<()> {
        self.conn
            .execute("DELETE FROM categories WHERE id=?1", params![id])?;
        Ok(())
    }

    pub fn set_task_category(&self, id: i64, category: Option<i64>) -> Result<()> {
        self.conn.execute(
            "UPDATE tasks SET category_id=?1, updated_at=?2 WHERE id=?3",
            params![category, now_stamp(), id],
        )?;
        Ok(())
    }

    pub fn set_task_repeat(
        &self,
        id: i64,
        unit: &str,
        interval: i64,
        days: u8,
        anchor: &str,
    ) -> Result<()> {
        self.conn.execute(
            "UPDATE tasks SET repeat=?1, repeat_interval=?2, repeat_days=?3, repeat_anchor=?4,
                              updated_at=?5
             WHERE id=?6",
            params![
                unit,
                interval.max(1),
                days as i64,
                anchor,
                now_stamp(),
                id
            ],
        )?;
        Ok(())
    }

    /// Store a task's optional due date and start date (`YYYY-MM-DD` or empty).
    pub fn set_task_planning(&self, id: i64, due_date: &str, start_date: &str) -> Result<()> {
        self.conn.execute(
            "UPDATE tasks SET due_date=?1, start_date=?2, updated_at=?3 WHERE id=?4",
            params![due_date.trim(), start_date.trim(), now_stamp(), id],
        )?;
        Ok(())
    }

    pub fn task_templates(&self, account: i64) -> Result<Vec<TaskTemplate>> {
        let mut stmt = self.conn.prepare(
            "SELECT payload FROM task_templates WHERE account_id=?1 ORDER BY name COLLATE NOCASE, name",
        )?;
        let rows = stmt.query_map(params![account], |row| row.get::<_, String>(0))?;
        let mut out = Vec::new();
        for payload in rows.flatten() {
            if let Ok(template) = serde_json::from_str::<TaskTemplate>(&payload) {
                out.push(template);
            }
        }
        Ok(out)
    }

    pub fn save_task_template(&self, account: i64, template: &TaskTemplate) -> Result<()> {
        let payload = serde_json::to_string(template)?;
        self.conn.execute(
            "INSERT INTO task_templates (account_id,name,payload,created_at) VALUES (?1,?2,?3,?4)
             ON CONFLICT(account_id,name) DO UPDATE SET payload=excluded.payload, created_at=excluded.created_at",
            params![account, template.name.trim(), payload, now_stamp()],
        )?;
        Ok(())
    }

    pub fn delete_task_template(&self, account: i64, name: &str) -> Result<()> {
        self.conn.execute(
            "DELETE FROM task_templates WHERE account_id=?1 AND name=?2",
            params![account, name],
        )?;
        Ok(())
    }

    // --------------------------------------------------------- full-text & views

    /// Rebuild the FTS5 index for one account from the live tables.
    pub fn rebuild_search_index(&self, account: i64) -> Result<()> {
        let mut entries: Vec<(&'static str, i64, String, String)> = Vec::new();
        {
            let mut stmt = self.conn.prepare(
                "SELECT id,title,description,note FROM tasks WHERE account_id=?1",
            )?;
            let rows = stmt.query_map(params![account], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, String>(3)?,
                ))
            })?;
            for (id, title, description, note) in rows.flatten() {
                entries.push(("task", id, title, format!("{description} {note}")));
            }
        }
        {
            let mut stmt = self
                .conn
                .prepare("SELECT id,name,note FROM habits WHERE account_id=?1")?;
            let rows = stmt.query_map(params![account], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                ))
            })?;
            for (id, name, note) in rows.flatten() {
                entries.push(("habit", id, name, note));
            }
        }
        {
            let mut stmt = self.conn.prepare(
                "SELECT id,title,note,highlights,url FROM reading_items WHERE account_id=?1",
            )?;
            let rows = stmt.query_map(params![account], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, String>(3)?,
                    r.get::<_, String>(4)?,
                ))
            })?;
            for (id, title, note, highlights, url) in rows.flatten() {
                entries.push(("reading-item", id, title, format!("{note} {highlights} {url}")));
            }
        }
        {
            let mut stmt = self
                .conn
                .prepare("SELECT id,name,note FROM journeys WHERE account_id=?1")?;
            let rows = stmt.query_map(params![account], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                ))
            })?;
            for (id, name, note) in rows.flatten() {
                entries.push(("journey", id, name, note));
            }
        }
        {
            let mut stmt = self.conn.prepare(
                "SELECT e.id, e.title, e.note, e.url FROM journey_entries e
                 JOIN journeys j ON j.id = e.journey_id
                 WHERE j.account_id=?1",
            )?;
            let rows = stmt.query_map(params![account], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, String>(3)?,
                ))
            })?;
            for (id, title, note, url) in rows.flatten() {
                entries.push(("journey-entry", id, title, format!("{note} {url}")));
            }
        }
        {
            let mut stmt = self.conn.prepare(
                "SELECT id,key,note,emoji FROM moods WHERE account_id=?1",
            )?;
            let rows = stmt.query_map(params![account], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, String>(3)?,
                ))
            })?;
            for (id, key, note, emoji) in rows.flatten() {
                let def = crate::model::mood_def(&key);
                entries.push((
                    "mood",
                    id,
                    format!("{emoji} {}", def.label),
                    format!("{} {note}", def.line),
                ));
            }
        }
        {
            let mut stmt = self
                .conn
                .prepare("SELECT id,name FROM categories WHERE account_id=?1")?;
            let rows = stmt.query_map(params![account], |r| {
                Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?))
            })?;
            for (id, name) in rows.flatten() {
                entries.push(("category", id, name, String::new()));
            }
        }
        {
            let mut stmt = self
                .conn
                .prepare("SELECT id,name FROM projects WHERE account_id=?1")?;
            let rows = stmt.query_map(params![account], |r| {
                Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?))
            })?;
            for (id, name) in rows.flatten() {
                entries.push(("project", id, name, String::new()));
            }
        }
        self.conn.execute(
            "DELETE FROM search_index WHERE account_id=?1",
            params![account],
        )?;
        for (kind, id, title, body) in entries {
            self.conn.execute(
                "INSERT INTO search_index (account_id,entity_kind,entity_id,title,body)
                 VALUES (?1,?2,?3,?4,?5)",
                params![account, kind, id, title, body],
            )?;
        }
        Ok(())
    }

    /// Ranked full-text search across titles and bodies; returns
    /// `(kind, id, title, snippet)` with `«»` marking matched terms.
    pub fn search_fts(
        &self,
        account: i64,
        raw: &str,
        limit: usize,
    ) -> Vec<(String, i64, String, String)> {
        let Some(query) = fts_match_query(raw) else {
            return Vec::new();
        };
        let Ok(mut stmt) = self.conn.prepare(
            "SELECT entity_kind, entity_id, title, snippet(search_index, 4, '«', '»', '…', 12)
             FROM search_index
             WHERE account_id = ?1 AND search_index MATCH ?2
             ORDER BY bm25(search_index) LIMIT ?3",
        ) else {
            return Vec::new();
        };
        let rows = stmt.query_map(params![account, query, limit as i64], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, i64>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, String>(3)?,
            ))
        });
        rows.map(|rows| rows.flatten().collect()).unwrap_or_default()
    }

    pub fn saved_views(&self, account: i64) -> Result<Vec<SavedView>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, payload FROM saved_views WHERE account_id=?1 ORDER BY name COLLATE NOCASE, name",
        )?;
        let rows = stmt.query_map(params![account], |r| {
            Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?))
        })?;
        let mut out = Vec::new();
        for (id, payload) in rows.flatten() {
            if let Ok(mut view) = serde_json::from_str::<SavedView>(&payload) {
                view.id = id;
                out.push(view);
            }
        }
        Ok(out)
    }

    pub fn save_saved_view(&self, account: i64, view: &SavedView) -> Result<i64> {
        let mut payload_view = view.clone();
        payload_view.id = 0;
        let payload = serde_json::to_string(&payload_view)?;
        self.conn.execute(
            "INSERT INTO saved_views (account_id,name,payload,created_at) VALUES (?1,?2,?3,?4)
             ON CONFLICT(account_id,name) DO UPDATE SET payload=excluded.payload, created_at=excluded.created_at",
            params![account, view.name.trim(), payload, now_stamp()],
        )?;
        let id: i64 = self.conn.query_row(
            "SELECT id FROM saved_views WHERE account_id=?1 AND name=?2",
            params![account, view.name.trim()],
            |r| r.get(0),
        )?;
        Ok(id)
    }

    pub fn delete_saved_view(&self, id: i64) -> Result<()> {
        self.conn
            .execute("DELETE FROM saved_views WHERE id=?1", params![id])?;
        Ok(())
    }

    pub fn reviews(&self, account: i64) -> Result<Vec<ReviewEntry>> {
        let mut stmt = self.conn.prepare(
            "SELECT week_start, note FROM reviews WHERE account_id=?1 ORDER BY week_start DESC LIMIT 60",
        )?;
        let rows = stmt.query_map(params![account], |r| {
            Ok(ReviewEntry {
                week_start: r.get(0)?,
                note: r.get(1)?,
            })
        })?;
        Ok(rows.flatten().collect())
    }

    pub fn save_review(&self, account: i64, week_start: &str, note: &str) -> Result<()> {
        self.conn.execute(
            "INSERT INTO reviews (account_id,week_start,note,created_at) VALUES (?1,?2,?3,?4)
             ON CONFLICT(account_id,week_start) DO UPDATE SET note=excluded.note, created_at=excluded.created_at",
            params![account, week_start, note.trim(), now_stamp()],
        )?;
        Ok(())
    }

    // --------------------------------------------------------- wellbeing

    pub fn set_habit_grace(&self, id: i64, grace_days: i64) -> Result<()> {
        self.conn.execute(
            "UPDATE habits SET grace_days=?1 WHERE id=?2",
            params![grace_days.clamp(0, 6), id],
        )?;
        Ok(())
    }

    pub fn load_habit_skips(&self, account: i64) -> Result<Vec<(i64, String)>> {
        let mut stmt = self.conn.prepare(
            "SELECT s.habit_id, s.day FROM habit_skips s
             JOIN habits h ON h.id = s.habit_id WHERE h.account_id=?1",
        )?;
        let rows = stmt.query_map(params![account], |r| Ok((r.get(0)?, r.get(1)?)))?;
        Ok(rows.flatten().collect())
    }

    pub fn set_habit_skip(&self, habit_id: i64, day: &str, skipped: bool) -> Result<()> {
        if skipped {
            self.conn.execute(
                "INSERT OR IGNORE INTO habit_skips (habit_id,day) VALUES (?1,?2)",
                params![habit_id, day],
            )?;
        } else {
            self.conn.execute(
                "DELETE FROM habit_skips WHERE habit_id=?1 AND day=?2",
                params![habit_id, day],
            )?;
        }
        Ok(())
    }

    pub fn load_pauses(&self, account: i64) -> Result<Vec<HabitPause>> {
        let mut stmt = self.conn.prepare(
            "SELECT id,start_day,end_day,label FROM wellbeing_pauses
             WHERE account_id=?1 ORDER BY start_day DESC, id DESC",
        )?;
        let rows = stmt.query_map(params![account], |r| {
            Ok(HabitPause {
                id: r.get(0)?,
                start_day: r.get(1)?,
                end_day: r.get(2)?,
                label: r.get(3)?,
            })
        })?;
        Ok(rows.flatten().collect())
    }

    pub fn add_pause(&self, account: i64, start_day: &str, end_day: &str, label: &str) -> Result<()> {
        self.conn.execute(
            "INSERT INTO wellbeing_pauses (account_id,start_day,end_day,label,created_at)
             VALUES (?1,?2,?3,?4,?5)",
            params![account, start_day, end_day, label, now_stamp()],
        )?;
        Ok(())
    }

    pub fn clear_pauses(&self, account: i64) -> Result<()> {
        self.conn.execute(
            "DELETE FROM wellbeing_pauses WHERE account_id=?1",
            params![account],
        )?;
        Ok(())
    }

    pub fn automation_rules(&self, account: i64) -> Result<Vec<(String, bool)>> {
        let mut stmt = self.conn.prepare(
            "SELECT rule_key, enabled FROM automation_rules WHERE account_id=?1 ORDER BY rule_key",
        )?;
        let rows = stmt.query_map(params![account], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)? != 0))
        })?;
        Ok(rows.flatten().collect())
    }

    pub fn set_automation(&self, account: i64, rule_key: &str, enabled: bool) -> Result<()> {
        self.conn.execute(
            "INSERT INTO automation_rules (account_id,rule_key,enabled) VALUES (?1,?2,?3)
             ON CONFLICT(account_id,rule_key) DO UPDATE SET enabled=excluded.enabled",
            params![account, rule_key, if enabled { 1 } else { 0 }],
        )?;
        Ok(())
    }

    /// Add one tag to a task without disturbing its existing tags.
    pub fn add_task_tag(&self, task: i64, tag: &str) -> Result<()> {
        let clean = tag.trim().trim_start_matches('#').to_lowercase();
        if clean.is_empty() {
            return Ok(());
        }
        self.conn
            .execute("INSERT OR IGNORE INTO tags (name) VALUES (?1)", params![clean])?;
        let tag_id: i64 = self.conn.query_row(
            "SELECT id FROM tags WHERE name=?1",
            params![clean],
            |r| r.get(0),
        )?;
        self.conn.execute(
            "INSERT OR IGNORE INTO task_tags (task_id,tag_id) VALUES (?1,?2)",
            params![task, tag_id],
        )?;
        Ok(())
    }

    // ------------------------------------------------- archive, revisions, repair

    fn user_tables(&self) -> Result<Vec<(String, Vec<String>)>> {
        let names: Vec<String> = {
            let mut stmt = self.conn.prepare(
                "SELECT name FROM sqlite_master
                 WHERE type='table' AND name NOT LIKE 'sqlite_%'
                   AND name NOT LIKE 'search_index%'
                 ORDER BY name",
            )?;
            let rows = stmt.query_map([], |r| r.get::<_, String>(0))?;
            rows.flatten()
                .filter(|name| is_user_table(name))
                .collect()
        };
        Ok(names
            .into_iter()
            .map(|name| {
                let cols = table_columns(&self.conn, "main", &name);
                (name, cols)
            })
            .collect())
    }

    /// Dump every user table (including header metadata) as a portable JSON archive.
    pub fn export_archive_json(&self) -> Result<String> {
        let mut tables = serde_json::Map::new();
        for (table, cols) in self.user_tables()? {
            let col_list = cols
                .iter()
                .map(|col| format!("\"{}\"", col.replace('"', "\"\"")))
                .collect::<Vec<_>>()
                .join(",");
            let mut stmt = self
                .conn
                .prepare(&format!("SELECT {col_list} FROM \"{table}\""))?;
            let mut rows: Vec<serde_json::Value> = Vec::new();
            {
                let mapped = stmt.query_map([], |row| {
                    let mut values = Vec::new();
                    for index in 0..cols.len() {
                        let value: rusqlite::types::Value = row.get(index)?;
                        values.push(sql_value_to_json(value));
                    }
                    Ok(serde_json::Value::Array(values))
                })?;
                for row in mapped.flatten() {
                    rows.push(row);
                }
            }
            tables.insert(
                table,
                serde_json::json!({ "columns": cols, "rows": rows }),
            );
        }
        let archive = serde_json::json!({
            "format": "lattice-archive-v1",
            "exported_at": now_stamp(),
            "tables": serde_json::Value::Object(tables),
        });
        Ok(serde_json::to_string_pretty(&archive)?)
    }

    /// Import a JSON archive over the live tables. Columns are intersected so
    /// archives from older builds load cleanly. Returns the number of rows written.
    pub fn import_archive_json(&mut self, text: &str) -> Result<usize> {
        let archive: serde_json::Value = serde_json::from_str(text)?;
        if archive.get("format").and_then(|v| v.as_str()) != Some("lattice-archive-v1") {
            anyhow::bail!("Not a Lattice archive");
        }
        let Some(tables) = archive.get("tables").and_then(|v| v.as_object()) else {
            anyhow::bail!("Archive has no tables");
        };
        let existing = self.user_tables()?;
        self.conn.execute_batch("PRAGMA foreign_keys=OFF;")?;
        let result = (|| -> Result<usize> {
            let tx = self.conn.transaction()?;
            let mut total = 0usize;
            for (table, existing_cols) in &existing {
                let Some(entry) = tables.get(table) else {
                    continue;
                };
                let archive_cols: Vec<String> =
                    serde_json::from_value(entry.get("columns").cloned().unwrap_or_default())
                        .unwrap_or_default();
                let common: Vec<String> = archive_cols
                    .iter()
                    .filter(|col| existing_cols.contains(col))
                    .cloned()
                    .collect();
                if common.is_empty() {
                    continue;
                }
                let indexes: Vec<usize> = common
                    .iter()
                    .map(|col| archive_cols.iter().position(|a| a == col).unwrap())
                    .collect();
                tx.execute(&format!("DELETE FROM \"{table}\""), [])?;
                let col_sql = common
                    .iter()
                    .map(|col| format!("\"{}\"", col.replace('"', "\"\"")))
                    .collect::<Vec<_>>()
                    .join(",");
                let placeholders = (1..=common.len())
                    .map(|i| format!("?{i}"))
                    .collect::<Vec<_>>()
                    .join(",");
                let sql = format!("INSERT INTO \"{table}\" ({col_sql}) VALUES ({placeholders})");
                let rows = entry.get("rows").and_then(|v| v.as_array()).cloned().unwrap_or_default();
                for row in rows {
                    let Some(values) = row.as_array() else {
                        continue;
                    };
                    let sql_values: Vec<rusqlite::types::Value> = indexes
                        .iter()
                        .map(|index| {
                            json_to_sql_value(values.get(*index).unwrap_or(&serde_json::Value::Null))
                        })
                        .collect();
                    let refs: Vec<&dyn rusqlite::ToSql> = sql_values
                        .iter()
                        .map(|value| value as &dyn rusqlite::ToSql)
                        .collect();
                    tx.execute(&sql, refs.as_slice())?;
                    total += 1;
                }
            }
            tx.commit()?;
            Ok(total)
        })();
        let _ = self.conn.execute_batch("PRAGMA foreign_keys=ON;");
        result
    }

    /// Snapshot the current state of a task into `revisions` before it changes.
    /// Keeps the newest 80 revisions per account.
    pub fn record_task_revision(&self, account: i64, task_id: i64) -> Result<()> {
        let row: Option<(String, String, String, String, String, String, String, String)> = self
            .conn
            .query_row(
                "SELECT title,description,note,status,priority,due_date,start_date,snooze_until
                 FROM tasks WHERE id=?1",
                params![task_id],
                |r| {
                    Ok((
                        r.get(0)?,
                        r.get(1)?,
                        r.get(2)?,
                        r.get(3)?,
                        r.get(4)?,
                        r.get(5)?,
                        r.get(6)?,
                        r.get(7)?,
                    ))
                },
            )
            .optional()?;
        let Some((title, description, note, status, priority, due_date, start_date, snooze_until)) =
            row
        else {
            return Ok(());
        };
        let payload = serde_json::json!({
            "title": title,
            "description": description,
            "note": note,
            "status": status,
            "priority": priority,
            "due_date": due_date,
            "start_date": start_date,
            "snooze_until": snooze_until,
        })
        .to_string();
        self.conn.execute(
            "INSERT INTO revisions (account_id,kind,entity_id,payload,created_at)
             VALUES (?1,'task',?2,?3,?4)",
            params![account, task_id, payload, now_stamp()],
        )?;
        self.conn.execute(
            "DELETE FROM revisions WHERE account_id=?1 AND id NOT IN (
                 SELECT id FROM revisions WHERE account_id=?1 ORDER BY id DESC LIMIT 80
             )",
            params![account],
        )?;
        Ok(())
    }

    /// Reindex, remove orphaned link/reminder rows and vacuum the database.
    pub fn repair_database(&self) -> Result<String> {
        let before: String = self
            .conn
            .query_row("PRAGMA integrity_check", [], |r| r.get(0))
            .unwrap_or_else(|_| "unknown".to_string());
        self.conn.execute_batch("REINDEX;")?;
        let mut cleaned = 0usize;
        let cleanup = [
            "DELETE FROM task_tags WHERE task_id NOT IN (SELECT id FROM tasks) OR tag_id NOT IN (SELECT id FROM tags)",
            "DELETE FROM task_projects WHERE task_id NOT IN (SELECT id FROM tasks) OR project_id NOT IN (SELECT id FROM projects)",
            "DELETE FROM task_dependencies WHERE task_id NOT IN (SELECT id FROM tasks) OR depends_on_id NOT IN (SELECT id FROM tasks)",
            "DELETE FROM reminders WHERE kind='task' AND owner_id NOT IN (SELECT id FROM tasks)",
            "DELETE FROM reminders WHERE kind='habit' AND owner_id NOT IN (SELECT id FROM habits)",
            "DELETE FROM notifications WHERE account_id NOT IN (SELECT id FROM accounts)",
            "UPDATE reading_items SET list_id=NULL WHERE list_id IS NOT NULL AND list_id NOT IN (SELECT id FROM reading_lists)",
        ];
        for sql in cleanup {
            if let Ok(changed) = self.conn.execute(sql, []) {
                cleaned += changed;
            }
        }
        self.conn.execute_batch("VACUUM;")?;
        let after: String = self
            .conn
            .query_row("PRAGMA integrity_check", [], |r| r.get(0))
            .unwrap_or_else(|_| "unknown".to_string());
        Ok(format!(
            "integrity {before} → {after} · cleaned {cleaned} orphan rows · reindexed and vacuumed"
        ))
    }

    pub fn set_task_snooze(&self, id: i64, until: &str) -> Result<()> {
        self.conn.execute(
            "UPDATE tasks SET snooze_until=?1, updated_at=?2 WHERE id=?3",
            params![until.trim(), now_stamp(), id],
        )?;
        Ok(())
    }

    /// Replace the set of tasks that must finish before `task` (its blockers).
    pub fn set_task_dependencies(&self, task: i64, blockers: &[i64]) -> Result<()> {
        self.conn.execute(
            "DELETE FROM task_dependencies WHERE task_id=?1",
            params![task],
        )?;
        for blocker in blockers {
            if *blocker != task {
                self.conn.execute(
                    "INSERT OR IGNORE INTO task_dependencies (task_id,depends_on_id) VALUES (?1,?2)",
                    params![task, blocker],
                )?;
            }
        }
        Ok(())
    }

    pub fn set_task_time_label(&self, id: i64, label: &str) -> Result<()> {
        self.conn.execute(
            "UPDATE tasks SET time_label=?1, updated_at=?2 WHERE id=?3",
            params![label, now_stamp(), id],
        )?;
        Ok(())
    }

    pub fn set_habit_category(&self, id: i64, category: Option<i64>) -> Result<()> {
        self.conn.execute(
            "UPDATE habits SET category_id=?1 WHERE id=?2",
            params![category, id],
        )?;
        Ok(())
    }

    pub fn set_habit_mode(&self, id: i64, mode: &str) -> Result<()> {
        self.conn.execute(
            "UPDATE habits SET mode=?1 WHERE id=?2",
            params![mode, id],
        )?;
        Ok(())
    }

    /// Promote a checklist's direct children to top-level habits when the
    /// parent is switched back to Quantity mode.
    pub fn detach_habit_children(&self, parent: i64) -> Result<()> {
        self.conn.execute(
            "UPDATE habits SET parent_id=NULL WHERE parent_id=?1",
            params![parent],
        )?;
        Ok(())
    }

    /// Insert a nested checklist item. Items are real habits: defaulting to a
    /// one-tick Quantity habit that can later be opened and changed (even into
    /// its own nested Checklist).
    pub fn insert_child_habit(
        &self,
        account: i64,
        parent: i64,
        name: &str,
        tone: &str,
        category: Option<i64>,
    ) -> Result<i64> {
        let now = now_stamp();
        let pos: i64 = self.conn.query_row(
            "SELECT COALESCE(MAX(position),0)+1 FROM habits WHERE account_id=?1",
            params![account],
            |r| r.get(0),
        )?;
        self.conn.execute(
            "INSERT INTO habits (account_id,name,unit,goal,step,tone,position,note,reminder,reminder_days,
                                 last_notified,category_id,created_at,mode,parent_id)
             VALUES (?1,?2,'done',1,1,?3,?4,'','',127,'',?5,?6,'quantity',?7)",
            params![account, name.trim(), tone, pos, category, now, parent],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    // ------------------------------------------------------------ reading list

    pub fn reading_lists(&self, account: i64) -> Result<Vec<ReadingList>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, name, position, created_at FROM reading_lists
             WHERE account_id = ?1 ORDER BY position, id",
        )?;
        let rows = stmt.query_map(params![account], |r| {
            Ok(ReadingList {
                id: r.get(0)?,
                name: r.get(1)?,
                position: r.get(2)?,
                created_at: r.get(3)?,
            })
        })?;
        Ok(rows.flatten().collect())
    }

    pub fn ensure_reading_list(&self, account: i64) -> Result<i64> {
        if let Some(list) = self.reading_lists(account)?.first() {
            return Ok(list.id);
        }
        self.create_reading_list(account, "Inbox")
    }

    pub fn create_reading_list(&self, account: i64, name: &str) -> Result<i64> {
        let position = self.next_position("reading_lists", account)?;
        self.conn.execute(
            "INSERT INTO reading_lists (account_id, name, position, created_at)
             VALUES (?1, ?2, ?3, ?4)",
            params![account, name.trim(), position, now_stamp()],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn rename_reading_list(&self, id: i64, name: &str) -> Result<()> {
        self.conn.execute(
            "UPDATE reading_lists SET name=?1 WHERE id=?2",
            params![name.trim(), id],
        )?;
        Ok(())
    }

    pub fn delete_reading_list(&self, id: i64) -> Result<()> {
        let fallback: Option<i64> = self
            .conn
            .query_row(
                "SELECT id FROM reading_lists WHERE id<>?1 ORDER BY position, id LIMIT 1",
                params![id],
                |r| r.get(0),
            )
            .optional()?;
        match fallback {
            Some(other) => {
                self.conn.execute(
                    "UPDATE reading_items SET list_id=?1 WHERE list_id=?2",
                    params![other, id],
                )?;
            }
            None => {
                self.conn
                    .execute("DELETE FROM reading_items WHERE list_id=?1", params![id])?;
            }
        }
        self.conn
            .execute("DELETE FROM reading_lists WHERE id=?1", params![id])?;
        Ok(())
    }

    pub fn reading_items(&self, account: i64, list: Option<i64>) -> Result<Vec<ReadingItem>> {
        let sql = if list.is_some() {
            "SELECT id, list_id, title, url, note, read, progress, highlights, created_at FROM reading_items
             WHERE account_id=?1 AND list_id=?2 ORDER BY read, created_at DESC, id DESC"
        } else {
            "SELECT id, list_id, title, url, note, read, progress, highlights, created_at FROM reading_items
             WHERE account_id=?1 ORDER BY read, created_at DESC, id DESC"
        };
        let mut stmt = self.conn.prepare(sql)?;
        let collect = |row: &rusqlite::Row| -> rusqlite::Result<ReadingItem> {
            Ok(ReadingItem {
                id: row.get(0)?,
                list_id: row.get(1)?,
                title: row.get(2)?,
                url: row.get(3)?,
                note: row.get(4)?,
                read: row.get::<_, i64>(5)? != 0,
                progress: row.get::<_, i64>(6)?.clamp(0, 100),
                highlights: row.get(7)?,
                created_at: row.get(8)?,
            })
        };
        let mut out = Vec::new();
        match list {
            Some(list) => {
                let rows = stmt.query_map(params![account, list], |r| collect(r))?;
                out.extend(rows.flatten());
            }
            None => {
                let rows = stmt.query_map(params![account], |r| collect(r))?;
                out.extend(rows.flatten());
            }
        }
        Ok(out)
    }

    pub fn add_reading_item(
        &self,
        account: i64,
        list: Option<i64>,
        title: &str,
        url: &str,
        note: &str,
    ) -> Result<i64> {
        let position = self.next_position("reading_items", account)?;
        self.conn.execute(
            "INSERT OR IGNORE INTO reading_items
                (account_id, list_id, title, url, note, read, position, created_at)
             VALUES (?1,?2,?3,?4,?5,0,?6,?7)",
            params![
                account,
                list,
                title.trim(),
                url.trim(),
                note.trim(),
                position,
                now_stamp()
            ],
        )?;
        let id: Option<i64> = self
            .conn
            .query_row(
                "SELECT id FROM reading_items WHERE account_id=?1 AND list_id IS ?2 AND url=?3",
                params![account, list, url.trim()],
                |r| r.get(0),
            )
            .optional()?;
        Ok(id.unwrap_or(0))
    }

    pub fn set_reading_read(&self, id: i64, read: bool) -> Result<()> {
        self.conn.execute(
            "UPDATE reading_items SET read=?1 WHERE id=?2",
            params![if read { 1 } else { 0 }, id],
        )?;
        Ok(())
    }

    pub fn set_reading_progress(&self, id: i64, progress: i64) -> Result<()> {
        let progress = progress.clamp(0, 100);
        self.conn.execute(
            "UPDATE reading_items SET progress=?1, read=CASE WHEN ?1>=100 THEN 1 ELSE read END WHERE id=?2",
            params![progress, id],
        )?;
        Ok(())
    }

    pub fn set_reading_highlights(&self, id: i64, highlights: &str) -> Result<()> {
        self.conn.execute(
            "UPDATE reading_items SET highlights=?1 WHERE id=?2",
            params![highlights, id],
        )?;
        Ok(())
    }

    pub fn delete_reading_item(&self, id: i64) -> Result<()> {
        self.conn
            .execute("DELETE FROM reading_items WHERE id=?1", params![id])?;
        Ok(())
    }

    // ---------------------------------------------------------------- journeys

    pub fn journeys(&self, account: i64) -> Result<Vec<Journey>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, name, note, color, created_at FROM journeys
             WHERE account_id=?1 ORDER BY position, id",
        )?;
        let rows = stmt.query_map(params![account], |r| {
            Ok(Journey {
                id: r.get(0)?,
                name: r.get(1)?,
                note: r.get(2)?,
                color: r.get(3)?,
                created_at: r.get(4)?,
            })
        })?;
        Ok(rows.flatten().collect())
    }

    pub fn create_journey(&self, account: i64, name: &str, note: &str) -> Result<i64> {
        let position = self.next_position("journeys", account)?;
        self.conn.execute(
            "INSERT INTO journeys (account_id, name, note, color, position, created_at)
             VALUES (?1,?2,?3,'accent',?4,?5)",
            params![account, name.trim(), note.trim(), position, now_stamp()],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn delete_journey(&self, id: i64) -> Result<()> {
        self.conn
            .execute("DELETE FROM journeys WHERE id=?1", params![id])?;
        Ok(())
    }

    pub fn journey_entries(&self, account: i64, journey: Option<i64>) -> Result<Vec<JourneyEntry>> {
        let sql = if journey.is_some() {
            "SELECT id, journey_id, title, note, url, happened_on, created_at
             FROM journey_entries WHERE account_id=?1 AND journey_id=?2
             ORDER BY happened_on DESC, id DESC"
        } else {
            "SELECT id, journey_id, title, note, url, happened_on, created_at
             FROM journey_entries WHERE account_id=?1
             ORDER BY happened_on DESC, id DESC"
        };
        let mut stmt = self.conn.prepare(sql)?;
        let collect = |row: &rusqlite::Row| -> rusqlite::Result<JourneyEntry> {
            Ok(JourneyEntry {
                id: row.get(0)?,
                journey_id: row.get(1)?,
                title: row.get(2)?,
                note: row.get(3)?,
                url: row.get(4)?,
                happened_on: row.get(5)?,
                created_at: row.get(6)?,
            })
        };
        let mut out = Vec::new();
        match journey {
            Some(id) => {
                let rows = stmt.query_map(params![account, id], |r| collect(r))?;
                out.extend(rows.flatten());
            }
            None => {
                let rows = stmt.query_map(params![account], |r| collect(r))?;
                out.extend(rows.flatten());
            }
        }
        Ok(out)
    }

    pub fn add_journey_entry(
        &self,
        account: i64,
        journey: i64,
        title: &str,
        note: &str,
        url: &str,
        day: &str,
    ) -> Result<i64> {
        let position = self.next_position("journey_entries", account)?;
        self.conn.execute(
            "INSERT INTO journey_entries
                (account_id, journey_id, title, note, url, happened_on, position, created_at)
             VALUES (?1,?2,?3,?4,?5,?6,?7,?8)",
            params![
                account,
                journey,
                title.trim(),
                note.trim(),
                url.trim(),
                day,
                position,
                now_stamp()
            ],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn delete_journey_entry(&self, id: i64) -> Result<()> {
        self.conn
            .execute("DELETE FROM journey_entries WHERE id=?1", params![id])?;
        Ok(())
    }

    // -------------------------------------------------------------- attachments

    pub fn attachments_dir(&self) -> PathBuf {
        self.path
            .parent()
            .map(|p| p.join("attachments"))
            .unwrap_or_else(|| PathBuf::from("attachments"))
    }

    pub fn add_attachment(
        &self,
        account: i64,
        kind: &str,
        owner: i64,
        day: &str,
        source: &Path,
    ) -> Result<Attachment> {
        let dir = self.attachments_dir();
        std::fs::create_dir_all(&dir)?;
        let name = source
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| "attachment".into());
        let safe: String = name
            .chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_') {
                    c
                } else {
                    '_'
                }
            })
            .collect();
        let stamp = Local::now().timestamp_nanos_opt().unwrap_or(0);
        let file = format!("{stamp}-{safe}");
        let target = dir.join(&file);
        std::fs::copy(source, &target)?;
        let size = std::fs::metadata(&target).map(|m| m.len()).unwrap_or(0);
        self.conn.execute(
            "INSERT INTO attachments
                (account_id, kind, owner_id, day, name, file, size, created_at)
             VALUES (?1,?2,?3,?4,?5,?6,?7,?8)",
            params![account, kind, owner, day, name, file, size as i64, now_stamp()],
        )?;
        Ok(Attachment {
            id: self.conn.last_insert_rowid(),
            kind: kind.into(),
            owner_id: owner,
            day: day.into(),
            name,
            file,
            size,
            created_at: now_stamp(),
        })
    }

    pub fn attachments(
        &self,
        account: i64,
        kind: &str,
        owner: i64,
        day: Option<&str>,
    ) -> Result<Vec<Attachment>> {
        let sql = if day.is_some() {
            "SELECT id, kind, owner_id, day, name, file, size, created_at
             FROM attachments WHERE account_id=?1 AND kind=?2 AND owner_id=?3 AND day=?4
             ORDER BY id"
        } else {
            "SELECT id, kind, owner_id, day, name, file, size, created_at
             FROM attachments WHERE account_id=?1 AND kind=?2 AND owner_id=?3
             ORDER BY id"
        };
        let mut stmt = self.conn.prepare(sql)?;
        let collect = |row: &rusqlite::Row| -> rusqlite::Result<Attachment> {
            Ok(Attachment {
                id: row.get(0)?,
                kind: row.get(1)?,
                owner_id: row.get(2)?,
                day: row.get(3)?,
                name: row.get(4)?,
                file: row.get(5)?,
                size: row.get::<_, i64>(6)? as u64,
                created_at: row.get(7)?,
            })
        };
        let mut out = Vec::new();
        match day {
            Some(day) => {
                let rows = stmt.query_map(params![account, kind, owner, day], |r| collect(r))?;
                out.extend(rows.flatten());
            }
            None => {
                let rows = stmt.query_map(params![account, kind, owner], |r| collect(r))?;
                out.extend(rows.flatten());
            }
        }
        Ok(out)
    }

    pub fn attachment_path(&self, attachment: &Attachment) -> PathBuf {
        self.attachments_dir().join(&attachment.file)
    }

    pub fn delete_attachment(&self, id: i64) -> Result<()> {
        let file: Option<String> = self
            .conn
            .query_row(
                "SELECT file FROM attachments WHERE id=?1",
                params![id],
                |r| r.get(0),
            )
            .optional()?;
        if let Some(file) = file {
            let _ = std::fs::remove_file(self.attachments_dir().join(file));
        }
        self.conn
            .execute("DELETE FROM attachments WHERE id=?1", params![id])?;
        Ok(())
    }

    // -------------------------------------------------------------- pins/bridge

    pub fn set_task_pinned(&self, id: i64, pinned: bool) -> Result<()> {
        self.conn.execute(
            "UPDATE tasks SET pinned=?1, updated_at=?2 WHERE id=?3",
            params![if pinned { 1 } else { 0 }, now_stamp(), id],
        )?;
        Ok(())
    }

    pub fn pinned_first(&self) -> bool {
        self.get_setting("pinned_first")
            .map(|value| value != "0")
            .unwrap_or(true)
    }

    pub fn bridge_token(&self) -> String {
        if let Some(token) = self.get_setting("bridge_token") {
            if !token.is_empty() {
                return token;
            }
        }
        let token = random_salt();
        self.set_setting("bridge_token", &token);
        token
    }

    fn next_position(&self, table: &str, account: i64) -> Result<i64> {
        let sql = format!(
            "SELECT COALESCE(MAX(position),-1)+1 FROM {table} WHERE account_id=?1"
        );
        Ok(self.conn.query_row(&sql, params![account], |r| r.get(0))?)
    }

    fn tone_for_pos(position: i64) -> &'static str {
        const TONES: [&str; 6] = ["clay", "olive", "blue", "plum", "teal", "rose"];
        TONES[(position.rem_euclid(6)) as usize]
    }

    pub fn create_profile(&self, account: i64, name: &str) -> Result<i64> {
        let pos = self.next_position("profiles", account)?;
        self.conn.execute(
            "INSERT INTO profiles (account_id,name,tone,position) VALUES (?1,?2,?3,?4)",
            params![account, name, Self::tone_for_pos(pos), pos],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn create_workspace(&self, account: i64, name: &str, profile: i64) -> Result<i64> {
        let pos = self.next_position("workspaces", account)?;
        self.conn.execute(
            "INSERT INTO workspaces (account_id,profile_id,name,position) VALUES (?1,?2,?3,?4)",
            params![account, profile, name, pos],
        )?;
        let id = self.conn.last_insert_rowid();
        self.conn.execute(
            "INSERT OR IGNORE INTO profile_workspaces (profile_id,workspace_id) VALUES (?1,?2)",
            params![profile, id],
        )?;
        Ok(id)
    }

    pub fn create_project(&self, account: i64, name: &str, workspace: i64) -> Result<i64> {
        let pos = self.next_position("projects", account)?;
        self.conn.execute(
            "INSERT INTO projects (account_id,workspace_id,name,tone,position) VALUES (?1,?2,?3,?4,?5)",
            params![account, workspace, name, Self::tone_for_pos(pos), pos],
        )?;
        let id = self.conn.last_insert_rowid();
        self.conn.execute(
            "INSERT OR IGNORE INTO workspace_projects (workspace_id,project_id) VALUES (?1,?2)",
            params![workspace, id],
        )?;
        Ok(id)
    }

    // ---------------------------------------------------------------- rename

    pub fn rename_profile(&self, id: i64, name: &str) -> Result<()> {
        self.conn
            .execute("UPDATE profiles SET name=?1 WHERE id=?2", params![name, id])?;
        Ok(())
    }

    pub fn rename_workspace(&self, id: i64, name: &str) -> Result<()> {
        self.conn
            .execute("UPDATE workspaces SET name=?1 WHERE id=?2", params![name, id])?;
        Ok(())
    }

    pub fn rename_project(&self, id: i64, name: &str) -> Result<()> {
        self.conn
            .execute("UPDATE projects SET name=?1 WHERE id=?2", params![name, id])?;
        Ok(())
    }

    // ----------------------------------------------------------------- links

    pub fn toggle_workspace_profile(&self, workspace: i64, profile: i64) -> Result<()> {
        let has: i64 = self.conn.query_row(
            "SELECT COUNT(*) FROM profile_workspaces WHERE workspace_id=?1 AND profile_id=?2",
            params![workspace, profile],
            |r| r.get(0),
        )?;
        if has > 0 {
            self.conn.execute(
                "DELETE FROM profile_workspaces WHERE workspace_id=?1 AND profile_id=?2",
                params![workspace, profile],
            )?;
        } else {
            self.conn.execute(
                "INSERT OR IGNORE INTO profile_workspaces (profile_id,workspace_id) VALUES (?1,?2)",
                params![profile, workspace],
            )?;
        }
        self.mirror_workspace_profile(workspace)?;
        Ok(())
    }

    pub fn toggle_project_workspace(&self, project: i64, workspace: i64) -> Result<()> {
        let has: i64 = self.conn.query_row(
            "SELECT COUNT(*) FROM workspace_projects WHERE workspace_id=?1 AND project_id=?2",
            params![workspace, project],
            |r| r.get(0),
        )?;
        if has > 0 {
            self.conn.execute(
                "DELETE FROM workspace_projects WHERE workspace_id=?1 AND project_id=?2",
                params![workspace, project],
            )?;
        } else {
            self.conn.execute(
                "INSERT OR IGNORE INTO workspace_projects (workspace_id,project_id) VALUES (?1,?2)",
                params![workspace, project],
            )?;
        }
        self.mirror_project_workspace(project)?;
        Ok(())
    }

    fn mirror_workspace_profile(&self, workspace: i64) -> Result<()> {
        let first: Option<i64> = self
            .conn
            .query_row(
                "SELECT profile_id FROM profile_workspaces WHERE workspace_id=?1 ORDER BY profile_id LIMIT 1",
                params![workspace],
                |r| r.get(0),
            )
            .optional()?;
        let first = match first {
            Some(id) => Some(id),
            None => {
                // A workspace with no profile still needs a home; give it the
                // account's default one rather than leaving it unreachable.
                let account: i64 = self.conn.query_row(
                    "SELECT account_id FROM workspaces WHERE id=?1",
                    params![workspace],
                    |r| r.get(0),
                )?;
                let fallback = self.default_ids(account)?.0;
                if let Some(profile) = fallback {
                    self.conn.execute(
                        "INSERT OR IGNORE INTO profile_workspaces (profile_id,workspace_id) VALUES (?1,?2)",
                        params![profile, workspace],
                    )?;
                }
                fallback
            }
        };
        self.conn.execute(
            "UPDATE workspaces SET profile_id=?1 WHERE id=?2",
            params![first, workspace],
        )?;
        Ok(())
    }

    fn mirror_project_workspace(&self, project: i64) -> Result<()> {
        let first: Option<i64> = self
            .conn
            .query_row(
                "SELECT workspace_id FROM workspace_projects WHERE project_id=?1 ORDER BY workspace_id LIMIT 1",
                params![project],
                |r| r.get(0),
            )
            .optional()?;
        let first = match first {
            Some(id) => Some(id),
            None => {
                let account: i64 = self.conn.query_row(
                    "SELECT account_id FROM projects WHERE id=?1",
                    params![project],
                    |r| r.get(0),
                )?;
                let fallback = self.default_ids(account)?.1;
                if let Some(workspace) = fallback {
                    self.conn.execute(
                        "INSERT OR IGNORE INTO workspace_projects (workspace_id,project_id) VALUES (?1,?2)",
                        params![workspace, project],
                    )?;
                }
                fallback
            }
        };
        self.conn.execute(
            "UPDATE projects SET workspace_id=?1 WHERE id=?2",
            params![first, project],
        )?;
        Ok(())
    }

    pub fn set_status(&self, id: i64, status: Status) -> Result<()> {
        let now = now_stamp();
        let done_at: Option<String> = if status.is_done() { Some(now.clone()) } else { None };
        self.conn.execute(
            "UPDATE tasks SET status=?1, updated_at=?2, done_at=?3 WHERE id=?4",
            params![status.key(), now, done_at, id],
        )?;
        Ok(())
    }

    pub fn set_priority(&self, id: i64, priority: TaskPriority) -> Result<()> {
        self.conn.execute(
            "UPDATE tasks SET priority=?1, updated_at=?2 WHERE id=?3",
            params![priority.key(), now_stamp(), id],
        )?;
        Ok(())
    }

    /// Save everything the task editor owns: title, description, markdown notes,
    /// status, priority and the project membership set.
    pub fn update_task_details(
        &self,
        id: i64,
        title: &str,
        description: &str,
        notes: &str,
        status: Status,
        priority: TaskPriority,
    ) -> Result<()> {
        let now = now_stamp();
        let done_at: Option<String> = if status.is_done() { Some(now.clone()) } else { None };
        self.conn.execute(
            "UPDATE tasks
             SET title=?1, description=?2, note=?3, status=?4, priority=?5,
                 updated_at=?6, done_at=?7
             WHERE id=?8",
            params![
                title.trim(),
                description,
                notes,
                status.key(),
                priority.key(),
                now,
                done_at,
                id
            ],
        )?;
        Ok(())
    }

    /// Replace a task's whole tag set, creating any tag names that are new.
    pub fn set_task_tags(&self, task: i64, tags: &[String]) -> Result<()> {
        self.conn
            .execute("DELETE FROM task_tags WHERE task_id=?1", params![task])?;
        for tag in tags {
            let clean = tag.trim().trim_start_matches('#').to_lowercase();
            if clean.is_empty() {
                continue;
            }
            self.conn.execute(
                "INSERT OR IGNORE INTO tags (name) VALUES (?1)",
                params![clean],
            )?;
            let tag_id: i64 = self.conn.query_row(
                "SELECT id FROM tags WHERE name=?1",
                params![clean],
                |r| r.get(0),
            )?;
            self.conn.execute(
                "INSERT OR IGNORE INTO task_tags (task_id,tag_id) VALUES (?1,?2)",
                params![task, tag_id],
            )?;
        }
        Ok(())
    }

    // ----------------------------------------------------------------- board

    /// Columns are statuses. First load seeds the four flow columns for the account.
    pub fn load_board_columns(&self, account: i64) -> Result<Vec<Status>> {
        // Every status deserves a column. On first load (and after the v0.2
        // upgrade) fill in any statuses the account was missing; removals made
        // afterwards are respected.
        let flag = format!("board_all_v2_{account}");
        if self.get_setting(&flag).as_deref() != Some("1") {
            for (i, status) in Status::all_with_custom().iter().enumerate() {
                self.conn.execute(
                    "INSERT OR IGNORE INTO board_columns (account_id,status,position) VALUES (?1,?2,?3)",
                    params![account, status.key(), i as i64],
                )?;
                self.conn.execute(
                    "UPDATE board_columns SET position=?3 WHERE account_id=?1 AND status=?2",
                    params![account, status.key(), i as i64],
                )?;
            }
            self.set_setting(&flag, "1");
        }

        let mut stmt = self.conn.prepare(
            "SELECT status FROM board_columns WHERE account_id=?1 ORDER BY position, rowid",
        )?;
        let rows = stmt.query_map(params![account], |r| r.get::<_, String>(0))?;
        let columns: Vec<Status> = rows.flatten().map(|s| Status::from_key(&s)).collect();
        Ok(columns)
    }

    pub fn add_board_column(&self, account: i64, status: Status) -> Result<()> {
        let pos: i64 = self.conn.query_row(
            "SELECT COALESCE(MAX(position),-1)+1 FROM board_columns WHERE account_id=?1",
            params![account],
            |r| r.get(0),
        )?;
        self.conn.execute(
            "INSERT OR IGNORE INTO board_columns (account_id,status,position) VALUES (?1,?2,?3)",
            params![account, status.key(), pos],
        )?;
        Ok(())
    }

    pub fn remove_board_column(&self, account: i64, status: Status) -> Result<()> {
        self.conn.execute(
            "DELETE FROM board_columns WHERE account_id=?1 AND status=?2",
            params![account, status.key()],
        )?;
        Ok(())
    }

    // --------------------------------------------------------- notifications

    pub fn load_notifications(&self, account: i64) -> Result<Vec<NotificationItem>> {
        let mut stmt = self.conn.prepare(
            "SELECT id,kind,text,at,read FROM notifications
             WHERE account_id=?1 ORDER BY id DESC LIMIT 300",
        )?;
        let rows = stmt.query_map(params![account], |r| {
            Ok(NotificationItem {
                id: r.get(0)?,
                kind: r.get(1)?,
                text: r.get(2)?,
                at: r.get(3)?,
                read: r.get::<_, i64>(4)? != 0,
            })
        })?;
        Ok(rows.flatten().collect())
    }

    pub fn add_notification(
        &self,
        account: i64,
        kind: &str,
        text: &str,
        at: &str,
    ) -> Result<i64> {
        self.conn.execute(
            "INSERT INTO notifications (account_id,kind,text,at,read) VALUES (?1,?2,?3,?4,0)",
            params![account, kind, text, at],
        )?;
        let id = self.conn.last_insert_rowid();
        self.conn.execute(
            "DELETE FROM notifications
             WHERE account_id=?1 AND id NOT IN (
                 SELECT id FROM notifications WHERE account_id=?1 ORDER BY id DESC LIMIT 300
             )",
            params![account],
        )?;
        Ok(id)
    }

    pub fn mark_notifications_read(&self, account: i64) -> Result<()> {
        self.conn.execute(
            "UPDATE notifications SET read=1 WHERE account_id=?1 AND read=0",
            params![account],
        )?;
        Ok(())
    }

    pub fn clear_notifications(&self, account: i64) -> Result<()> {
        self.conn.execute(
            "DELETE FROM notifications WHERE account_id=?1",
            params![account],
        )?;
        Ok(())
    }

    // --------------------------------------------------------- custom statuses

    pub fn load_custom_statuses(&self, account: i64) -> Result<Vec<CustomStatusDef>> {
        let mut stmt = self.conn.prepare(
            "SELECT id,name,glyph,icon,tone,group_key,settled,position
             FROM custom_statuses WHERE account_id=?1 ORDER BY position, id",
        )?;
        let rows = stmt.query_map(params![account], |r| {
            let group_key: String = r.get(5)?;
            Ok(CustomStatusDef {
                id: r.get(0)?,
                name: r.get(1)?,
                glyph: r.get(2)?,
                icon: r.get(3)?,
                tone: r.get(4)?,
                group: CustomStatusDef::parse_group(&group_key),
                settled: r.get::<_, i64>(6)? != 0,
                position: r.get(7)?,
            })
        })?;
        Ok(rows.flatten().collect())
    }

    pub fn create_custom_status(
        &self,
        account: i64,
        name: &str,
        glyph: &str,
        icon: &str,
        tone: &str,
        group_key: &str,
        settled: bool,
    ) -> Result<i64> {
        let position: i64 = self.conn.query_row(
            "SELECT COALESCE(MAX(position),-1)+1 FROM custom_statuses WHERE account_id=?1",
            params![account],
            |r| r.get(0),
        )?;
        self.conn.execute(
            "INSERT INTO custom_statuses (account_id,name,glyph,icon,tone,group_key,settled,position,created_at)
             VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9)",
            params![
                account,
                name,
                glyph,
                icon,
                tone,
                group_key,
                if settled { 1i64 } else { 0i64 },
                position,
                now_stamp()
            ],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    #[allow(clippy::too_many_arguments)]
    pub fn update_custom_status(
        &self,
        account: i64,
        id: i64,
        name: &str,
        glyph: &str,
        icon: &str,
        tone: &str,
        group_key: &str,
        settled: bool,
    ) -> Result<()> {
        self.conn.execute(
            "UPDATE custom_statuses
             SET name=?3, glyph=?4, icon=?5, tone=?6, group_key=?7, settled=?8
             WHERE account_id=?1 AND id=?2",
            params![
                account,
                id,
                name,
                glyph,
                icon,
                tone,
                group_key,
                if settled { 1i64 } else { 0i64 }
            ],
        )?;
        Ok(())
    }

    pub fn delete_custom_status(&self, account: i64, id: i64) -> Result<()> {
        let key = format!("custom-{id}");
        self.conn.execute(
            "UPDATE tasks SET status='todo', done_at=NULL WHERE account_id=?1 AND status=?2",
            params![account, key],
        )?;
        self.conn.execute(
            "DELETE FROM board_columns WHERE account_id=?1 AND status=?2",
            params![account, key],
        )?;
        self.conn.execute(
            "DELETE FROM custom_statuses WHERE account_id=?1 AND id=?2",
            params![account, id],
        )?;
        Ok(())
    }

    // ------------------------------------------------------------------ time

    pub fn load_time(&self, account: i64) -> Result<Vec<TimeEntry>> {
        let mut stmt = self.conn.prepare(
            "SELECT id,task_id,project_id,started_at,ended_at,seconds
             FROM task_time WHERE account_id=?1 ORDER BY started_at, id",
        )?;
        let rows = stmt.query_map(params![account], |r| {
            Ok(TimeEntry {
                id: r.get(0)?,
                task_id: r.get(1)?,
                project_id: r.get(2)?,
                started_at: r.get(3)?,
                ended_at: r.get(4)?,
                seconds: r.get(5)?,
            })
        })?;
        Ok(rows.flatten().collect())
    }

    /// Close whatever timer is running for this account, crediting the elapsed span.
    pub fn stop_running_time(&self, account: i64) -> Result<()> {
        let running: Option<(i64, String)> = self
            .conn
            .query_row(
                "SELECT id, started_at FROM task_time
                 WHERE account_id=?1 AND ended_at IS NULL
                 ORDER BY started_at DESC LIMIT 1",
                params![account],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()?;
        if let Some((id, started)) = running {
            let secs = elapsed_seconds(&started);
            self.conn.execute(
                "UPDATE task_time SET ended_at=?1, seconds=?2 WHERE id=?3",
                params![now_stamp(), secs, id],
            )?;
        }
        Ok(())
    }

    pub fn start_time_entry(
        &self,
        account: i64,
        task: Option<i64>,
        project: Option<i64>,
    ) -> Result<()> {
        self.stop_running_time(account)?;
        self.conn.execute(
            "INSERT INTO task_time (account_id,task_id,project_id,started_at,ended_at,seconds,note)
             VALUES (?1,?2,?3,?4,NULL,0,'')",
            params![account, task, project, now_stamp()],
        )?;
        Ok(())
    }

    pub fn insert_manual_time(
        &self,
        account: i64,
        task: Option<i64>,
        project: Option<i64>,
        seconds: i64,
    ) -> Result<()> {
        let now = now_stamp();
        self.conn.execute(
            "INSERT INTO task_time (account_id,task_id,project_id,started_at,ended_at,seconds,note)
             VALUES (?1,?2,?3,?4,?4,?5,'')",
            params![account, task, project, now, seconds.max(0)],
        )?;
        Ok(())
    }

    // ----------------------------------------------------------------- trash

    fn default_ids(&self, account: i64) -> Result<(Option<i64>, Option<i64>, Option<i64>)> {
        let profile: Option<i64> = self
            .conn
            .query_row(
                "SELECT id FROM profiles WHERE account_id=?1 AND is_default=1 ORDER BY position,id LIMIT 1",
                params![account],
                |r| r.get(0),
            )
            .optional()?;
        let profile = profile.or_else(|| {
            self.conn
                .query_row(
                    "SELECT id FROM profiles WHERE account_id=?1 ORDER BY position,id LIMIT 1",
                    params![account],
                    |r| r.get(0),
                )
                .optional()
                .ok()
                .flatten()
        });
        let workspace: Option<i64> = self
            .conn
            .query_row(
                "SELECT id FROM workspaces WHERE account_id=?1 AND is_default=1 ORDER BY position,id LIMIT 1",
                params![account],
                |r| r.get(0),
            )
            .optional()?;
        let project: Option<i64> = self
            .conn
            .query_row(
                "SELECT id FROM projects WHERE account_id=?1 AND is_default=1 ORDER BY position,id LIMIT 1",
                params![account],
                |r| r.get(0),
            )
            .optional()?;
        Ok((profile, workspace, project))
    }

    fn push_trash(
        &self,
        account: i64,
        kind: &str,
        entity_id: i64,
        label: &str,
        detail: &str,
        snapshot: &str,
    ) -> Result<()> {
        self.conn.execute(
            "INSERT INTO trash (account_id,kind,entity_id,label,detail,snapshot,deleted_at)
             VALUES (?1,?2,?3,?4,?5,?6,?7)",
            params![account, kind, entity_id, label, detail, snapshot, now_stamp()],
        )?;
        Ok(())
    }

    /// Deleting a task takes its whole subtree with it, but into the trash, so
    /// restoring puts every nested row back exactly where it was.
    pub fn trash_task(&mut self, account: i64, id: i64) -> Result<String> {
        let title: String = self
            .conn
            .query_row("SELECT title FROM tasks WHERE id=?1", params![id], |r| r.get(0))?;

        let mut nodes: Vec<TaskNode> = Vec::new();
        let mut stack = vec![id];
        while let Some(current) = stack.pop() {
            let node = self.task_node(current)?;
            for child in self.child_ids(current)? {
                stack.push(child);
            }
            nodes.push(node);
        }
        let nested = nodes.len().saturating_sub(1);

        let snapshot = serde_json::to_string(&nodes)?;
        let detail = if nested > 0 {
            format!("{nested} nested")
        } else {
            String::new()
        };
        self.push_trash(account, "task", id, &title, &detail, &snapshot)?;
        for node in &nodes {
            self.conn.execute(
                "DELETE FROM reminders WHERE kind='task' AND owner_id=?1",
                params![node.id],
            )?;
        }
        self.conn
            .execute("DELETE FROM tasks WHERE id=?1", params![id])?;
        Ok(title)
    }

    fn child_ids(&self, id: i64) -> Result<Vec<i64>> {
        let mut stmt = self
            .conn
            .prepare("SELECT id FROM tasks WHERE parent_id=?1 ORDER BY position,id")?;
        let rows = stmt.query_map(params![id], |r| r.get::<_, i64>(0))?;
        Ok(rows.flatten().collect())
    }

    fn task_node(&self, id: i64) -> Result<TaskNode> {
        let mut node = self.conn.query_row(
            "SELECT id,parent_id,title,description,status,priority,area,tag,time_label,note,position,
                    created_at,updated_at,done_at,due_date,start_date,snooze_until
             FROM tasks WHERE id=?1",
            params![id],
            |r| {
                Ok(TaskNode {
                    id: r.get(0)?,
                    parent_id: r.get(1)?,
                    title: r.get(2)?,
                    description: r.get(3)?,
                    status: r.get(4)?,
                    priority: r.get(5)?,
                    area: r.get(6)?,
                    tag: r.get(7)?,
                    time_label: r.get(8)?,
                    note: r.get(9)?,
                    position: r.get(10)?,
                    created_at: r.get(11)?,
                    updated_at: r.get(12)?,
                    done_at: r.get(13)?,
                    due_date: r.get(14)?,
                    start_date: r.get(15)?,
                    snooze_until: r.get(16)?,
                    project_ids: Vec::new(),
                    tags: Vec::new(),
                })
            },
        )?;
        {
            let mut stmt = self
                .conn
                .prepare("SELECT project_id FROM task_projects WHERE task_id=?1")?;
            let rows = stmt.query_map(params![id], |r| r.get::<_, i64>(0))?;
            node.project_ids = rows.flatten().collect();
        }
        {
            let mut stmt = self.conn.prepare(
                "SELECT t.name FROM task_tags tt JOIN tags t ON t.id=tt.tag_id WHERE tt.task_id=?1",
            )?;
            let rows = stmt.query_map(params![id], |r| r.get::<_, String>(0))?;
            node.tags = rows.flatten().collect();
        }
        Ok(node)
    }

    /// Deleting a project re-homes the tasks that would otherwise be orphaned
    /// to the account's default project, then the project itself rests in trash.
    pub fn trash_project(&mut self, account: i64, id: i64) -> Result<String> {
        let (name, tone, position, is_default): (String, String, i64, i64) =
            self.conn.query_row(
                "SELECT name,tone,position,is_default FROM projects WHERE id=?1",
                params![id],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
            )?;
        if is_default != 0 {
            anyhow::bail!("The default project cannot be removed");
        }
        let (_, _, default_project) = self.default_ids(account)?;
        let workspace_ids = self.link_ids("workspace_projects", "workspace_id", "project_id", id)?;

        // Tasks whose only home is this project get re-homed to the default
        // project; remember them so undelete can put them back.
        let moved_task_ids: Vec<i64> = {
            let mut stmt = self.conn.prepare(
                "SELECT tp.task_id FROM task_projects tp
                 WHERE tp.project_id = ?1 AND NOT EXISTS (
                     SELECT 1 FROM task_projects o
                     WHERE o.task_id = tp.task_id AND o.project_id <> ?1
                 )",
            )?;
            let rows = stmt.query_map(params![id], |r| r.get::<_, i64>(0))?;
            rows.flatten().collect()
        };

        if let Some(default) = default_project.filter(|d| *d != id) {
            self.conn.execute(
                "INSERT OR IGNORE INTO task_projects (task_id, project_id)
                 SELECT tp.task_id, ?2 FROM task_projects tp
                 WHERE tp.project_id = ?1 AND NOT EXISTS (
                     SELECT 1 FROM task_projects o
                     WHERE o.task_id = tp.task_id AND o.project_id <> ?1
                 )",
                params![id, default],
            )?;
        }

        let snapshot = serde_json::to_string(&ProjectSnap {
            name: name.clone(),
            tone,
            position,
            workspace_ids,
            moved_task_ids,
        })?;
        self.conn
            .execute("DELETE FROM workspace_projects WHERE project_id=?1", params![id])?;
        self.conn
            .execute("UPDATE tasks SET project_id=NULL WHERE project_id=?1", params![id])?;
        self.conn
            .execute("DELETE FROM projects WHERE id=?1", params![id])?;
        self.push_trash(account, "project", id, &name, "tasks moved to the default project", &snapshot)?;
        Ok(name)
    }

    pub fn trash_workspace(&mut self, account: i64, id: i64) -> Result<String> {
        let (name, position, is_default): (String, i64, i64) = self.conn.query_row(
            "SELECT name,position,is_default FROM workspaces WHERE id=?1",
            params![id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )?;
        if is_default != 0 {
            anyhow::bail!("The default workspace cannot be removed");
        }
        let (_, default_workspace, _) = self.default_ids(account)?;
        let profile_ids = self.link_ids("profile_workspaces", "profile_id", "workspace_id", id)?;
        let project_ids = self.link_ids("workspace_projects", "project_id", "workspace_id", id)?;
        let moved_ids: Vec<i64> = {
            let mut stmt = self.conn.prepare(
                "SELECT wp.project_id FROM workspace_projects wp
                 WHERE wp.workspace_id = ?1 AND NOT EXISTS (
                     SELECT 1 FROM workspace_projects o
                     WHERE o.project_id = wp.project_id AND o.workspace_id <> ?1
                 )",
            )?;
            let rows = stmt.query_map(params![id], |r| r.get::<_, i64>(0))?;
            rows.flatten().collect()
        };

        if let Some(default) = default_workspace.filter(|d| *d != id) {
            self.conn.execute(
                "INSERT OR IGNORE INTO workspace_projects (workspace_id, project_id)
                 SELECT wp.project_id, ?2 FROM workspace_projects wp
                 WHERE wp.workspace_id = ?1 AND NOT EXISTS (
                     SELECT 1 FROM workspace_projects o
                     WHERE o.project_id = wp.project_id AND o.workspace_id <> ?1
                 )",
                params![id, default],
            )?;
        }

        let snapshot = serde_json::to_string(&WorkspaceSnap {
            name: name.clone(),
            position,
            profile_ids,
            project_ids,
            moved_ids,
        })?;
        self.conn.execute(
            "DELETE FROM profile_workspaces WHERE workspace_id=?1",
            params![id],
        )?;
        self.conn.execute(
            "DELETE FROM workspace_projects WHERE workspace_id=?1",
            params![id],
        )?;
        self.conn
            .execute("DELETE FROM workspaces WHERE id=?1", params![id])?;
        self.push_trash(account, "workspace", id, &name, "projects moved to the default workspace", &snapshot)?;
        Ok(name)
    }

    pub fn trash_profile(&mut self, account: i64, id: i64) -> Result<String> {
        let (name, tone, position, is_default): (String, String, i64, i64) =
            self.conn.query_row(
                "SELECT name,tone,position,is_default FROM profiles WHERE id=?1",
                params![id],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
            )?;
        if is_default != 0 {
            anyhow::bail!("The default profile cannot be removed");
        }
        let (default_profile, _, _) = self.default_ids(account)?;
        let workspace_ids = self.link_ids("profile_workspaces", "workspace_id", "profile_id", id)?;
        let moved_ids: Vec<i64> = {
            let mut stmt = self.conn.prepare(
                "SELECT pw.workspace_id FROM profile_workspaces pw
                 WHERE pw.profile_id = ?1 AND NOT EXISTS (
                     SELECT 1 FROM profile_workspaces o
                     WHERE o.workspace_id = pw.workspace_id AND o.profile_id <> ?1
                 )",
            )?;
            let rows = stmt.query_map(params![id], |r| r.get::<_, i64>(0))?;
            rows.flatten().collect()
        };

        if let Some(default) = default_profile.filter(|d| *d != id) {
            self.conn.execute(
                "INSERT OR IGNORE INTO profile_workspaces (profile_id, workspace_id)
                 SELECT pw.workspace_id, ?2 FROM profile_workspaces pw
                 WHERE pw.profile_id = ?1 AND NOT EXISTS (
                     SELECT 1 FROM profile_workspaces o
                     WHERE o.workspace_id = pw.workspace_id AND o.profile_id <> ?1
                 )",
                params![id, default],
            )?;
        }

        let snapshot = serde_json::to_string(&ProfileSnap {
            name: name.clone(),
            tone,
            position,
            workspace_ids,
            moved_ids,
        })?;
        self.conn
            .execute("DELETE FROM profile_workspaces WHERE profile_id=?1", params![id])?;
        self.conn
            .execute("DELETE FROM profiles WHERE id=?1", params![id])?;
        self.push_trash(account, "profile", id, &name, "workspaces moved to the default profile", &snapshot)?;
        Ok(name)
    }

    fn id_exists(&self, table: &str, id: i64) -> Result<bool> {
        let sql = format!("SELECT 1 FROM {table} WHERE id=?1");
        let found: Option<i64> = self
            .conn
            .query_row(&sql, params![id], |r| r.get(0))
            .optional()?;
        Ok(found.is_some())
    }

    fn link_ids(&self, table: &str, column: &str, filter: &str, id: i64) -> Result<Vec<i64>> {
        let sql = format!("SELECT {column} FROM {table} WHERE {filter}=?1");
        let mut stmt = self.conn.prepare(&sql)?;
        let rows = stmt.query_map(params![id], |r| r.get::<_, i64>(0))?;
        Ok(rows.flatten().collect())
    }

    pub fn load_trash(&self, account: i64) -> Result<Vec<TrashItem>> {
        let mut stmt = self.conn.prepare(
            "SELECT id,kind,entity_id,label,detail,snapshot,deleted_at FROM trash
             WHERE account_id=?1 ORDER BY id DESC",
        )?;
        let rows = stmt.query_map(params![account], |r| {
            Ok(TrashItem {
                id: r.get(0)?,
                kind: TrashKind::from_key(&r.get::<_, String>(1)?),
                entity_id: r.get(2)?,
                label: r.get(3)?,
                detail: r.get(4)?,
                snapshot: r.get(5)?,
                deleted_at: r.get(6)?,
            })
        })?;
        Ok(rows.flatten().collect())
    }

    pub fn restore_trash(&mut self, account: i64, trash_id: i64) -> Result<String> {
        let (kind, label, snapshot): (String, String, String) = self.conn.query_row(
            "SELECT kind,label,snapshot FROM trash WHERE id=?1 AND account_id=?2",
            params![trash_id, account],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )?;

        match kind.as_str() {
            "profile" => {
                let snap: ProfileSnap = serde_json::from_str(&snapshot)?;
                let id = self.free_profile_id()?;
                self.conn.execute(
                    "INSERT INTO profiles (id,account_id,name,tone,position,is_default)
                     VALUES (?1,?2,?3,?4,?5,0)",
                    params![id, account, snap.name, snap.tone, snap.position],
                )?;
                for workspace in snap.workspace_ids {
                    if self.id_exists("workspaces", workspace)? {
                        self.conn.execute(
                            "INSERT OR IGNORE INTO profile_workspaces (profile_id,workspace_id) VALUES (?1,?2)",
                            params![id, workspace],
                        )?;
                    }
                }
                if let Some(default) = self.default_ids(account)?.0 {
                    for workspace in &snap.moved_ids {
                        if self.id_exists("workspaces", *workspace)? {
                            self.conn.execute(
                                "DELETE FROM profile_workspaces WHERE workspace_id=?1 AND profile_id=?2",
                                params![workspace, default],
                            )?;
                            self.conn.execute(
                                "INSERT OR IGNORE INTO profile_workspaces (profile_id,workspace_id) VALUES (?1,?2)",
                                params![id, workspace],
                            )?;
                        }
                    }
                }
            }
            "workspace" => {
                let snap: WorkspaceSnap = serde_json::from_str(&snapshot)?;
                let id = self.free_workspace_id()?;
                let mut profile_ids: Vec<i64> = Vec::new();
                for profile in snap.profile_ids {
                    if self.id_exists("profiles", profile)? {
                        profile_ids.push(profile);
                    }
                }
                if profile_ids.is_empty() {
                    if let Some(default) = self.default_ids(account)?.0 {
                        profile_ids.push(default);
                    }
                }
                let Some(mirror) = profile_ids.first().copied().or(self.default_ids(account)?.0)
                else {
                    anyhow::bail!("No profile is available to hold this workspace");
                };
                self.conn.execute(
                    "INSERT INTO workspaces (id,account_id,profile_id,name,position,is_default)
                     VALUES (?1,?2,?3,?4,?5,0)",
                    params![id, account, mirror, snap.name, snap.position],
                )?;
                for profile in profile_ids {
                    self.conn.execute(
                        "INSERT OR IGNORE INTO profile_workspaces (profile_id,workspace_id) VALUES (?1,?2)",
                        params![profile, id],
                    )?;
                }
                for project in snap.project_ids {
                    if self.id_exists("projects", project)? {
                        self.conn.execute(
                            "INSERT OR IGNORE INTO workspace_projects (workspace_id,project_id) VALUES (?1,?2)",
                            params![id, project],
                        )?;
                    }
                }
                if let Some(default) = self.default_ids(account)?.1 {
                    for project in &snap.moved_ids {
                        if self.id_exists("projects", *project)? {
                            self.conn.execute(
                                "DELETE FROM workspace_projects WHERE project_id=?1 AND workspace_id=?2",
                                params![project, default],
                            )?;
                            self.conn.execute(
                                "INSERT OR IGNORE INTO workspace_projects (workspace_id,project_id) VALUES (?1,?2)",
                                params![id, project],
                            )?;
                        }
                    }
                }
                self.mirror_workspace_profile(id)?;
            }
            "project" => {
                let snap: ProjectSnap = serde_json::from_str(&snapshot)?;
                let id = self.free_project_id()?;
                let mut workspace_ids: Vec<i64> = Vec::new();
                for workspace in snap.workspace_ids {
                    if self.id_exists("workspaces", workspace)? {
                        workspace_ids.push(workspace);
                    }
                }
                if workspace_ids.is_empty() {
                    if let Some(default) = self.default_ids(account)?.1 {
                        workspace_ids.push(default);
                    }
                }
                let Some(mirror) = workspace_ids
                    .first()
                    .copied()
                    .or(self.default_ids(account)?.1)
                else {
                    anyhow::bail!("No workspace is available to hold this project");
                };
                self.conn.execute(
                    "INSERT INTO projects (id,account_id,workspace_id,name,tone,position,is_default)
                     VALUES (?1,?2,?3,?4,?5,?6,0)",
                    params![id, account, mirror, snap.name, snap.tone, snap.position],
                )?;
                for workspace in workspace_ids {
                    self.conn.execute(
                        "INSERT OR IGNORE INTO workspace_projects (workspace_id,project_id) VALUES (?1,?2)",
                        params![workspace, id],
                    )?;
                }
                if let Some(default) = self.default_ids(account)?.2 {
                    for task in &snap.moved_task_ids {
                        if self.id_exists("tasks", *task)? {
                            self.conn.execute(
                                "DELETE FROM task_projects WHERE task_id=?1 AND project_id=?2",
                                params![task, default],
                            )?;
                            self.conn.execute(
                                "INSERT OR IGNORE INTO task_projects (task_id,project_id) VALUES (?1,?2)",
                                params![task, id],
                            )?;
                        }
                    }
                }
                self.mirror_project_workspace(id)?;
            }
            "task" => {
                let nodes: Vec<TaskNode> = serde_json::from_str(&snapshot)?;
                let mut remap: std::collections::HashMap<i64, i64> = std::collections::HashMap::new();
                let (_, _, default_project) = self.default_ids(account)?;
                for node in &nodes {
                    let parent = node.parent_id.and_then(|p| remap.get(&p).copied());
                    let id = if self.task_id_free(node.id)? {
                        node.id
                    } else {
                        self.conn
                            .query_row(
                                "SELECT COALESCE(MAX(id),0)+1 FROM tasks",
                                [],
                                |r| r.get::<_, i64>(0),
                            )?
                    };
                    remap.insert(node.id, id);
                    self.conn.execute(
                        "INSERT INTO tasks (id,account_id,parent_id,project_id,title,description,status,priority,
                                            area,tag,time_label,note,position,created_at,updated_at,done_at,due_date,start_date,snooze_until)
                         VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16,?17,?18,?19)",
                        params![
                            id,
                            account,
                            parent,
                            node.project_ids.first().copied().or(default_project),
                            node.title,
                            node.description,
                            node.status,
                            node.priority,
                            node.area,
                            node.tag,
                            node.time_label,
                            node.note,
                            node.position,
                            node.created_at,
                            node.updated_at,
                            node.done_at,
                            node.due_date,
                            node.start_date,
                            node.snooze_until
                        ],
                    )?;
                    let projects = if node.project_ids.is_empty() {
                        default_project.into_iter().collect::<Vec<_>>()
                    } else {
                        node.project_ids.clone()
                    };
                    for project in projects {
                        self.conn.execute(
                            "INSERT OR IGNORE INTO task_projects (task_id,project_id) VALUES (?1,?2)",
                            params![id, project],
                        )?;
                    }
                    for tag in &node.tags {
                        self.conn.execute(
                            "INSERT OR IGNORE INTO tags (name) VALUES (?1)",
                            params![tag],
                        )?;
                        let tag_id: i64 = self.conn.query_row(
                            "SELECT id FROM tags WHERE name=?1",
                            params![tag],
                            |r| r.get(0),
                        )?;
                        self.conn.execute(
                            "INSERT OR IGNORE INTO task_tags (task_id,tag_id) VALUES (?1,?2)",
                            params![id, tag_id],
                        )?;
                    }
                }
            }
            _ => {}
        }

        self.conn
            .execute("DELETE FROM trash WHERE id=?1", params![trash_id])?;
        Ok(label)
    }

    fn task_id_free(&self, id: i64) -> Result<bool> {
        let count: i64 = self.conn.query_row(
            "SELECT COUNT(*) FROM tasks WHERE id=?1",
            params![id],
            |r| r.get(0),
        )?;
        Ok(count == 0)
    }

    fn free_profile_id(&self) -> Result<i64> {
        Ok(self
            .conn
            .query_row("SELECT COALESCE(MAX(id),0)+1 FROM profiles", [], |r| r.get::<_, i64>(0))?)
    }

    fn free_workspace_id(&self) -> Result<i64> {
        Ok(self
            .conn
            .query_row("SELECT COALESCE(MAX(id),0)+1 FROM workspaces", [], |r| r.get::<_, i64>(0))?)
    }

    fn free_project_id(&self) -> Result<i64> {
        Ok(self
            .conn
            .query_row("SELECT COALESCE(MAX(id),0)+1 FROM projects", [], |r| r.get::<_, i64>(0))?)
    }

    pub fn purge_trash(&self, account: i64, trash_id: i64) -> Result<()> {
        self.conn.execute(
            "DELETE FROM trash WHERE id=?1 AND account_id=?2",
            params![trash_id, account],
        )?;
        Ok(())
    }

    pub fn empty_trash(&self, account: i64) -> Result<()> {
        self.conn.execute(
            "DELETE FROM trash WHERE account_id=?1",
            params![account],
        )?;
        Ok(())
    }

    // --------------------------------------------------------------- accounts

    pub fn load_accounts(&self) -> Result<Vec<Account>> {
        let mut stmt = self
            .conn
            .prepare("SELECT id,name,email FROM accounts ORDER BY created_at,id")?;
        let rows = stmt.query_map([], |r| {
            Ok(Account {
                id: r.get(0)?,
                name: r.get(1)?,
                email: r.get(2)?,
            })
        })?;
        Ok(rows.flatten().collect())
    }

    pub fn account_by_id(&self, id: i64) -> Result<Option<Account>> {
        Ok(self
            .conn
            .query_row(
                "SELECT id,name,email FROM accounts WHERE id=?1",
                params![id],
                |r| {
                    Ok(Account {
                        id: r.get(0)?,
                        name: r.get(1)?,
                        email: r.get(2)?,
                    })
                },
            )
            .optional()?)
    }

    pub fn update_account(&self, id: i64, name: &str, email: &str) -> Result<()> {
        let taken: i64 = self.conn.query_row(
            "SELECT COUNT(*) FROM accounts WHERE email=?1 COLLATE NOCASE AND id<>?2",
            params![email.trim(), id],
            |r| r.get(0),
        )?;
        if taken > 0 {
            anyhow::bail!("That email already belongs to another ledger");
        }
        self.conn.execute(
            "UPDATE accounts SET name=?1, email=?2 WHERE id=?3",
            params![name.trim(), email.trim(), id],
        )?;
        Ok(())
    }

    pub fn change_password(&self, id: i64, current: &str, new: &str) -> Result<bool> {
        let row: Option<(String, String)> = self
            .conn
            .query_row(
                "SELECT pass_hash, salt FROM accounts WHERE id=?1",
                params![id],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()?;
        let Some((hash, salt)) = row else {
            return Ok(false);
        };
        if hash_password(current, &salt) != hash {
            return Ok(false);
        }
        let salt = random_salt();
        self.conn.execute(
            "UPDATE accounts SET pass_hash=?1, salt=?2 WHERE id=?3",
            params![hash_password(new, &salt), salt, id],
        )?;
        Ok(true)
    }

    pub fn account_joined(&self, id: i64) -> Option<String> {
        self.conn
            .query_row(
                "SELECT created_at FROM accounts WHERE id=?1",
                params![id],
                |r| r.get::<_, String>(0),
            )
            .optional()
            .ok()
            .flatten()
    }

    pub fn db_size(&self) -> u64 {
        std::fs::metadata(&self.path).map(|m| m.len()).unwrap_or(0)
    }

    pub fn avatars_dir(&self) -> PathBuf {
        self.path
            .parent()
            .map(|p| p.join("avatars"))
            .unwrap_or_else(|| PathBuf::from("avatars"))
    }

    pub fn account_avatar(&self, account: i64) -> Option<PathBuf> {
        let file = self.get_setting(&format!("avatar_{account}"))?;
        if file.is_empty() {
            return None;
        }
        let path = self.avatars_dir().join(file);
        path.is_file().then_some(path)
    }

    pub fn set_account_avatar(&self, account: i64, source: &Path) -> Result<PathBuf> {
        let dir = self.avatars_dir();
        std::fs::create_dir_all(&dir)?;
        let extension = source
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_ascii_lowercase())
            .unwrap_or_else(|| "png".into());
        let stamp = Local::now().timestamp_nanos_opt().unwrap_or(0);
        let file = format!("avatar-{account}-{stamp}.{extension}");
        let target = dir.join(&file);
        std::fs::copy(source, &target)?;
        if let Some(old) = self.get_setting(&format!("avatar_{account}")) {
            if !old.is_empty() {
                let _ = std::fs::remove_file(dir.join(old));
            }
        }
        self.set_setting(&format!("avatar_{account}"), &file);
        Ok(target)
    }

    pub fn remove_account_avatar(&self, account: i64) {
        if let Some(file) = self.get_setting(&format!("avatar_{account}")) {
            if !file.is_empty() {
                let _ = std::fs::remove_file(self.avatars_dir().join(file));
            }
        }
        self.set_setting(&format!("avatar_{account}"), "");
    }

    // --------------------------------------------------------------- backups

    pub fn backup_dir(&self) -> PathBuf {
        self.path
            .parent()
            .map(|p| p.join("backups"))
            .unwrap_or_else(|| PathBuf::from("backups"))
    }

    /// Where CSV exports are written, beside the database and backups.
    pub fn exports_dir(&self) -> PathBuf {
        self.path
            .parent()
            .map(|p| p.join("exports"))
            .unwrap_or_else(|| PathBuf::from("exports"))
    }

    /// A complete SQLite snapshot, written with `VACUUM INTO` so it is consistent
    /// while the app keeps running.
    pub fn create_snapshot(&self) -> Result<Snapshot> {
        let dir = self.backup_dir();
        std::fs::create_dir_all(&dir)?;
        let stamp = Local::now().format("%Y%m%d-%H%M%S").to_string();
        let mut path = dir.join(format!("lattice-{stamp}.db"));
        let mut attempt = 1;
        while path.exists() {
            path = dir.join(format!("lattice-{stamp}-{attempt}.db"));
            attempt += 1;
        }
        self.conn
            .execute("VACUUM INTO ?1", params![path.to_string_lossy().to_string()])?;
        Ok(Snapshot {
            name: path
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| "snapshot.db".into()),
            path: path.to_string_lossy().to_string(),
            size: std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0),
            modified: Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
        })
    }

    pub fn list_snapshots(&self) -> Vec<Snapshot> {
        let dir = self.backup_dir();
        let mut out = Vec::new();
        if let Ok(entries) = std::fs::read_dir(&dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.extension().and_then(|e| e.to_str()) != Some("db") {
                    continue;
                }
                let meta = match entry.metadata() {
                    Ok(m) => m,
                    Err(_) => continue,
                };
                let modified = meta
                    .modified()
                    .ok()
                    .and_then(|t| {
                        let dt: chrono::DateTime<Local> = t.into();
                        Some(dt.format("%Y-%m-%d %H:%M:%S").to_string())
                    })
                    .unwrap_or_default();
                out.push(Snapshot {
                    name: path
                        .file_name()
                        .map(|n| n.to_string_lossy().to_string())
                        .unwrap_or_default(),
                    path: path.to_string_lossy().to_string(),
                    size: meta.len(),
                    modified,
                });
            }
        }
        out.sort_by(|a, b| b.name.cmp(&a.name));
        out
    }

    /// Copy every table from a snapshot over the live database. Column sets are
    /// intersected so a snapshot taken by an older build can still be restored.
    pub fn restore_snapshot(&mut self, path: &Path) -> Result<()> {
        if !path.exists() {
            anyhow::bail!("snapshot not found");
        }
        let attached = path.to_string_lossy().to_string();
        self.conn
            .execute("ATTACH DATABASE ?1 AS snap", params![attached])?;
        let result = (|| -> Result<()> {
            let mut snapshot_tables: Vec<String> = {
                let mut stmt = self
                    .conn
                    .prepare("SELECT name FROM snap.sqlite_master WHERE type='table'")?;
                let rows = stmt.query_map([], |r| r.get::<_, String>(0))?;
                rows.flatten().collect()
            };
            snapshot_tables.retain(|t| !t.starts_with("sqlite_"));

            self.conn.execute_batch("PRAGMA foreign_keys=OFF;")?;
            let tx = self.conn.transaction()?;
            for table in &snapshot_tables {
                let main_cols = table_columns(&tx, "main", table);
                let snap_cols = table_columns(&tx, "snap", table);
                if main_cols.is_empty() {
                    continue;
                }
                let cols: Vec<String> = main_cols
                    .iter()
                    .filter(|c| snap_cols.contains(c))
                    .cloned()
                    .collect();
                if cols.is_empty() {
                    continue;
                }
                let list = cols.join(",");
                tx.execute(&format!("DELETE FROM main.{table}"), [])?;
                tx.execute(
                    &format!("INSERT INTO main.{table} ({list}) SELECT {list} FROM snap.{table}"),
                    [],
                )?;
            }
            tx.commit()?;
            self.conn.execute_batch("PRAGMA foreign_keys=ON;")?;
            Ok(())
        })();
        let _ = self.conn.execute("DETACH DATABASE snap", []);
        let _ = self.conn.execute_batch("PRAGMA foreign_keys=ON;");
        result
    }

    pub fn delete_snapshot(&self, path: &Path) -> Result<()> {
        let dir = self.backup_dir();
        if !path.starts_with(&dir) {
            anyhow::bail!("That file is outside the backup folder");
        }
        std::fs::remove_file(path)?;
        Ok(())
    }

    /// Run SQLite's integrity check on the live database.
    pub fn verify_live(&self) -> Result<String> {
        let result: String = self
            .conn
            .query_row("PRAGMA integrity_check", [], |row| row.get(0))?;
        Ok(result)
    }

    /// Open one snapshot read-only and run SQLite's integrity check on it.
    /// Only files inside the backups folder with a `.db` extension are opened.
    pub fn verify_snapshot(&self, path: &Path) -> Result<String> {
        let dir = self.backup_dir();
        if !path.starts_with(&dir) {
            anyhow::bail!("That file is outside the backup folder");
        }
        if path.extension().and_then(|ext| ext.to_str()) != Some("db") {
            anyhow::bail!("Not a snapshot file");
        }
        if !path.exists() {
            anyhow::bail!("Snapshot not found");
        }
        let conn = Connection::open_with_flags(path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)?;
        let result: String = conn.query_row("PRAGMA integrity_check", [], |row| row.get(0))?;
        Ok(result)
    }

    /// Keep only the newest `keep` app-created snapshots (`lattice-*.db`) and
    /// delete the rest from `backups/`. Returns how many files were removed.
    pub fn prune_snapshots(&self, keep: usize) -> Result<usize> {
        let names: Vec<String> = self
            .list_snapshots()
            .into_iter()
            .map(|snapshot| snapshot.name)
            .collect();
        let stale = select_prune_names(&names, keep);
        let dir = self.backup_dir();
        let mut removed = 0usize;
        for name in stale {
            let path = dir.join(&name);
            if path.starts_with(&dir) && std::fs::remove_file(&path).is_ok() {
                removed += 1;
            }
        }
        Ok(removed)
    }

    pub fn verify_account(&self, email: &str, password: &str) -> Result<Option<Account>> {
        let row: Option<(i64, String, String, String, String)> = self
            .conn
            .query_row(
                "SELECT id,name,email,pass_hash,salt FROM accounts WHERE email=?1 COLLATE NOCASE",
                params![email.trim()],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)),
            )
            .optional()?;
        let Some((id, name, email, hash, salt)) = row else {
            return Ok(None);
        };
        if hash_password(password, &salt) == hash {
            Ok(Some(Account { id, name, email }))
        } else {
            Ok(None)
        }
    }

    /// A fresh account gets its own default chain and a small living starter,
    /// so every page has something honest to draw.
    pub fn create_account(&mut self, name: &str, email: &str, password: &str) -> Result<Account> {
        let salt = random_salt();
        self.conn.execute(
            "INSERT INTO accounts (name,email,pass_hash,salt,created_at)
             VALUES (?1,?2,?3,?4,?5)",
            params![name, email, hash_password(password, &salt), salt, now_stamp()],
        )?;
        let account = self.conn.last_insert_rowid();

        self.conn.execute(
            "INSERT INTO profiles (account_id,name,tone,position,is_default)
             VALUES (?1,'Personal','clay',0,1)",
            params![account],
        )?;
        let profile = self.conn.last_insert_rowid();
        self.conn.execute(
            "INSERT INTO workspaces (account_id,profile_id,name,position,is_default)
             VALUES (?1,?2,'Main',0,1)",
            params![account, profile],
        )?;
        let workspace = self.conn.last_insert_rowid();
        self.conn.execute(
            "INSERT OR IGNORE INTO profile_workspaces (profile_id,workspace_id) VALUES (?1,?2)",
            params![profile, workspace],
        )?;
        self.conn.execute(
            "INSERT INTO projects (account_id,workspace_id,name,tone,position,is_default)
             VALUES (?1,?2,'Inbox','clay',0,1)",
            params![account, workspace],
        )?;
        let project = self.conn.last_insert_rowid();
        self.conn.execute(
            "INSERT OR IGNORE INTO workspace_projects (workspace_id,project_id) VALUES (?1,?2)",
            params![workspace, project],
        )?;

        // A gentle starter: three tasks, three habits, one mood.
        let now = now_stamp();
        let add = |parent: Option<i64>, title: &str, status: Status, pos: i64| -> Result<i64> {
            self.conn.execute(
                "INSERT INTO tasks (account_id,parent_id,project_id,title,status,priority,position,created_at,updated_at)
                 VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?8)",
                params![
                    account,
                    parent,
                    project,
                    title,
                    status.key(),
                    TaskPriority::for_status(status).key(),
                    pos,
                    now
                ],
            )?;
            let id = self.conn.last_insert_rowid();
            self.conn.execute(
                "INSERT OR IGNORE INTO task_projects (task_id,project_id) VALUES (?1,?2)",
                params![id, project],
            )?;
            Ok(id)
        };
        let root = add(None, "Make Lattice your own", Status::Todo, 0)?;
        add(
            Some(root),
            "Rename this project to something true",
            Status::Todo,
            1,
        )?;
        add(None, "Read the 22 marks in Tasks", Status::Done, 2)?;

        let habits: [(&str, &str, f64); 3] =
            [("Read", "pages", 20.0), ("Water", "bottles", 4.0), ("Walk", "min", 20.0)];
        for (i, (habit, unit, goal)) in habits.iter().enumerate() {
            self.conn.execute(
                "INSERT INTO habits (account_id,name,unit,goal,step,tone,position,created_at)
                 VALUES (?1,?2,?3,?4,?5,?6,?7,?8)",
                params![
                    account,
                    habit,
                    unit,
                    goal,
                    if *goal >= 10.0 { 5.0 } else { 1.0 },
                    ["accent", "blue", "olive"][i],
                    i as i64,
                    now
                ],
            )?;
            let habit_id = self.conn.last_insert_rowid();
            if i < 2 {
                self.conn.execute(
                    "INSERT INTO habit_logs (habit_id,day,amount) VALUES (?1,?2,?3)",
                    params![habit_id, day_stamp(0), goal / 2.0],
                )?;
            }
        }
        self.conn.execute(
            "INSERT INTO moods (account_id,ts,day,key,emoji,note,svg)
             VALUES (?1,?2,?3,'calm',?4,'a quiet first page',NULL)",
            params![
                account,
                Local::now().format("%Y-%m-%dT%H:%M:%S").to_string(),
                day_stamp(0),
                crate::model::mood_def("calm").emoji
            ],
        )?;

        Ok(Account {
            id: account,
            name: name.to_string(),
            email: email.to_string(),
        })
    }

    // --------------------------------------------------------------- habits

    pub fn load_habits(&self, account: i64) -> Result<Vec<Habit>> {
        let mut stmt = self.conn.prepare(
            "SELECT id,name,unit,goal,step,tone,position,note,reminder,reminder_days,last_notified,category_id,mode,parent_id,grace_days
             FROM habits WHERE account_id=?1 ORDER BY position,id",
        )?;
        let rows = stmt.query_map(params![account], |r| {
            Ok(Habit {
                id: r.get(0)?,
                name: r.get(1)?,
                unit: r.get(2)?,
                goal: r.get(3)?,
                step: r.get(4)?,
                tone: r.get(5)?,
                position: r.get(6)?,
                note: r.get(7)?,
                reminder: r.get(8)?,
                reminder_days: r.get::<_, i64>(9).unwrap_or(127) as u8,
                last_notified: r.get(10)?,
                category_id: r.get(11)?,
                mode: r.get::<_, String>(12).unwrap_or_else(|_| "quantity".into()),
                parent_id: r.get(13)?,
                grace_days: r.get::<_, i64>(14).unwrap_or(0),
            })
        })?;
        Ok(rows.flatten().collect())
    }

    pub fn insert_habit(
        &self,
        account: i64,
        name: &str,
        unit: &str,
        goal: f64,
        step: f64,
    ) -> Result<i64> {
        let now = now_stamp();
        let pos: i64 = self.conn.query_row(
            "SELECT COALESCE(MAX(position),0)+1 FROM habits WHERE account_id=?1",
            params![account],
            |r| r.get(0),
        )?;
        self.conn.execute(
            "INSERT INTO habits (account_id,name,unit,goal,step,tone,position,note,reminder,reminder_days,last_notified,created_at)
             VALUES (?1,?2,?3,?4,?5,'accent',?6,'','',127,'',?7)",
            params![account, name, unit, goal, step, pos, now],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    #[allow(clippy::too_many_arguments)]
    pub fn update_habit(
        &self,
        id: i64,
        name: &str,
        unit: &str,
        goal: f64,
        step: f64,
        tone: &str,
        note: &str,
        reminder: &str,
        reminder_days: u8,
    ) -> Result<()> {
        self.conn.execute(
            "UPDATE habits
             SET name=?1, unit=?2, goal=?3, step=?4, tone=?5, note=?6,
                 reminder=?7, reminder_days=?8,
                 last_notified = CASE
                     WHEN reminder <> ?7 OR reminder_days <> ?8 THEN ''
                     ELSE last_notified
                 END
             WHERE id=?9",
            params![
                name.trim(),
                unit.trim(),
                goal.max(0.1),
                step.max(0.1),
                tone,
                note,
                reminder.trim(),
                reminder_days as i64,
                id
            ],
        )?;
        Ok(())
    }

    pub fn delete_habit(&self, id: i64) -> Result<()> {
        self.conn.execute(
            "WITH RECURSIVE sub(id) AS (
                 SELECT id FROM habits WHERE id=?1
                 UNION ALL
                 SELECT h.id FROM habits h JOIN sub ON h.parent_id = sub.id
             )
             DELETE FROM reminders WHERE kind='habit' AND owner_id IN (SELECT id FROM sub)",
            params![id],
        )?;
        self.conn
            .execute("DELETE FROM habits WHERE id=?1", params![id])?;
        Ok(())
    }

    pub fn mark_habit_notified(&self, id: i64, day: &str) {
        let _ = self.conn.execute(
            "UPDATE habits SET last_notified=?1 WHERE id=?2",
            params![day, id],
        );
    }

    /// Set (or clear, at zero) one habit-day's amount. Used by the calendar in
    /// the habit editor, including backfilled history.
    pub fn set_habit_log(&self, habit_id: i64, day: &str, amount: f64) -> Result<()> {
        if amount <= 0.0 {
            self.conn.execute(
                "DELETE FROM habit_logs WHERE habit_id=?1 AND day=?2",
                params![habit_id, day],
            )?;
        } else {
            self.conn.execute(
                "INSERT INTO habit_logs (habit_id,day,amount) VALUES (?1,?2,?3)
                 ON CONFLICT(habit_id,day) DO UPDATE SET amount=?3",
                params![habit_id, day, amount],
            )?;
        }
        Ok(())
    }

    pub fn load_logs(&self) -> Result<Vec<HabitLog>> {
        let mut stmt = self
            .conn
            .prepare("SELECT habit_id,day,amount FROM habit_logs")?;
        let rows = stmt.query_map([], |r| {
            Ok(HabitLog {
                habit_id: r.get(0)?,
                day: r.get(1)?,
                amount: r.get(2)?,
            })
        })?;
        Ok(rows.flatten().collect())
    }

    pub fn add_amount(&self, habit_id: i64, delta: f64) -> Result<f64> {
        let today = day_stamp(0);
        self.conn.execute(
            "INSERT INTO habit_logs (habit_id,day,amount) VALUES (?1,?2,?3)
             ON CONFLICT(habit_id,day) DO UPDATE SET amount = MAX(0, amount + ?3)",
            params![habit_id, today, delta],
        )?;
        let amount: f64 = self
            .conn
            .query_row(
                "SELECT amount FROM habit_logs WHERE habit_id=?1 AND day=?2",
                params![habit_id, today],
                |r| r.get(0),
            )
            .optional()?
            .unwrap_or(0.0);
        Ok(amount)
    }

    // -------------------------------------------------------------- reminders

    fn migrate_habit_reminders(&self) -> Result<()> {
        let legacy: Vec<(i64, i64, String, String)> = {
            let mut stmt = self.conn.prepare(
                "SELECT account_id, id, reminder, last_notified FROM habits
                 WHERE TRIM(reminder) <> ''
                   AND NOT EXISTS (
                       SELECT 1 FROM reminders r WHERE r.kind='habit' AND r.owner_id = habits.id
                   )",
            )?;
            let rows = stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))?;
            rows.flatten().collect()
        };
        let now = now_stamp();
        for (account, habit, at, fired) in legacy {
            self.conn.execute(
                "INSERT INTO reminders (account_id, kind, owner_id, at, note, last_fired, position, created_at)
                 VALUES (?1, 'habit', ?2, ?3, '', ?4, 0, ?5)",
                params![account, habit, at.trim(), fired, now],
            )?;
        }
        Ok(())
    }

    pub fn load_reminders(&self, account: i64) -> Result<Vec<Reminder>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, account_id, kind, owner_id, at, note, last_fired, position
             FROM reminders WHERE account_id=?1 ORDER BY kind, owner_id, position, id",
        )?;
        let rows = stmt.query_map(params![account], |r| {
            Ok(Reminder {
                id: r.get(0)?,
                account_id: r.get(1)?,
                kind: r.get(2)?,
                owner_id: r.get(3)?,
                at: r.get(4)?,
                note: r.get(5)?,
                last_fired: r.get(6)?,
                position: r.get(7)?,
            })
        })?;
        Ok(rows.flatten().collect())
    }

    pub fn replace_reminders(
        &self,
        account: i64,
        kind: &str,
        owner_id: i64,
        items: &[(String, String)],
    ) -> Result<()> {
        let existing: Vec<(String, String)> = {
            let mut stmt = self.conn.prepare(
                "SELECT at, last_fired FROM reminders WHERE kind=?1 AND owner_id=?2",
            )?;
            let rows = stmt.query_map(params![kind, owner_id], |r| Ok((r.get(0)?, r.get(1)?)))?;
            rows.flatten().collect()
        };
        self.conn.execute(
            "DELETE FROM reminders WHERE kind=?1 AND owner_id=?2",
            params![kind, owner_id],
        )?;
        let now = now_stamp();
        for (index, (at, note)) in items.iter().enumerate() {
            let at = at.trim();
            if at.is_empty() {
                continue;
            }
            let prior = existing
                .iter()
                .find(|(old_at, _)| old_at == at)
                .map(|(_, fired)| fired.clone())
                .unwrap_or_default();
            self.conn.execute(
                "INSERT INTO reminders (account_id, kind, owner_id, at, note, last_fired, position, created_at)
                 VALUES (?1,?2,?3,?4,?5,?6,?7,?8)",
                params![account, kind, owner_id, at, note.trim(), prior, index as i64, now],
            )?;
        }
        Ok(())
    }

    pub fn mark_reminder_fired(&self, id: i64, stamp: &str) {
        let _ = self.conn.execute(
            "UPDATE reminders SET last_fired=?1 WHERE id=?2",
            params![stamp, id],
        );
    }

    // ---------------------------------------------------------------- moods

    pub fn load_moods(&self, account: i64) -> Result<Vec<MoodEntry>> {
        let mut stmt = self.conn.prepare(
            "SELECT id,ts,day,key,emoji,note,svg FROM moods
             WHERE account_id=?1 ORDER BY ts DESC",
        )?;
        let rows = stmt.query_map(params![account], |r| {
            Ok(MoodEntry {
                id: r.get(0)?,
                ts: r.get(1)?,
                day: r.get(2)?,
                key: r.get(3)?,
                emoji: r.get(4)?,
                note: r.get(5)?,
                svg: r.get(6)?,
            })
        })?;
        Ok(rows.flatten().collect())
    }

    pub fn insert_mood(
        &self,
        account: i64,
        key: &str,
        emoji: &str,
        note: &str,
        svg: Option<&str>,
    ) -> Result<()> {
        let now = Local::now();
        self.conn.execute(
            "INSERT INTO moods (account_id,ts,day,key,emoji,note,svg)
             VALUES (?1,?2,?3,?4,?5,?6,?7)",
            params![
                account,
                now.format("%Y-%m-%dT%H:%M:%S").to_string(),
                now.format("%Y-%m-%d").to_string(),
                key,
                emoji,
                note,
                svg
            ],
        )?;
        Ok(())
    }

    pub fn set_mood_svg(&self, id: i64, svg: Option<&str>) -> Result<()> {
        self.conn.execute(
            "UPDATE moods SET svg=?1 WHERE id=?2",
            params![svg, id],
        )?;
        Ok(())
    }

    pub fn update_mood(
        &self,
        id: i64,
        key: &str,
        emoji: &str,
        note: &str,
        svg: Option<&str>,
    ) -> Result<()> {
        self.conn.execute(
            "UPDATE moods SET key=?1, emoji=?2, note=?3, svg=?4 WHERE id=?5",
            params![key, emoji, note, svg, id],
        )?;
        Ok(())
    }

    pub fn delete_mood(&self, id: i64) -> Result<()> {
        self.conn
            .execute("DELETE FROM moods WHERE id=?1", params![id])?;
        Ok(())
    }

    // ------------------------------------------------------------- settings

    pub fn get_setting(&self, key: &str) -> Option<String> {
        self.conn
            .query_row(
                "SELECT value FROM settings WHERE key=?1",
                params![key],
                |r| r.get::<_, String>(0),
            )
            .optional()
            .ok()
            .flatten()
    }

    pub fn set_setting(&self, key: &str, value: &str) {
        let _ = self.conn.execute(
            "INSERT INTO settings (key,value) VALUES (?1,?2)
             ON CONFLICT(key) DO UPDATE SET value=excluded.value",
            params![key, value],
        );
    }
}

fn pseudo(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9E3779B97F4A7C15);
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D049BB133111EB);
    x ^ (x >> 31)
}

// --------------------------------------------------------------- trash shapes

#[derive(Serialize, Deserialize)]
struct TaskNode {
    id: i64,
    parent_id: Option<i64>,
    title: String,
    #[serde(default)]
    description: String,
    status: String,
    priority: String,
    area: String,
    tag: String,
    time_label: String,
    note: String,
    position: i64,
    created_at: String,
    updated_at: String,
    done_at: Option<String>,
    #[serde(default)]
    due_date: String,
    #[serde(default)]
    start_date: String,
    #[serde(default)]
    snooze_until: String,
    project_ids: Vec<i64>,
    tags: Vec<String>,
}

#[derive(Serialize, Deserialize)]
struct ProfileSnap {
    name: String,
    tone: String,
    position: i64,
    workspace_ids: Vec<i64>,
    #[serde(default)]
    moved_ids: Vec<i64>,
}

#[derive(Serialize, Deserialize)]
struct WorkspaceSnap {
    name: String,
    position: i64,
    profile_ids: Vec<i64>,
    project_ids: Vec<i64>,
    #[serde(default)]
    moved_ids: Vec<i64>,
}

#[derive(Serialize, Deserialize)]
struct ProjectSnap {
    name: String,
    tone: String,
    position: i64,
    workspace_ids: Vec<i64>,
    #[serde(default)]
    moved_task_ids: Vec<i64>,
}

// ------------------------------------------------------------- credentials

fn hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

/// A compact SHA-256, so the build needs nothing beyond the crates already
/// vendored on this machine.
fn sha256(data: &[u8]) -> [u8; 32] {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];

    let bit_len = (data.len() as u64).wrapping_mul(8);
    let mut msg = data.to_vec();
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bit_len.to_be_bytes());

    for chunk in msg.chunks(64) {
        let mut w = [0u32; 64];
        for (i, word) in chunk.chunks(4).enumerate() {
            w[i] = u32::from_be_bytes([word[0], word[1], word[2], word[3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }

        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let t1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        for (slot, value) in h.iter_mut().zip([a, b, c, d, e, f, g, hh]) {
            *slot = slot.wrapping_add(value);
        }
    }

    let mut out = [0u8; 32];
    for (i, word) in h.iter().enumerate() {
        out[i * 4..i * 4 + 4].copy_from_slice(&word.to_be_bytes());
    }
    out
}

/// Salted, iterated SHA-256. The ledger never leaves this machine, but the
/// password is not stored in the clear even so.
fn hash_password(password: &str, salt: &str) -> String {
    let mut buf = Vec::with_capacity(salt.len() + password.len());
    buf.extend_from_slice(salt.as_bytes());
    buf.extend_from_slice(password.as_bytes());
    let mut digest = sha256(&buf);
    for _ in 0..20_000 {
        let mut round = Vec::with_capacity(32 + salt.len());
        round.extend_from_slice(&digest);
        round.extend_from_slice(salt.as_bytes());
        digest = sha256(&round);
    }
    hex(&digest)
}

fn random_salt() -> String {
    let mut bytes = [0u8; 16];
    let now = Local::now();
    let seed = format!(
        "{}{}{}",
        now.timestamp_nanos_opt().unwrap_or(0),
        std::process::id(),
        now.timestamp()
    );
    let a = sha256(seed.as_bytes());
    let b = sha256(&a);
    bytes[..16].copy_from_slice(&b[..16]);
    hex(&bytes)
}

#[allow(dead_code)]
fn _unused(_: NaiveDate) {}

/// Timestamp and numeric collision suffix for an app-created snapshot name, so
/// `...-100000.db` sorts before `...-100000-1.db` (where a plain string sort
/// would put `-` before `.` and reverse them).
fn prune_sort_key(name: &str) -> (String, u32) {
    let stem = name
        .strip_prefix("lattice-")
        .and_then(|rest| rest.strip_suffix(".db"))
        .unwrap_or(name);
    let timestamp = stem.get(..15).unwrap_or(stem).to_string();
    let suffix = stem
        .get(16..)
        .and_then(|rest| rest.parse::<u32>().ok())
        .unwrap_or(0);
    (timestamp, suffix)
}

/// Choose the oldest app-created snapshots beyond `keep`. Files not named
/// `lattice-*.db` are ignored, so hand-placed database copies are never touched.
pub(crate) fn select_prune_names(names: &[String], keep: usize) -> Vec<String> {
    let keep = keep.max(1);
    let mut ours: Vec<&String> = names
        .iter()
        .filter(|name| name.starts_with("lattice-") && name.ends_with(".db"))
        .collect();
    ours.sort_by_key(|name| prune_sort_key(name));
    if ours.len() <= keep {
        return Vec::new();
    }
    ours[..ours.len() - keep]
        .iter()
        .map(|name| (*name).clone())
        .collect()
}

#[cfg(test)]
mod backup_tests {
    use super::select_prune_names;

    fn names(list: &[&str]) -> Vec<String> {
        list.iter().map(|name| (*name).to_string()).collect()
    }

    #[test]
    fn fewer_than_keep_removes_nothing() {
        let all = names(&[
            "lattice-20261216-100000.db",
            "lattice-20261216-110000.db",
        ]);
        assert!(select_prune_names(&all, 8).is_empty());
        assert!(select_prune_names(&all, 2).is_empty());
    }

    #[test]
    fn removes_the_oldest_beyond_keep() {
        let all = names(&[
            "lattice-20261216-100000.db",
            "lattice-20261216-120000.db",
            "lattice-20261216-110000.db",
            "lattice-20261216-130000.db",
        ]);
        assert_eq!(
            select_prune_names(&all, 2),
            names(&["lattice-20261216-100000.db", "lattice-20261216-110000.db"])
        );
        assert_eq!(
            select_prune_names(&all, 1),
            names(&[
                "lattice-20261216-100000.db",
                "lattice-20261216-110000.db",
                "lattice-20261216-120000.db"
            ])
        );
    }

    #[test]
    fn ignores_foreign_files_in_the_backups_folder() {
        let all = names(&[
            "manual-copy.db",
            "lattice-20261216-090000.db",
            "lattice-20261216-100000.db",
            "lattice-20261216-110000.db",
            "notes.txt",
        ]);
        assert_eq!(
            select_prune_names(&all, 1),
            names(&["lattice-20261216-090000.db", "lattice-20261216-100000.db"])
        );
    }

    #[test]
    fn keep_zero_still_protects_the_newest_snapshot() {
        let all = names(&[
            "lattice-20261216-090000.db",
            "lattice-20261216-100000.db",
        ]);
        assert_eq!(
            select_prune_names(&all, 0),
            names(&["lattice-20261216-090000.db"])
        );
    }

    #[test]
    fn suffix_names_sort_after_their_base_at_the_same_second() {
        let all = names(&[
            "lattice-20261216-100000.db",
            "lattice-20261216-100000-1.db",
            "lattice-20261216-100000-2.db",
        ]);
        assert_eq!(
            select_prune_names(&all, 2),
            names(&["lattice-20261216-100000.db"])
        );
    }
}

#[cfg(test)]
mod template_tests {
    use crate::model::TaskTemplate;

    #[test]
    fn template_payload_round_trips_through_json() {
        let template = TaskTemplate {
            name: "Monday review".to_string(),
            title: "Review the week".to_string(),
            description: "15 minutes".to_string(),
            notes: "## Wins\n- one".to_string(),
            status_key: "todo".to_string(),
            priority_key: "high".to_string(),
            tags: vec!["weekly".to_string(), "ritual".to_string()],
            project_ids: vec![7, 9],
            category_id: Some(3),
            repeat: "weekly".to_string(),
            repeat_interval: 1,
            repeat_days: 0,
        };
        let json = serde_json::to_string(&template).unwrap();
        let back: TaskTemplate = serde_json::from_str(&json).unwrap();
        assert_eq!(back, template);
    }

    #[test]
    fn older_template_payloads_without_optional_fields_still_parse() {
        let json = r#"{"name":"Old","title":"Old","description":"","notes":"","status_key":"todo","priority_key":"unset","tags":[],"project_ids":[],"category_id":null,"repeat":"none","repeat_interval":1,"repeat_days":0}"#;
        let back: TaskTemplate = serde_json::from_str(json).unwrap();
        assert_eq!(back.name, "Old");
        assert_eq!(back.repeat_days, 0);
    }
}

/// Turn a raw user query into an FTS5 prefix-AND query. Only letters, numbers
/// and underscores survive; every term is quoted as a prefix (`term*`).
pub(crate) fn fts_match_query(raw: &str) -> Option<String> {
    let mut terms: Vec<String> = Vec::new();
    for word in raw.split_whitespace() {
        let cleaned: String = word
            .chars()
            .filter(|ch| ch.is_alphanumeric() || *ch == '_')
            .collect();
        if cleaned.is_empty() {
            continue;
        }
        terms.push(format!("{cleaned}*"));
    }
    if terms.is_empty() {
        None
    } else {
        Some(terms.join(" AND "))
    }
}

#[cfg(test)]
mod search_tests {
    use super::fts_match_query;
    use crate::model::SavedView;

    #[test]
    fn every_word_becomes_a_prefix_term() {
        assert_eq!(
            fts_match_query("morning pages").as_deref(),
            Some("morning* AND pages*")
        );
        assert_eq!(fts_match_query("  read  ").as_deref(), Some("read*"));
    }

    #[test]
    fn punctuation_quotes_and_operators_are_stripped() {
        assert_eq!(
            fts_match_query("\"deep-work\" OR (notes)").as_deref(),
            Some("deepwork* AND OR* AND notes*")
        );
        assert!(fts_match_query("*** !!!").is_none());
        assert!(fts_match_query("   ").is_none());
    }

    #[test]
    fn unicode_terms_survive() {
        assert_eq!(fts_match_query("café 日本").as_deref(), Some("café* AND 日本*"));
    }

    #[test]
    fn saved_view_payload_round_trips() {
        let view = SavedView {
            id: 0,
            name: "High open".to_string(),
            query: "launch".to_string(),
            filter: "open".to_string(),
            priority: "high".to_string(),
            project_id: Some(9),
            tag: "work".to_string(),
        };
        let json = serde_json::to_string(&view).unwrap();
        let back: SavedView = serde_json::from_str(&json).unwrap();
        assert_eq!(back, view);
    }
}

pub(crate) fn is_user_table(name: &str) -> bool {
    !name.starts_with("sqlite_")
        && !name.starts_with("search_index")
}

fn sql_value_to_json(value: rusqlite::types::Value) -> serde_json::Value {
    use rusqlite::types::Value;
    match value {
        Value::Null => serde_json::Value::Null,
        Value::Integer(n) => serde_json::json!(n),
        Value::Real(f) => serde_json::json!(f),
        Value::Text(s) => serde_json::json!(s),
        Value::Blob(bytes) => {
            let hex: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
            serde_json::json!({ "__hex": hex })
        }
    }
}

fn json_to_sql_value(value: &serde_json::Value) -> rusqlite::types::Value {
    use rusqlite::types::Value;
    match value {
        serde_json::Value::Null => Value::Null,
        serde_json::Value::Bool(b) => Value::Integer(if *b { 1 } else { 0 }),
        serde_json::Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                Value::Integer(i)
            } else {
                Value::Real(n.as_f64().unwrap_or(0.0))
            }
        }
        serde_json::Value::String(s) => Value::Text(s.clone()),
        serde_json::Value::Object(map) => {
            if let Some(hex) = map.get("__hex").and_then(|v| v.as_str()) {
                let bytes = (0..hex.len())
                    .step_by(2)
                    .filter_map(|i| u8::from_str_radix(hex.get(i..i + 2)?, 16).ok())
                    .collect();
                Value::Blob(bytes)
            } else {
                Value::Text(value.to_string())
            }
        }
        other => Value::Text(other.to_string()),
    }
}

#[cfg(test)]
mod archive_tests {
    use super::{is_user_table, json_to_sql_value, sql_value_to_json};
    use rusqlite::types::Value;

    #[test]
    fn archive_tables_exclude_sqlite_and_fts_internals() {
        assert!(is_user_table("tasks"));
        assert!(is_user_table("task_templates"));
        assert!(!is_user_table("sqlite_sequence"));
        assert!(!is_user_table("search_index"));
        assert!(!is_user_table("search_index_data"));
        assert!(!is_user_table("search_index_idx"));
    }

    #[test]
    fn scalar_values_survive_the_json_round_trip() {
        for value in [
            Value::Null,
            Value::Integer(42),
            Value::Integer(-7),
            Value::Real(3.5),
            Value::Text("hello «world»".to_string()),
        ] {
            let json = sql_value_to_json(value.clone());
            assert_eq!(json_to_sql_value(&json), value);
        }
    }

    #[test]
    fn blobs_round_trip_as_hex_objects() {
        let value = Value::Blob(vec![0, 15, 255, 16]);
        let json = sql_value_to_json(value.clone());
        assert_eq!(json["__hex"], "000fff10");
        assert_eq!(json_to_sql_value(&json), value);
    }
}

#[cfg(test)]
mod integration_tests {
    use super::Database;
    use crate::model::{SavedView, Status, TaskPriority, TaskTemplate};

    fn temp_db(label: &str) -> (Database, std::path::PathBuf) {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir = std::env::temp_dir().join(format!(
            "lattice-it-{}-{}-{}",
            std::process::id(),
            label,
            nanos
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("lattice.db");
        let db = Database::open_at(&path).expect("open temp database");
        (db, dir)
    }

    fn first_account(db: &Database) -> i64 {
        db.conn
            .query_row("SELECT id FROM accounts ORDER BY id LIMIT 1", [], |r| r.get(0))
            .unwrap()
    }

    #[test]
    fn archive_round_trip_preserves_tasks_planning_revisions_and_templates() {
        let (mut db, dir) = temp_db("archive");
        let account = first_account(&db);
        let id = db
            .insert_task(account, None, &[], "Archive target", TaskPriority::High, &["keep".to_string()])
            .unwrap();
        db.set_task_planning(id, "2026-12-24", "2026-12-18").unwrap();
        db.set_task_snooze(id, "2026-12-20").unwrap();
        db.record_task_revision(account, id).unwrap();
        db.add_task_tag(id, "focus").unwrap();
        let template = TaskTemplate {
            name: "Tpl".to_string(),
            title: "Tpl title".to_string(),
            description: String::new(),
            notes: String::new(),
            status_key: "todo".to_string(),
            priority_key: "unset".to_string(),
            tags: vec!["one".to_string()],
            project_ids: vec![],
            category_id: None,
            repeat: "none".to_string(),
            repeat_interval: 1,
            repeat_days: 0,
        };
        db.save_task_template(account, &template).unwrap();
        let archive = db.export_archive_json().unwrap();
        assert!(archive.contains("lattice-archive-v1"));

        // Mutate the live database after taking the archive.
        let extra = db
            .insert_task(account, None, &[], "After archive", TaskPriority::Low, &[])
            .unwrap();
        assert!(extra > id);
        db.set_task_planning(id, "", "").unwrap();
        db.delete_task_template(account, "Tpl").unwrap();

        let written = db.import_archive_json(&archive).unwrap();
        assert!(written > 5, "import should write rows");
        let count: i64 = db
            .conn
            .query_row("SELECT COUNT(*) FROM tasks WHERE title='After archive'", [], |r| r.get(0))
            .unwrap();
        assert_eq!(count, 0, "post-archive task must disappear after import");
        let task = db
            .load_tasks(account)
            .unwrap()
            .into_iter()
            .find(|task| task.id == id)
            .expect("archived task");
        assert_eq!(task.due_date, "2026-12-24");
        assert_eq!(task.start_date, "2026-12-18");
        assert_eq!(task.snooze_until, "2026-12-20");
        assert!(task.tags.contains(&"focus".to_string()));
        assert_eq!(db.task_templates(account).unwrap().len(), 1);
        let revisions: i64 = db
            .conn
            .query_row("SELECT COUNT(*) FROM revisions WHERE entity_id=?1", [id], |r| r.get(0))
            .unwrap();
        assert_eq!(revisions, 1);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn archive_rejects_foreign_json() {
        let (mut db, dir) = temp_db("bad-archive");
        assert!(db.import_archive_json("{\"hello\":1}").is_err());
        assert!(db.import_archive_json("not json").is_err());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn full_text_index_finds_description_words_and_prefixes() {
        let (db, dir) = temp_db("fts");
        let account = first_account(&db);
        let id = db
            .insert_task(account, None, &[], "Untitled alpha", TaskPriority::Unset, &[])
            .unwrap();
        db.update_task_details(
            id,
            "Untitled alpha",
            "unique_xylophone_token lives here",
            "",
            Status::Todo,
            TaskPriority::Unset,
        )
        .unwrap();
        db.rebuild_search_index(account).unwrap();
        let hits = db.search_fts(account, "xylophone", 10);
        assert!(hits.iter().any(|(kind, hit_id, title, _)| {
            kind == "task" && *hit_id == id && title == "Untitled alpha"
        }));
        assert!(db.search_fts(account, "untitl", 10).iter().any(|(_, hit_id, _, _)| *hit_id == id));
        assert!(db.search_fts(account, "zzzznomatch", 10).is_empty());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn saved_views_upsert_and_delete() {
        let (db, dir) = temp_db("views");
        let account = first_account(&db);
        let view = SavedView {
            id: 0,
            name: "Open high".to_string(),
            query: "launch".to_string(),
            filter: "open".to_string(),
            priority: "high".to_string(),
            project_id: Some(1),
            tag: "work".to_string(),
        };
        let id = db.save_saved_view(account, &view).unwrap();
        let mut updated = view.clone();
        updated.query = "updated".to_string();
        let id2 = db.save_saved_view(account, &updated).unwrap();
        assert_eq!(id, id2, "same name upserts");
        let loaded = db.saved_views(account).unwrap();
        assert_eq!(loaded.len(), 1);
        assert_eq!(loaded[0].query, "updated");
        assert_eq!(loaded[0].id, id);
        db.delete_saved_view(id).unwrap();
        assert!(db.saved_views(account).unwrap().is_empty());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn snapshots_verify_and_same_second_rotation() {
        let (db, dir) = temp_db("snapshots");
        let first = db.create_snapshot().unwrap();
        let second = db.create_snapshot().unwrap();
        let third = db.create_snapshot().unwrap();
        assert_eq!(db.verify_snapshot(std::path::Path::new(&third.path)).unwrap(), "ok");
        assert!(db
            .verify_snapshot(std::path::Path::new("C:/outside/evil.db"))
            .is_err());
        let removed = db.prune_snapshots(2).unwrap();
        assert_eq!(removed, 1, "only the oldest of three lattice snapshots goes");
        let left: Vec<String> = db.list_snapshots().into_iter().map(|s| s.name).collect();
        assert!(!left.contains(&first.name));
        assert!(left.contains(&second.name) || left.contains(&third.name));
        assert_eq!(left.len(), 2);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn repair_removes_orphans_and_leaves_good_rows() {
        let (db, dir) = temp_db("repair");
        let account = first_account(&db);
        let id = db
            .insert_task(account, None, &[], "Healthy task", TaskPriority::Unset, &["ok".to_string()])
            .unwrap();
        db.conn.execute_batch("PRAGMA foreign_keys=OFF;").unwrap();
        db.conn
            .execute("INSERT INTO task_tags (task_id,tag_id) VALUES (999999,999999)", [])
            .unwrap();
        db.conn.execute_batch("PRAGMA foreign_keys=ON;").unwrap();
        let report = db.repair_database().unwrap();
        assert!(report.contains("cleaned 1 orphan rows"), "{report}");
        assert!(report.contains("integrity ok"), "{report}");
        let task = db.load_tasks(account).unwrap().into_iter().find(|t| t.id == id).unwrap();
        assert_eq!(task.tags, vec!["ok".to_string()]);
        let orphans: i64 = db
            .conn
            .query_row("SELECT COUNT(*) FROM task_tags WHERE task_id=999999", [], |r| r.get(0))
            .unwrap();
        assert_eq!(orphans, 0);
        let _ = std::fs::remove_dir_all(dir);
    }
}
