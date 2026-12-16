//! Domain types: the 22-status TaskItem system, habits with custom units, moods.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Status {
    Todo,
    Incomplete,
    Done,
    Canceled,
    Forwarded,
    Scheduling,
    Question,
    Important,
    Star,
    Quote,
    Location,
    Bookmark,
    Information,
    Savings,
    Idea,
    Pros,
    Cons,
    Fire,
    Key,
    Win,
    Up,
    Down,
    /// An account-defined status stored in `custom_statuses`; the payload is
    /// that row's id and its stored key is `custom-<id>`.
    Custom(i64),
}

#[derive(Clone, Debug)]
pub struct CustomStatusDef {
    pub id: i64,
    pub name: String,
    pub glyph: String,
    pub icon: String,
    pub tone: String,
    pub group: StatusGroup,
    pub settled: bool,
    pub position: i64,
}

static CUSTOM_STATUSES: std::sync::OnceLock<std::sync::RwLock<Vec<CustomStatusDef>>> =
    std::sync::OnceLock::new();

fn custom_status_store() -> &'static std::sync::RwLock<Vec<CustomStatusDef>> {
    CUSTOM_STATUSES.get_or_init(|| std::sync::RwLock::new(Vec::new()))
}

/// Replace the in-memory custom status definitions for the active account.
/// They are loaded from SQLite whenever the account's data reloads.
pub fn set_custom_statuses(defs: Vec<CustomStatusDef>) {
    if let Ok(mut store) = custom_status_store().write() {
        *store = defs;
    }
}

pub fn custom_status_def(id: i64) -> Option<CustomStatusDef> {
    custom_status_store()
        .read()
        .ok()
        .and_then(|store| store.iter().find(|d| d.id == id).cloned())
}

impl CustomStatusDef {
    pub fn parse_group(key: &str) -> StatusGroup {
        match key.trim().to_ascii_lowercase().as_str() {
            "flow" => StatusGroup::Flow,
            "signal" => StatusGroup::Signal,
            "life" => StatusGroup::Life,
            _ => StatusGroup::Motion,
        }
    }

    pub fn group_key(&self) -> &'static str {
        match self.group {
            StatusGroup::Flow => "flow",
            StatusGroup::Signal => "signal",
            StatusGroup::Life => "life",
            StatusGroup::Motion => "motion",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum StatusGroup {
    Flow,
    Signal,
    Life,
    Motion,
}

impl StatusGroup {
    pub fn name(self) -> &'static str {
        match self {
            StatusGroup::Flow => "Flow",
            StatusGroup::Signal => "Signal",
            StatusGroup::Life => "Life",
            StatusGroup::Motion => "Motion",
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            StatusGroup::Flow => "flow",
            StatusGroup::Signal => "signal",
            StatusGroup::Life => "life",
            StatusGroup::Motion => "motion",
        }
    }

    pub const ALL: [StatusGroup; 4] = [
        StatusGroup::Flow,
        StatusGroup::Signal,
        StatusGroup::Life,
        StatusGroup::Motion,
    ];
}

impl Status {
    pub const ALL: [Status; 22] = [
        Status::Todo,
        Status::Incomplete,
        Status::Done,
        Status::Canceled,
        Status::Forwarded,
        Status::Scheduling,
        Status::Question,
        Status::Important,
        Status::Star,
        Status::Quote,
        Status::Location,
        Status::Bookmark,
        Status::Information,
        Status::Savings,
        Status::Idea,
        Status::Pros,
        Status::Cons,
        Status::Fire,
        Status::Key,
        Status::Win,
        Status::Up,
        Status::Down,
    ];

    /// The 22 built-in statuses followed by the active account's custom ones.
    pub fn all_with_custom() -> Vec<Status> {
        let mut out = Status::ALL.to_vec();
        if let Ok(store) = custom_status_store().read() {
            for def in store.iter() {
                out.push(Status::Custom(def.id));
            }
        }
        out
    }

    pub fn custom_id(self) -> Option<i64> {
        match self {
            Status::Custom(id) => Some(id),
            _ => None,
        }
    }

    pub fn custom_tone(self) -> Option<String> {
        match self {
            Status::Custom(id) => custom_status_def(id).map(|d| d.tone),
            _ => None,
        }
    }

