//! Domain types: the 22-status TaskItem system, habits with custom units, moods.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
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

    /// Exact bracket code from the specification.
    pub fn code(self) -> &'static str {
        match self {
            Status::Todo => "[ ]",
            Status::Incomplete => "[/]",
            Status::Done => "[x]",
            Status::Canceled => "[-]",
            Status::Forwarded => "[>]",
            Status::Scheduling => "[<]",
            Status::Question => "[?]",
            Status::Important => "[!]",
            Status::Star => "[*]",
            Status::Quote => "[\"]",
            Status::Location => "[l]",
            Status::Bookmark => "[b]",
            Status::Information => "[i]",
            Status::Savings => "[S]",
            Status::Idea => "[I]",
            Status::Pros => "[p]",
            Status::Cons => "[c]",
            Status::Fire => "[f]",
            Status::Key => "[k]",
            Status::Win => "[w]",
            Status::Up => "[u]",
            Status::Down => "[d]",
        }
    }

    /// A single glyph used inside the round row badge.
    pub fn glyph(self) -> &'static str {
        match self {
            Status::Todo => "\u{00B7}",
            Status::Incomplete => "\u{25D0}",
            Status::Done => "\u{2713}",
            Status::Canceled => "\u{2715}",
            Status::Forwarded => "\u{2192}",
            Status::Scheduling => "\u{25F7}",
            Status::Question => "?",
            Status::Important => "!",
            Status::Star => "\u{2605}",
            Status::Quote => "\u{201D}",
            Status::Location => "\u{25CE}",
            Status::Bookmark => "\u{25AE}",
            Status::Information => "i",
            Status::Savings => "$",
            Status::Idea => "\u{2726}",
            Status::Pros => "+",
            Status::Cons => "\u{2212}",
            Status::Fire => "\u{25B2}",
            Status::Key => "K",
            Status::Win => "\u{25C6}",
            Status::Up => "\u{2191}",
            Status::Down => "\u{2193}",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Status::Todo => "to-do",
            Status::Incomplete => "incomplete",
            Status::Done => "done",
            Status::Canceled => "canceled",
            Status::Forwarded => "forwarded",
            Status::Scheduling => "scheduling",
            Status::Question => "question",
            Status::Important => "important",
            Status::Star => "star",
            Status::Quote => "quote",
            Status::Location => "location",
            Status::Bookmark => "bookmark",
            Status::Information => "information",
            Status::Savings => "savings",
            Status::Idea => "idea",
            Status::Pros => "pros",
            Status::Cons => "cons",
            Status::Fire => "fire",
            Status::Key => "key",
            Status::Win => "win",
            Status::Up => "up",
            Status::Down => "down",
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Status::Todo => "todo",
            Status::Incomplete => "incomplete",
            Status::Done => "done",
            Status::Canceled => "canceled",
            Status::Forwarded => "forwarded",
            Status::Scheduling => "scheduling",
            Status::Question => "question",
            Status::Important => "important",
            Status::Star => "star",
            Status::Quote => "quote",
            Status::Location => "location",
            Status::Bookmark => "bookmark",
            Status::Information => "information",
            Status::Savings => "savings",
            Status::Idea => "idea",
            Status::Pros => "pros",
            Status::Cons => "cons",
            Status::Fire => "fire",
            Status::Key => "key",
            Status::Win => "win",
            Status::Up => "up",
            Status::Down => "down",
        }
    }

    pub fn from_key(s: &str) -> Status {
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
        }
    }

    /// Settled statuses stop counting toward "open".
    pub fn settled(self) -> bool {
        matches!(self, Status::Done | Status::Canceled)
    }

    pub fn is_done(self) -> bool {
        matches!(self, Status::Done)
    }

    /// A short, warm sentence fragment for the mood card.
    pub fn after_click(self) -> &'static str {
        match self {
            Status::Question => "Question raised",
            Status::Important => "Marked important",
            Status::Star => "Starred",
            Status::Quote => "Saved as a quote",
            Status::Location => "Location noted",
            Status::Bookmark => "Bookmarked",
            Status::Information => "Recorded",
            Status::Savings => "Saving tracked",
            Status::Idea => "Idea captured",
            Status::Fire => "On fire",
            Status::Key => "Marked as key",
            Status::Win => "Win logged",
            Status::Up => "Trending up",
            Status::Down => "Trending down",
            Status::Done => "Done",
            Status::Canceled => "Canceled",
            Status::Forwarded => "Forwarded",
            Status::Scheduling => "Scheduled",
            Status::Incomplete => "In progress",
            Status::Pros => "Added to pros",
            Status::Cons => "Added to cons",
            Status::Todo => "Back to to-do",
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
}

pub const MOODS: [MoodDef; 6] = [
    MoodDef {
        key: "awful",
        emoji: "\u{1F616}",
        label: "awful",
        score: 1.0,
        line: "Heavy, today.",
    },
    MoodDef {
        key: "low",
        emoji: "\u{1F615}",
        label: "low",
        score: 2.0,
        line: "Running low.",
    },
    MoodDef {
        key: "flat",
        emoji: "\u{1F610}",
        label: "flat",
        score: 3.0,
        line: "Flat, but here.",
    },
    MoodDef {
        key: "calm",
        emoji: "\u{1F60C}",
        label: "calm",
        score: 4.0,
        line: "Calm, mostly.",
    },
    MoodDef {
        key: "good",
        emoji: "\u{1F642}",
        label: "good",
        score: 5.0,
        line: "Good, gently.",
    },
    MoodDef {
        key: "great",
        emoji: "\u{1F604}",
        label: "great",
        score: 6.0,
        line: "Bright, today.",
    },
];

pub fn mood_def(key: &str) -> MoodDef {
    MOODS
        .iter()
        .copied()
        .find(|m| m.key == key)
        .unwrap_or(MOODS[3])
}