    /// Exact bracket code from the specification.
    pub fn code(self) -> String {
        match self {
            Status::Todo => "[ ]".into(),
            Status::Incomplete => "[/]".into(),
            Status::Done => "[x]".into(),
            Status::Canceled => "[-]".into(),
            Status::Forwarded => "[>]".into(),
            Status::Scheduling => "[<]".into(),
            Status::Question => "[?]".into(),
            Status::Important => "[!]".into(),
            Status::Star => "[*]".into(),
            Status::Quote => "[\"]".into(),
            Status::Location => "[l]".into(),
            Status::Bookmark => "[b]".into(),
            Status::Information => "[i]".into(),
            Status::Savings => "[S]".into(),
            Status::Idea => "[I]".into(),
            Status::Pros => "[p]".into(),
            Status::Cons => "[c]".into(),
            Status::Fire => "[f]".into(),
            Status::Key => "[k]".into(),
            Status::Win => "[w]".into(),
            Status::Up => "[u]".into(),
            Status::Down => "[d]".into(),
            Status::Custom(id) => {
                let glyph = custom_status_def(id)
                    .map(|d| d.glyph)
                    .unwrap_or_default();
                let ch = glyph.trim().chars().next().unwrap_or('\u{25C6}');
                format!("[{ch}]")
            }
        }
    }

    /// A single glyph used inside the round row badge.
    pub fn glyph(self) -> String {
        match self {
            Status::Todo => "\u{00B7}".into(),
            Status::Incomplete => "\u{25D0}".into(),
            Status::Done => "\u{2713}".into(),
            Status::Canceled => "\u{2715}".into(),
            Status::Forwarded => "\u{2192}".into(),
            Status::Scheduling => "\u{25F7}".into(),
            Status::Question => "?".into(),
            Status::Important => "!".into(),
            Status::Star => "\u{2605}".into(),
            Status::Quote => "\u{201D}".into(),
            Status::Location => "\u{25CE}".into(),
            Status::Bookmark => "\u{25AE}".into(),
            Status::Information => "i".into(),
            Status::Savings => "$".into(),
            Status::Idea => "\u{2726}".into(),
            Status::Pros => "+".into(),
            Status::Cons => "\u{2212}".into(),
            Status::Fire => "\u{25B2}".into(),
            Status::Key => "K".into(),
            Status::Win => "\u{25C6}".into(),
            Status::Up => "\u{2191}".into(),
            Status::Down => "\u{2193}".into(),
            Status::Custom(id) => custom_status_def(id)
                .map(|d| {
                    let g = d.glyph.trim().to_string();
                    if g.is_empty() {
                        "\u{25C6}".to_string()
                    } else {
                        g
                    }
                })
                .unwrap_or_else(|| "\u{25C6}".into()),
        }
    }

    pub fn label(self) -> String {
        match self {
            Status::Todo => "to-do".into(),
            Status::Incomplete => "incomplete".into(),
            Status::Done => "done".into(),
            Status::Canceled => "canceled".into(),
            Status::Forwarded => "forwarded".into(),
            Status::Scheduling => "scheduling".into(),
            Status::Question => "question".into(),
            Status::Important => "important".into(),
            Status::Star => "star".into(),
            Status::Quote => "quote".into(),
            Status::Location => "location".into(),
            Status::Bookmark => "bookmark".into(),
            Status::Information => "information".into(),
            Status::Savings => "savings".into(),
            Status::Idea => "idea".into(),
            Status::Pros => "pros".into(),
            Status::Cons => "cons".into(),
            Status::Fire => "fire".into(),
            Status::Key => "key".into(),
            Status::Win => "win".into(),
            Status::Up => "up".into(),
            Status::Down => "down".into(),
            Status::Custom(id) => custom_status_def(id)
                .map(|d| d.name)
                .unwrap_or_else(|| "custom".into()),
        }
    }

    pub fn key(self) -> String {
        match self {
            Status::Todo => "todo".into(),
            Status::Incomplete => "incomplete".into(),
            Status::Done => "done".into(),
            Status::Canceled => "canceled".into(),
            Status::Forwarded => "forwarded".into(),
            Status::Scheduling => "scheduling".into(),
            Status::Question => "question".into(),
            Status::Important => "important".into(),
            Status::Star => "star".into(),
            Status::Quote => "quote".into(),
            Status::Location => "location".into(),
            Status::Bookmark => "bookmark".into(),
            Status::Information => "information".into(),
            Status::Savings => "savings".into(),
            Status::Idea => "idea".into(),
            Status::Pros => "pros".into(),
            Status::Cons => "cons".into(),
            Status::Fire => "fire".into(),
            Status::Key => "key".into(),
            Status::Win => "win".into(),
            Status::Up => "up".into(),
            Status::Down => "down".into(),
            Status::Custom(id) => format!("custom-{id}"),
        }
    }

    pub fn from_key(s: &str) -> Status {
        if let Some(rest) = s.strip_prefix("custom-") {
            if let Ok(id) = rest.parse::<i64>() {
                if id > 0 {
                    return Status::Custom(id);
                }
            }
        }
        match s {
            "incomplete" => Status::Incomplete,
            "done" => Status::Done,
            "canceled" => Status::Canceled,
            "forwarded" => Status::Forwarded,
            "scheduling" => Status::Scheduling,
            "question" => Status::Question,
            "important" => Status::Important,
            "star" => Status::Star,
            "quote" => Status::Quote,
            "location" => Status::Location,
            "bookmark" => Status::Bookmark,
            "information" => Status::Information,
            "savings" => Status::Savings,
            "idea" => Status::Idea,
            "pros" => Status::Pros,
            "cons" => Status::Cons,
            "fire" => Status::Fire,
            "key" => Status::Key,
            "win" => Status::Win,
            "up" => Status::Up,
            "down" => Status::Down,
            _ => Status::Todo,
        }
    }

    pub fn group(self) -> StatusGroup {
        match self {
            Status::Todo
            | Status::Incomplete
            | Status::Done
            | Status::Canceled
            | Status::Forwarded
            | Status::Scheduling => StatusGroup::Flow,
            Status::Question | Status::Important | Status::Star | Status::Fire | Status::Key => {
                StatusGroup::Signal
            }
            Status::Quote
            | Status::Location
            | Status::Bookmark
            | Status::Information
            | Status::Savings
            | Status::Idea => StatusGroup::Life,
            Status::Pros | Status::Cons | Status::Win | Status::Up | Status::Down => {
                StatusGroup::Motion
            }
            Status::Custom(id) => custom_status_def(id)
                .map(|d| d.group)
                .unwrap_or(StatusGroup::Motion),
        }
    }

    /// Settled statuses stop counting toward "open".
    pub fn settled(self) -> bool {
        match self {
            Status::Done | Status::Canceled => true,
            Status::Custom(id) => custom_status_def(id).map(|d| d.settled).unwrap_or(false),
            _ => false,
        }
    }

    pub fn is_done(self) -> bool {
        matches!(self, Status::Done)
    }

    /// A short, warm sentence fragment for the mood card and status toasts.
    pub fn after_click(self) -> String {
        match self {
            Status::Question => "Question raised".into(),
            Status::Important => "Marked important".into(),
            Status::Star => "Starred".into(),
            Status::Quote => "Saved as a quote".into(),
            Status::Location => "Location noted".into(),
            Status::Bookmark => "Bookmarked".into(),
            Status::Information => "Recorded".into(),
            Status::Savings => "Saving tracked".into(),
            Status::Idea => "Idea captured".into(),
            Status::Fire => "On fire".into(),
            Status::Key => "Marked as key".into(),
            Status::Win => "Win logged".into(),
            Status::Up => "Trending up".into(),
            Status::Down => "Trending down".into(),
            Status::Done => "Done".into(),
            Status::Canceled => "Canceled".into(),
            Status::Forwarded => "Forwarded".into(),
            Status::Scheduling => "Scheduled".into(),
            Status::Incomplete => "In progress".into(),
            Status::Pros => "Added to pros".into(),
            Status::Cons => "Added to cons".into(),
            Status::Todo => "Back to to-do".into(),
            Status::Custom(_) => format!("Marked {}", self.label()),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, PartialOrd, Ord, Hash)]
pub enum TaskPriority {
    Critical,
    High,
    Medium,
    Low,
    Someday,
    Unset,
}

impl TaskPriority {
    pub const ALL: [TaskPriority; 6] = [
        TaskPriority::Critical,
        TaskPriority::High,
        TaskPriority::Medium,
        TaskPriority::Low,
        TaskPriority::Someday,
        TaskPriority::Unset,
    ];

    pub fn key(self) -> &'static str {
        match self {
            TaskPriority::Critical => "critical",
            TaskPriority::High => "high",
            TaskPriority::Medium => "medium",
            TaskPriority::Low => "low",
            TaskPriority::Someday => "someday",
            TaskPriority::Unset => "unset",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            TaskPriority::Critical => "critical",
            TaskPriority::High => "high",
            TaskPriority::Medium => "medium",
            TaskPriority::Low => "low",
            TaskPriority::Someday => "someday",
            TaskPriority::Unset => "unset",
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            TaskPriority::Critical => "P0",
            TaskPriority::High => "P1",
            TaskPriority::Medium => "P2",
            TaskPriority::Low => "P3",
            TaskPriority::Someday => "P4",
            TaskPriority::Unset => "P5",
        }
    }

    pub fn from_key(s: &str) -> TaskPriority {
        match s {
            "critical" | "p0" | "!p0" => TaskPriority::Critical,
            "high" | "p1" | "!p1" => TaskPriority::High,
            "medium" | "p2" | "!p2" => TaskPriority::Medium,
            "low" | "p3" | "!p3" => TaskPriority::Low,
            "someday" | "p4" | "!p4" => TaskPriority::Someday,
            _ => TaskPriority::Unset,
        }
    }

    /// Fresh tasks inherit a sensible priority from their status.
    pub fn for_status(status: Status) -> TaskPriority {
        match status {
            Status::Fire => TaskPriority::Critical,
            Status::Important => TaskPriority::High,
            Status::Incomplete | Status::Question | Status::Scheduling => TaskPriority::Medium,
            Status::Todo | Status::Star | Status::Forwarded => TaskPriority::Low,
            Status::Idea | Status::Quote | Status::Bookmark => TaskPriority::Someday,
            _ => TaskPriority::Unset,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Account {
    pub id: i64,
    pub name: String,
    pub email: String,
}

#[derive(Clone, Debug)]
pub struct Profile {
    pub id: i64,
    pub name: String,
    pub tone: String,
    pub is_default: bool,
}

#[derive(Clone, Debug)]
pub struct Workspace {
    pub id: i64,
    pub name: String,
    pub profile_ids: Vec<i64>,
    pub is_default: bool,
}

#[derive(Clone, Debug)]
pub struct Project {
    pub id: i64,
    pub name: String,
    pub tone: String,
    pub workspace_ids: Vec<i64>,
    pub is_default: bool,
}

#[derive(Clone, Debug)]
pub struct TaskItem {
    pub id: i64,
    pub parent_id: Option<i64>,
    pub project_ids: Vec<i64>,
    pub project: String,
    pub title: String,
    pub description: String,
    pub status: Status,
    pub priority: TaskPriority,
    pub tags: Vec<String>,
    pub time_label: String,
    pub note: String,
    pub position: i64,
    pub pinned: bool,
    pub category_id: Option<i64>,
    pub repeat: String,
    pub repeat_interval: i64,
    pub repeat_days: u8,
    pub repeat_anchor: String,
    pub due_date: String,
    pub start_date: String,
    pub snooze_until: String,
    pub blocked_by: Vec<i64>,
    pub created_at: String,
    pub updated_at: String,
    pub done_at: Option<String>,
}

/// One span of tracked time. A running entry has `ended_at == None` and its
/// elapsed seconds are computed from `started_at` at render time.
#[derive(Clone, Debug)]
pub struct TimeEntry {
    pub id: i64,
    pub task_id: Option<i64>,
    pub project_id: Option<i64>,
    pub started_at: String,
    pub ended_at: Option<String>,
    pub seconds: i64,
}

#[derive(Clone, Debug)]
pub struct Snapshot {
    pub name: String,
    pub path: String,
    pub size: u64,
    pub modified: String,
}

/// How snapshots leave this machine. Cloud drives can either use their desktop
/// sync folder or be configured with a direct WebDAV endpoint.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SyncConfig {
    pub provider: String,
    pub folder: String,
    pub dav_url: String,
    pub dav_user: String,
    pub dav_pass: String,
    pub remote_name: String,
}

impl Default for SyncConfig {
    fn default() -> Self {
        Self {
            provider: "Google Drive".into(),
            folder: String::new(),
            dav_url: String::new(),
            dav_user: String::new(),
            dav_pass: String::new(),
            remote_name: String::new(),
        }
    }
}

impl SyncConfig {
    pub fn folder_provider(&self) -> bool {
        matches!(
            self.provider.as_str(),
            "Google Drive" | "OneDrive" | "Dropbox" | "Folder"
        )
    }

    /// Best guess at each provider's desktop sync folder.
    pub fn default_folder(&self) -> Option<String> {
        let home = std::env::var("USERPROFILE")
            .or_else(|_| std::env::var("HOME"))
            .ok()?;
        let path = match self.provider.as_str() {
            "Google Drive" => {
                let a = PathBuf::from(&home).join("Google Drive");
                let b = PathBuf::from(&home).join("My Drive");
                if b.exists() { b } else { a }
            }
            "OneDrive" => std::env::var("OneDrive")
                .map(PathBuf::from)
                .unwrap_or_else(|_| PathBuf::from(&home).join("OneDrive")),
            "Dropbox" => PathBuf::from(&home).join("Dropbox"),
            _ => PathBuf::from(&home).join("Lattice"),
        };
        Some(path.to_string_lossy().to_string())
    }
}

impl TimeEntry {
    pub fn running(&self) -> bool {
        self.ended_at.is_none()
    }

    /// Seconds this entry represents right now (ticks while running).
    pub fn elapsed(&self) -> i64 {
        if !self.running() {
            return self.seconds.max(0);
        }
        let started = chrono::NaiveDateTime::parse_from_str(&self.started_at, "%Y-%m-%dT%H:%M:%S");
        match started {
            Ok(start) => {
                let now = chrono::Local::now().naive_local();
                (now - start).num_seconds().max(0)
            }
            Err(_) => 0,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TrashKind {
    Profile,
    Workspace,
    Project,
    Task,
}

impl TrashKind {
    pub fn key(self) -> &'static str {
        match self {
            TrashKind::Profile => "profile",
            TrashKind::Workspace => "workspace",
            TrashKind::Project => "project",
            TrashKind::Task => "task",
        }
    }

    pub fn from_key(s: &str) -> TrashKind {
        match s {
            "profile" => TrashKind::Profile,
            "workspace" => TrashKind::Workspace,
            "project" => TrashKind::Project,
            _ => TrashKind::Task,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            TrashKind::Profile => "profile",
            TrashKind::Workspace => "workspace",
            TrashKind::Project => "project",
            TrashKind::Task => "task",
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            TrashKind::Profile => "user",
            TrashKind::Workspace => "layers",
            TrashKind::Project => "panel",
            TrashKind::Task => "check",
        }
    }
}

#[derive(Clone, Debug)]
pub struct TrashItem {
    pub id: i64,
    pub kind: TrashKind,
    pub entity_id: i64,
    pub label: String,
    pub detail: String,
    pub snapshot: String,
    pub deleted_at: String,
}

impl TrashItem {
    /// "2h ago" / "yesterday" / "4 Dec" from the stored timestamp.
    pub fn when(&self) -> String {
        let stamp = chrono::NaiveDateTime::parse_from_str(&self.deleted_at, "%Y-%m-%dT%H:%M:%S");
        let Ok(stamp) = stamp else {
            return self.deleted_at.clone();
        };
        let now = chrono::Local::now().naive_local();
        let minutes = (now - stamp).num_minutes();
        if minutes < 1 {
            "just now".to_string()
        } else if minutes < 60 {
            format!("{minutes}m ago")
        } else if minutes < 60 * 24 {
            format!("{}h ago", minutes / 60)
        } else if minutes < 60 * 48 {
            "yesterday".to_string()
        } else {
            stamp.format("%-d %b").to_string()
        }
    }
}

#[derive(Clone, Debug)]
pub struct Habit {
    pub id: i64,
    pub name: String,
    pub unit: String,
    pub goal: f64,
    pub step: f64,
    pub tone: String,
    pub position: i64,
    pub note: String,
    pub reminder: String,
    pub reminder_days: u8,
    pub last_notified: String,
    pub category_id: Option<i64>,
    pub mode: String,
    pub parent_id: Option<i64>,
    pub grace_days: i64,
}

#[derive(Clone, Debug)]
pub struct HabitLog {
    pub habit_id: i64,
    pub day: String,
    pub amount: f64,
}

#[derive(Clone, Debug)]
pub struct MoodEntry {
    pub id: i64,
    pub ts: String,
    pub day: String,
    pub key: String,
    pub emoji: String,
    pub note: String,
    pub svg: Option<String>,
}

#[derive(Clone, Copy)]
pub struct MoodDef {
    pub key: &'static str,
    pub emoji: &'static str,
    pub label: &'static str,
    pub score: f64,
    pub line: &'static str,
    pub category: &'static str,
}

pub const MOOD_CATEGORIES: [&str; 9] = [
    "Core",
    "Bright",
    "Warm",
    "Steady",
    "Low",
    "Tired",
    "Anxious",
    "Angry",
    "Complex",
];

/// The six that stay on the quick row; the rest live in the mood editor.
pub const QUICK_MOODS: [&str; 6] = ["awful", "low", "flat", "calm", "good", "great"];

/// A deliberately broad emotional vocabulary, grouped by family rather than by
/// valence — Plutchik's eight plus the everyday words Ekman and the Geneva
/// Emotion Wheel leave out. Every one is a real option, not decoration.
pub const MOODS: [MoodDef; 78] = [
    // core
    MoodDef { key: "awful", emoji: "😖", label: "awful", score: 1.0, line: "Heavy, today.", category: "Core" },
    MoodDef { key: "low", emoji: "😔", label: "low", score: 2.0, line: "Running low.", category: "Core" },
    MoodDef { key: "flat", emoji: "😐", label: "flat", score: 3.0, line: "Flat, but here.", category: "Core" },
    MoodDef { key: "calm", emoji: "😌", label: "calm", score: 4.0, line: "Calm, mostly.", category: "Core" },
    MoodDef { key: "good", emoji: "🙂", label: "good", score: 5.0, line: "Good, gently.", category: "Core" },
    MoodDef { key: "great", emoji: "😄", label: "great", score: 6.0, line: "Bright, today.", category: "Core" },
    // bright
    MoodDef { key: "happy", emoji: "😊", label: "happy", score: 5.4, line: "Light and easy.", category: "Bright" },
    MoodDef { key: "joyful", emoji: "😁", label: "joyful", score: 5.7, line: "Lit from inside.", category: "Bright" },
    MoodDef { key: "excited", emoji: "🤩", label: "excited", score: 5.8, line: "Buzzing with it.", category: "Bright" },
    MoodDef { key: "playful", emoji: "😜", label: "playful", score: 5.3, line: "A little silly.", category: "Bright" },
    MoodDef { key: "amused", emoji: "😏", label: "amused", score: 4.8, line: "Quietly funny.", category: "Bright" },
    MoodDef { key: "hopeful", emoji: "🌱", label: "hopeful", score: 4.9, line: "Something is growing.", category: "Bright" },
    MoodDef { key: "inspired", emoji: "💡", label: "inspired", score: 5.4, line: "Ideas arriving.", category: "Bright" },
    MoodDef { key: "motivated", emoji: "💪", label: "motivated", score: 5.1, line: "Ready to push.", category: "Bright" },
    MoodDef { key: "curious", emoji: "🧐", label: "curious", score: 4.7, line: "Leaning in.", category: "Bright" },
    MoodDef { key: "amazed", emoji: "🤯", label: "amazed", score: 5.2, line: "Mind wide open.", category: "Bright" },
    MoodDef { key: "awed", emoji: "😮", label: "awed", score: 5.0, line: "Small and wide.", category: "Bright" },
    // warm
    MoodDef { key: "proud", emoji: "🏆", label: "proud", score: 5.2, line: "Standing taller.", category: "Warm" },
    MoodDef { key: "grateful", emoji: "🙏", label: "grateful", score: 5.1, line: "Counting it.", category: "Warm" },
    MoodDef { key: "loved", emoji: "🥰", label: "loved", score: 5.6, line: "Held.", category: "Warm" },
    MoodDef { key: "affectionate", emoji: "😍", label: "affectionate", score: 5.5, line: "Soft toward someone.", category: "Warm" },
    MoodDef { key: "tender", emoji: "🫶", label: "tender", score: 4.7, line: "Gentle edges.", category: "Warm" },
    MoodDef { key: "moved", emoji: "🥲", label: "moved", score: 4.3, line: "Touched by it.", category: "Warm" },
    MoodDef { key: "nostalgic", emoji: "🥹", label: "nostalgic", score: 4.0, line: "Looking back softly.", category: "Warm" },
    // steady
    MoodDef { key: "confident", emoji: "😎", label: "confident", score: 5.0, line: "Steady in it.", category: "Steady" },
    MoodDef { key: "content", emoji: "☺️", label: "content", score: 4.6, line: "Enough, actually.", category: "Steady" },
    MoodDef { key: "peaceful", emoji: "😇", label: "peaceful", score: 4.5, line: "Quiet inside.", category: "Steady" },
    MoodDef { key: "serene", emoji: "🕊️", label: "serene", score: 4.4, line: "Nothing pulling.", category: "Steady" },
    MoodDef { key: "relieved", emoji: "😮‍💨", label: "relieved", score: 4.2, line: "The knot let go.", category: "Steady" },
    MoodDef { key: "focused", emoji: "🎯", label: "focused", score: 4.8, line: "One thing only.", category: "Steady" },
    MoodDef { key: "determined", emoji: "😤", label: "determined", score: 4.6, line: "Teeth set.", category: "Steady" },
    // low
    MoodDef { key: "lonely", emoji: "🥺", label: "lonely", score: 2.0, line: "Too quiet.", category: "Low" },
    MoodDef { key: "sad", emoji: "😢", label: "sad", score: 2.1, line: "It weighs.", category: "Low" },
    MoodDef { key: "down", emoji: "😞", label: "down", score: 2.2, line: "Low ceiling.", category: "Low" },
    MoodDef { key: "disappointed", emoji: "🫤", label: "disappointed", score: 2.4, line: "Fell short.", category: "Low" },
    MoodDef { key: "discouraged", emoji: "😟", label: "discouraged", score: 2.3, line: "Why bother.", category: "Low" },
    MoodDef { key: "hopeless", emoji: "😶‍🌫️", label: "hopeless", score: 1.5, line: "No door.", category: "Low" },
    MoodDef { key: "heartbroken", emoji: "💔", label: "heartbroken", score: 1.4, line: "A clean break.", category: "Low" },
    MoodDef { key: "grieving", emoji: "🖤", label: "grieving", score: 1.3, line: "Missing them.", category: "Low" },
    MoodDef { key: "melancholy", emoji: "🌧️", label: "melancholy", score: 2.0, line: "Rain, inside.", category: "Low" },
    MoodDef { key: "bored", emoji: "🥱", label: "bored", score: 2.4, line: "Nothing wants me.", category: "Low" },
    MoodDef { key: "numb", emoji: "🫥", label: "numb", score: 2.0, line: "Blurred out.", category: "Low" },
    MoodDef { key: "empty", emoji: "🕳️", label: "empty", score: 1.7, line: "A hollow room.", category: "Low" },
    // tired
    MoodDef { key: "tired", emoji: "😴", label: "tired", score: 2.2, line: "Running on empty.", category: "Tired" },
    MoodDef { key: "exhausted", emoji: "😩", label: "exhausted", score: 1.8, line: "Bone tired.", category: "Tired" },
    MoodDef { key: "sleepy", emoji: "😪", label: "sleepy", score: 2.5, line: "Eyelids heavy.", category: "Tired" },
    MoodDef { key: "drained", emoji: "🪫", label: "drained", score: 1.6, line: "Nothing left.", category: "Tired" },
    // anxious
    MoodDef { key: "anxious", emoji: "😰", label: "anxious", score: 2.2, line: "Waiting for the drop.", category: "Anxious" },
    MoodDef { key: "worried", emoji: "😥", label: "worried", score: 2.5, line: "What if.", category: "Anxious" },
    MoodDef { key: "nervous", emoji: "😬", label: "nervous", score: 2.6, line: "Tight smile.", category: "Anxious" },
    MoodDef { key: "stressed", emoji: "😫", label: "stressed", score: 2.0, line: "Too many threads.", category: "Anxious" },
    MoodDef { key: "overwhelmed", emoji: "😵‍💫", label: "overwhelmed", score: 1.9, line: "All at once.", category: "Anxious" },
    MoodDef { key: "tense", emoji: "😖", label: "tense", score: 2.4, line: "Held too tight.", category: "Anxious" },
    MoodDef { key: "restless", emoji: "😵", label: "restless", score: 2.4, line: "Can't settle.", category: "Anxious" },
    MoodDef { key: "insecure", emoji: "🫣", label: "insecure", score: 2.3, line: "Watching myself.", category: "Anxious" },
    MoodDef { key: "afraid", emoji: "😨", label: "afraid", score: 2.0, line: "Something near.", category: "Anxious" },
    MoodDef { key: "panicked", emoji: "😱", label: "panicked", score: 1.2, line: "Alarm.", category: "Anxious" },
    MoodDef { key: "uneasy", emoji: "😧", label: "uneasy", score: 2.6, line: "A quiet wrong.", category: "Anxious" },
    MoodDef { key: "overstimulated", emoji: "🫠", label: "overstimulated", score: 2.2, line: "Too much input.", category: "Anxious" },
    // angry
    MoodDef { key: "irritated", emoji: "😒", label: "irritated", score: 2.6, line: "Prickly.", category: "Angry" },
    MoodDef { key: "frustrated", emoji: "😣", label: "frustrated", score: 2.2, line: "Blocked.", category: "Angry" },
    MoodDef { key: "annoyed", emoji: "🙄", label: "annoyed", score: 2.8, line: "Eye roll.", category: "Angry" },
    MoodDef { key: "angry", emoji: "😠", label: "angry", score: 1.8, line: "Hot.", category: "Angry" },
    MoodDef { key: "furious", emoji: "🤬", label: "furious", score: 1.2, line: "White heat.", category: "Angry" },
    MoodDef { key: "resentful", emoji: "😤", label: "resentful", score: 2.1, line: "Keeping score.", category: "Angry" },
    MoodDef { key: "jealous", emoji: "🥴", label: "jealous", score: 2.4, line: "Comparing.", category: "Angry" },
    MoodDef { key: "envious", emoji: "😑", label: "envious", score: 2.3, line: "Theirs, not mine.", category: "Angry" },
    MoodDef { key: "disgusted", emoji: "🤢", label: "disgusted", score: 1.6, line: "Turned.", category: "Angry" },
    MoodDef { key: "contemptuous", emoji: "🙃", label: "contemptuous", score: 2.2, line: "Above it.", category: "Angry" },
    // complex
    MoodDef { key: "confused", emoji: "😕", label: "confused", score: 2.8, line: "The map is missing.", category: "Complex" },
    MoodDef { key: "conflicted", emoji: "🫥", label: "conflicted", score: 2.6, line: "Two directions.", category: "Complex" },
    MoodDef { key: "ambivalent", emoji: "😶", label: "ambivalent", score: 3.0, line: "Both, somehow.", category: "Complex" },
    MoodDef { key: "skeptical", emoji: "🤨", label: "skeptical", score: 3.2, line: "Not convinced.", category: "Complex" },
    MoodDef { key: "guilty", emoji: "😳", label: "guilty", score: 1.9, line: "Carrying it.", category: "Complex" },
    MoodDef { key: "ashamed", emoji: "😞", label: "ashamed", score: 1.7, line: "Wish to vanish.", category: "Complex" },
    MoodDef { key: "embarrassed", emoji: "🫣", label: "embarrassed", score: 2.3, line: "Warm cheeks.", category: "Complex" },
    MoodDef { key: "vulnerable", emoji: "🫂", label: "vulnerable", score: 3.0, line: "Open.", category: "Complex" },
    MoodDef { key: "surprised", emoji: "😲", label: "surprised", score: 4.0, line: "Didn't see that.", category: "Complex" },
];

#[derive(Clone, Debug)]
pub struct ReadingList {
    pub id: i64,
    pub name: String,
    pub position: i64,
    pub created_at: String,
}

#[derive(Clone, Debug)]
pub struct ReadingItem {
    pub id: i64,
    pub list_id: Option<i64>,
    pub title: String,
    pub url: String,
    pub note: String,
    pub read: bool,
    pub progress: i64,
    pub highlights: String,
    pub created_at: String,
}

#[derive(Clone, Debug)]
pub struct Journey {
    pub id: i64,
    pub name: String,
    pub note: String,
    pub color: String,
    pub created_at: String,
}

#[derive(Clone, Debug)]
pub struct JourneyEntry {
    pub id: i64,
    pub journey_id: i64,
    pub title: String,
    pub note: String,
    pub url: String,
    pub happened_on: String,
    pub created_at: String,
}

#[derive(Clone, Debug)]
pub struct Attachment {
    pub id: i64,
    pub kind: String,
    pub owner_id: i64,
    pub day: String,
    pub name: String,
    pub file: String,
    pub size: u64,
    pub created_at: String,
}

#[derive(Clone, Debug)]
pub struct Reminder {
    pub id: i64,
    pub account_id: i64,
    pub kind: String,
    pub owner_id: i64,
    pub at: String,
    pub note: String,
    pub last_fired: String,
    pub position: i64,
}

#[derive(Clone, Debug)]
pub struct NotificationItem {
    pub id: i64,
    pub kind: String,
    pub text: String,
    pub at: String,
    pub read: bool,
}

#[derive(Clone, Debug)]
pub struct Category {
    pub id: i64,
    pub name: String,
    pub icon: String,
    pub color: String,
    pub position: i64,
}

pub fn mood_def(key: &str) -> MoodDef {
    MOODS
        .iter()
        .copied()
        .find(|m| m.key == key)
        .unwrap_or_else(|| {
            MOODS
                .iter()
                .copied()
                .find(|m| m.key == "calm")
                .unwrap()
        })
}

/// A reusable task draft saved from (or applied to) the task editor.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct TaskTemplate {
    pub name: String,
    pub title: String,
    pub description: String,
    pub notes: String,
    pub status_key: String,
    pub priority_key: String,
    pub tags: Vec<String>,
    pub project_ids: Vec<i64>,
    pub category_id: Option<i64>,
    pub repeat: String,
    pub repeat_interval: i64,
    pub repeat_days: u8,
}

/// A saved Tasks-page filter/search combination (smart list).
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct SavedView {
    #[serde(default)]
    pub id: i64,
    pub name: String,
    pub query: String,
    pub filter: String,
    pub priority: String,
    pub project_id: Option<i64>,
    pub tag: String,
}

/// An account-wide pause range for habit tracking (vacation / sick leave).
#[derive(Clone, Debug)]
pub struct HabitPause {
    pub id: i64,
    pub start_day: String,
    pub end_day: String,
    pub label: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct ReviewEntry {
    pub week_start: String,
    pub note: String,
}
