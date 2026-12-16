//! Application state, data derivation, and every mutation the UI performs.

use gpui_kit::prelude::*;
use crate::cloud::{self, CloudConfig};
use crate::db::Database;
use crate::model::*;
use crate::theme::Skin;
use chrono::{Datelike, Duration, Local, NaiveDate, Timelike};
use gpui_kit::*;
use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::process::Command;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::mpsc::Receiver;
use crate::bridge::{self, BridgeOp, BridgeRequest};
use crate::text_input::EditState;
use crate::update::{self, Update};

actions!(
    lattice_shortcuts,
    [
        OpenCommandPalette,
        OpenQuickCapture,
        ShowShortcuts,
        NavOverview,
        NavToday,
        NavTasks,
        NavBoard,
        NavHabits,
        NavMood,
        NavReading,
        NavJourneys,
        NavInsights
    ]
);

#[derive(Clone, Copy, Debug)]
pub(crate) enum BulkAction {
    Done,
    Reopen,
    Snooze,
    High,
}

impl BulkAction {
    pub(crate) fn label(self) -> &'static str {
        match self {
            BulkAction::Done => "completed",
            BulkAction::Reopen => "reopened",
            BulkAction::Snooze => "snoozed 1 day",
            BulkAction::High => "raised to high",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Page {
    Overview,
    Today,
    Tasks,
    Board,
    Habits,
    Mood,
    Reading,
    Journeys,
    Insights,
    Categories,
    Statuses,
    Structure,
    Trash,
    Profile,
    Sync,
    Settings,
    About,
}

impl Page {
    pub(crate) const ALL: [Page; 17] = [
        Page::Overview,
        Page::Today,
        Page::Tasks,
        Page::Board,
        Page::Habits,
        Page::Mood,
        Page::Reading,
        Page::Journeys,
        Page::Insights,
        Page::Categories,
        Page::Statuses,
        Page::Structure,
        Page::Trash,
        Page::Profile,
        Page::Sync,
        Page::Settings,
        Page::About,
    ];

    pub(crate) fn label(self) -> &'static str {
        match self {
            Page::Overview => "Overview",
            Page::Today => "Today",
            Page::Tasks => "Tasks",
            Page::Board => "Board",
            Page::Habits => "Habits",
            Page::Mood => "Mood",
            Page::Reading => "Reading",
            Page::Journeys => "Journeys",
            Page::Insights => "Insights",
            Page::Categories => "Categories",
            Page::Statuses => "Statuses",
            Page::Structure => "Structure",
            Page::Trash => "Trash",
            Page::Profile => "Profile",
            Page::Sync => "Sync",
            Page::Settings => "Settings",
            Page::About => "About",
        }
    }

    pub(crate) fn icon(self) -> &'static str {
        match self {
            Page::Overview => "grid",
            Page::Today => "sun",
            Page::Tasks => "list",
            Page::Board => "board",
            Page::Habits => "chart",
            Page::Mood => "smile",
            Page::Reading => "book",
            Page::Journeys => "route",
            Page::Insights => "trend",
            Page::Categories => "shapes",
            Page::Statuses => "flag",
            Page::Structure => "layers",
            Page::Trash => "trash",
            Page::Profile => "user",
            Page::Sync => "sync",
            Page::Settings => "settings",
            Page::About => "info",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum OrgKind {
    Profile,
    Workspace,
    Project,
}

impl OrgKind {
    pub(crate) fn noun(self) -> &'static str {
        match self {
            OrgKind::Profile => "profile",
            OrgKind::Workspace => "workspace",
            OrgKind::Project => "project",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum AuthMode {
    SignIn,
    SignUp,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum AuthField {
    Name,
    Email,
    Password,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum TaskFilter {
    All,
    Open,
    Settled,
}

impl TaskFilter {
    pub(crate) fn label(self) -> &'static str {
        match self {
            TaskFilter::All => "All",
            TaskFilter::Open => "Open",
            TaskFilter::Settled => "Settled",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum EditField {
    Title,
    Description,
    Notes,
    NewTags,
    Subtask,
    Minutes,
}

/// Which task or project the little time drawer is open for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct TimeTarget {
    pub task: Option<i64>,
    pub project: Option<i64>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum HabitField {
    Name,
    Unit,
    Goal,
    Step,
    Reminder,
    Note,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum HabitDateField {
    Year,
    Month,
    Day,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum ReadingField {
    Title,
    Url,
    Note,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum JourneyField {
    Title,
    Url,
    Note,
    Day,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum ProfileField {    Name,
    Email,
    OldPassword,
    NewPassword,
    CloudAccess,
    CloudRefresh,
    CloudClient,
    CloudSecret,
    SyncFolder,
    DavUrl,
    DavUser,
    DavPass,
}

pub(crate) struct HabitReminderDraft {
    pub time: String,
    pub focus: FocusHandle,
}

pub(crate) struct TaskReminderDraft {
    pub at: String,
    pub note: String,
    pub at_focus: FocusHandle,
    pub note_focus: FocusHandle,
}

#[derive(Clone)]
pub(crate) struct ChecklistItemDraft {
    pub key: usize,
    pub parent: Option<usize>,
    pub name: String,
}

pub(crate) struct HabitEditor {
    pub id: Option<i64>,
    pub name: String,
    pub unit: String,
    pub goal: String,
    pub step: String,
    pub tone: String,
    pub note: String,
    pub reminder: String,
    pub days: u8,
    pub grace_days: i64,
    /// Backfilled progress for a habit that does not exist yet.
    pub pending: HashMap<String, f64>,
    pub editing_day: Option<String>,
    pub day_input: String,
    pub calendar_offset: i32,
    pub date_year: String,
    pub date_month: String,
    pub date_day: String,
    pub category_id: Option<i64>,
    pub mode: String,
    pub checklist_target: Option<i64>,
    pub pending_target: Option<usize>,
    pub checklist_input: String,
    pub pending_items: Vec<ChecklistItemDraft>,
    pub next_pending_key: usize,
    pub reminders: Vec<HabitReminderDraft>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum MoodField {
    Search,
    Note,
    Svg,
}

pub(crate) struct MoodEditor {
    pub id: Option<i64>,
    pub key: String,
    pub note: String,
    pub svg: String,
    pub search: String,
    pub ts: String,
}

/// The task edit modal's draft. `id == None` means a brand-new task.
pub(crate) struct TaskEditor {
    pub id: Option<i64>,
    pub title: String,
    pub description: String,
    pub notes: String,
    pub status: Status,
    pub priority: TaskPriority,
    pub project_ids: Vec<i64>,
    pub tags: Vec<String>,
    pub new_tags: String,
    pub tags_open: bool,
    pub preview: bool,
    pub subtask: String,
    pub minutes: String,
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
    pub reminders: Vec<TaskReminderDraft>,
    pub error: Option<String>,
}

#[derive(Clone)]
pub(crate) struct CategoryForm {
    pub id: Option<i64>,
    pub name: String,
    pub icon: String,
    pub color: String,
    pub delete_confirm: bool,
    pub icon_search: String,
    pub icon_group: String,
}

#[derive(Clone)]
pub(crate) struct StatusForm {
    pub id: Option<i64>,
    pub name: String,
    pub glyph: String,
    pub icon: String,
    pub icon_search: String,
    pub icon_group: String,
    pub tone: String,
    pub group: StatusGroup,
    pub settled: bool,
    pub focus: FocusHandle,
    pub icon_focus: FocusHandle,
}

#[derive(Clone)]
pub(crate) struct AvatarCrop {
    pub source: std::path::PathBuf,
    pub width: u32,
    pub height: u32,
    pub zoom: f32,
    pub offset_x: f32,
    pub offset_y: f32,
    pub shape: String,
}

pub(crate) struct Lattice {
    pub(crate) db: Database,
    pub(crate) skin: Skin,
    pub(crate) logo: Arc<Image>,
    pub(crate) accent_key: String,
    pub(crate) account_avatar: Option<std::path::PathBuf>,
    pub(crate) avatar_shape: String,
    pub(crate) avatar_crop: Option<AvatarCrop>,
    pub(crate) avatar_pick_rx: Option<Receiver<Option<std::path::PathBuf>>>,
    pub(crate) _avatar_pick_task: Option<Task<()>>,
    pub(crate) view: Page,

    pub(crate) account: Option<Account>,
    pub(crate) accounts: Vec<Account>,
    pub(crate) auth_mode: AuthMode,
    pub(crate) auth_name: String,
    pub(crate) auth_email: String,
    pub(crate) auth_password: String,
    pub(crate) auth_field: AuthField,
    pub(crate) auth_error: Option<String>,
    pub(crate) auth_name_focus: FocusHandle,
    pub(crate) auth_email_focus: FocusHandle,
    pub(crate) auth_password_focus: FocusHandle,
    pub(crate) auth_focus_pending: bool,

    pub(crate) profile_name: String,
    pub(crate) profile_email: String,
    pub(crate) profile_old: String,
    pub(crate) profile_new: String,
    pub(crate) profile_error: Option<String>,
    pub(crate) profile_field: ProfileField,
    pub(crate) profile_name_focus: FocusHandle,
    pub(crate) profile_email_focus: FocusHandle,
    pub(crate) profile_old_focus: FocusHandle,
    pub(crate) profile_new_focus: FocusHandle,
    pub(crate) cloud_access_focus: FocusHandle,
    pub(crate) cloud_refresh_focus: FocusHandle,
    pub(crate) cloud_client_focus: FocusHandle,
    pub(crate) cloud_secret_focus: FocusHandle,
    pub(crate) sync_folder_focus: FocusHandle,
    pub(crate) sync_url_focus: FocusHandle,
    pub(crate) sync_user_focus: FocusHandle,
    pub(crate) sync_pass_focus: FocusHandle,

    pub(crate) snapshots: Vec<Snapshot>,
    pub(crate) cloud: CloudConfig,
    pub(crate) cloud_access: String,
    pub(crate) cloud_refresh: String,
    pub(crate) cloud_client: String,
    pub(crate) cloud_secret: String,
    pub(crate) cloud_note: Option<String>,
    pub(crate) available_update: Option<Update>,
    pub(crate) update_note: Option<String>,
    pub(crate) update_busy: bool,
    pub(crate) update_result: Arc<Mutex<Option<Result<Option<Update>, String>>>>,
    pub(crate) _update_task: Option<Task<()>>,
    pub(crate) bridge_rx: Option<Receiver<BridgeRequest>>,
    pub(crate) bridge_port: Option<u16>,
    pub(crate) bridge_token: String,
    pub(crate) bridge_note: Option<String>,

    pub(crate) reading_lists: Vec<ReadingList>,
    pub(crate) reading_items: Vec<ReadingItem>,
    pub(crate) categories: Vec<Category>,
    pub(crate) reminders: Vec<Reminder>,
    pub(crate) notifications: Vec<NotificationItem>,
    pub(crate) notifications_open: bool,
    pub(crate) palette_open: bool,
    pub(crate) palette_query: String,
    pub(crate) palette_index: usize,
    pub(crate) palette_focus: FocusHandle,
    pub(crate) quick_capture_open: bool,
    pub(crate) quick_capture_query: String,
    pub(crate) quick_capture_focus: FocusHandle,
    pub(crate) shortcuts_open: bool,
    pub(crate) shortcuts_focus: FocusHandle,
    pub(crate) category_form: Option<CategoryForm>,
    pub(crate) custom_statuses: Vec<CustomStatusDef>,
    pub(crate) status_form: Option<StatusForm>,
    pub(crate) category_name_focus: FocusHandle,
    pub(crate) category_icon_focus: FocusHandle,
    pub(crate) edits: HashMap<String, EditState>,
    pub(crate) drag_edit: Option<String>,
    pub(crate) habit_value_draft: HashMap<i64, String>,
    pub(crate) habit_value_focuses: HashMap<i64, FocusHandle>,
    pub(crate) habit_calendar_week: i64,
    pub(crate) habit_calendar_anchor: Option<String>,
    pub(crate) habit_calendar_picker_open: bool,
    pub(crate) habit_calendar_picker_month: String,
    pub(crate) habit_calendar_picker_jump: bool,
    pub(crate) habit_calendar_picker_year: String,
    pub(crate) habit_calendar_picker_year_focus: FocusHandle,
    pub(crate) habit_calendar_edit: Option<(i64, String)>,
    pub(crate) habit_calendar_value: String,
    pub(crate) habit_calendar_focus: FocusHandle,
    pub(crate) habit_value_subs: HashMap<i64, Subscription>,
    pub(crate) reading_list: Option<i64>,
    pub(crate) reading_list_form: Option<String>,
    pub(crate) reading_list_focus: FocusHandle,
    pub(crate) reading_title: String,
    pub(crate) reading_url: String,
    pub(crate) reading_note: String,
    pub(crate) reading_open: bool,
    pub(crate) reading_field: ReadingField,
    pub(crate) reading_title_focus: FocusHandle,
    pub(crate) reading_url_focus: FocusHandle,
    pub(crate) reading_note_focus: FocusHandle,
    pub(crate) reading_note_edit: Option<(i64, String)>,
    pub(crate) reading_note_edit_focus: FocusHandle,
    pub(crate) templates: Vec<TaskTemplate>,
    pub(crate) bulk_mode: bool,
    pub(crate) bulk_selected: HashSet<i64>,
    pub(crate) bulk_undo: Option<Vec<(i64, Status, TaskPriority, String)>>,
    pub(crate) saved_views: Vec<SavedView>,
    pub(crate) saved_view_form: Option<String>,
    pub(crate) saved_view_focus: FocusHandle,
    pub(crate) reviews: Vec<ReviewEntry>,
    pub(crate) review_open: bool,
    pub(crate) review_note: String,
    pub(crate) review_focus: FocusHandle,
    pub(crate) overview_widgets: bool,
    pub(crate) automations_open: bool,
    pub(crate) automation_rules: HashMap<String, bool>,
    pub(crate) automation_focus: FocusHandle,

    pub(crate) journeys: Vec<Journey>,
    pub(crate) journey_entries: Vec<JourneyEntry>,
    pub(crate) journey: Option<i64>,
    pub(crate) journey_form: Option<String>,
    pub(crate) journey_form_focus: FocusHandle,
    pub(crate) entry_title: String,
    pub(crate) entry_url: String,
    pub(crate) entry_note: String,
    pub(crate) entry_day: String,
    pub(crate) entry_open: bool,
    pub(crate) entry_field: JourneyField,
    pub(crate) entry_title_focus: FocusHandle,
    pub(crate) entry_url_focus: FocusHandle,
    pub(crate) entry_note_focus: FocusHandle,
    pub(crate) entry_day_focus: FocusHandle,
    pub(crate) pinned_first: bool,

    pub(crate) sync: SyncConfig,
    pub(crate) sync_folder: String,
    pub(crate) sync_url: String,
    pub(crate) sync_user: String,
    pub(crate) sync_pass: String,
    pub(crate) sync_note: Option<String>,

    pub(crate) tasks: Vec<TaskItem>,
    pub(crate) habits: Vec<Habit>,
    pub(crate) logs: Vec<HabitLog>,
    pub(crate) habit_skips: HashSet<(i64, String)>,
    pub(crate) pauses: Vec<HabitPause>,
    pub(crate) moods: Vec<MoodEntry>,
    pub(crate) trash: Vec<TrashItem>,

    pub(crate) profiles: Vec<Profile>,
    pub(crate) workspaces: Vec<Workspace>,
    pub(crate) projects: Vec<Project>,
    pub(crate) active_profile: Option<i64>,
    pub(crate) active_workspace: Option<i64>,

    pub(crate) filter: TaskFilter,
    pub(crate) project_filter: Option<i64>,
    pub(crate) priority_filter: Option<TaskPriority>,
    pub(crate) tag_filter: HashSet<String>,

    pub(crate) org_form: Option<(OrgKind, String)>,
    pub(crate) org_focus: FocusHandle,
    pub(crate) rename_form: Option<(OrgKind, i64, String)>,
    pub(crate) rename_focus: FocusHandle,

    pub(crate) composer: String,
    pub(crate) composer_parent: Option<i64>,
    pub(crate) composer_focus: FocusHandle,

    pub(crate) search_open: bool,
    pub(crate) search: String,
    pub(crate) search_focus: FocusHandle,

    pub(crate) habit_form_open: bool,
    pub(crate) habit_form: String,
    pub(crate) habit_focus: FocusHandle,
    pub(crate) habit_editor: Option<HabitEditor>,
    pub(crate) habit_field: HabitField,
    pub(crate) habit_name_focus: FocusHandle,
    pub(crate) habit_unit_focus: FocusHandle,
    pub(crate) habit_goal_focus: FocusHandle,
    pub(crate) habit_step_focus: FocusHandle,
    pub(crate) habit_reminder_focus: FocusHandle,
    pub(crate) habit_note_focus: FocusHandle,
    pub(crate) habit_day_focus: FocusHandle,
    pub(crate) habit_date_year_focus: FocusHandle,
    pub(crate) habit_date_month_focus: FocusHandle,
    pub(crate) habit_date_day_focus: FocusHandle,
    pub(crate) habit_editor_focus: FocusHandle,
    pub(crate) habit_checklist_focus: FocusHandle,

    pub(crate) mood_note: String,
    pub(crate) mood_svg: String,
    pub(crate) mood_focus: FocusHandle,
    pub(crate) svg_focus: FocusHandle,
    pub(crate) mood_editor: Option<MoodEditor>,
    pub(crate) mood_field: MoodField,
    pub(crate) mood_search_focus: FocusHandle,
    pub(crate) mood_edit_note_focus: FocusHandle,
    pub(crate) mood_edit_svg_focus: FocusHandle,
    pub(crate) mood_editor_focus: FocusHandle,

    pub(crate) picker: Option<i64>,
    pub(crate) expanded_tasks: HashSet<i64>,
    pub(crate) board_new_open: bool,
    pub(crate) toast: Option<String>,
    pub(crate) toast_gen: u64,
    pub(crate) org_scroll: ScrollHandle,
    pub(crate) main_scroll: ScrollHandle,
    pub(crate) _toast_task: Option<Task<()>>,

    // board
    pub(crate) board_columns: Vec<Status>,
    pub(crate) board_add_open: bool,
    pub(crate) kanban_add: Option<Status>,
    pub(crate) kanban_composer: String,
    pub(crate) kanban_focus: FocusHandle,
    pub(crate) drag_task: Option<i64>,
    pub(crate) column_edit: Option<Status>,
    pub(crate) column_move: Option<i64>,
    pub(crate) column_focus: FocusHandle,

    // time tracking
    pub(crate) time: Vec<TimeEntry>,
    pub(crate) time_edit: Option<TimeTarget>,
    pub(crate) time_minutes: String,
    pub(crate) time_focus: FocusHandle,
    pub(crate) _tick_task: Option<Task<()>>,
    pub(crate) _reminder_task: Option<Task<()>>,

    // task editor modal
    pub(crate) editor: Option<TaskEditor>,
    pub(crate) editor_field: EditField,
    pub(crate) editor_title_focus: FocusHandle,
    pub(crate) editor_desc_focus: FocusHandle,
    pub(crate) editor_notes_focus: FocusHandle,
    pub(crate) editor_tags_focus: FocusHandle,
    pub(crate) editor_subtask_focus: FocusHandle,
    pub(crate) editor_minutes_focus: FocusHandle,
    pub(crate) editor_due_focus: FocusHandle,
    pub(crate) editor_start_focus: FocusHandle,
}

impl Lattice {
    pub(crate) fn new(cx: &mut Context<Self>) -> Self {
        let db = Database::open().expect("lattice: could not open the local database");
        let skin = db
            .get_setting("skin")
            .map(|s| Skin::from_key(&s))
            .unwrap_or(Skin::Organico);
        let accounts = db.load_accounts().unwrap_or_default();
        let account = db
            .get_setting("session")
            .and_then(|s| s.parse::<i64>().ok())
            .and_then(|id| db.account_by_id(id).ok().flatten());
        let sync = db
            .get_setting("sync")
            .and_then(|s| serde_json::from_str::<SyncConfig>(&s).ok())
            .unwrap_or_default();
        let snapshots = db.list_snapshots();
        let cloud = db
            .get_setting("cloud")
            .and_then(|s| serde_json::from_str::<CloudConfig>(&s).ok())
            .unwrap_or_default();
        let mut this = Self {
            db,
            skin,
            logo: Arc::new(Image::from_bytes(
                ImageFormat::Png,
                include_bytes!("../assets/brand/logo_lattice.png").to_vec(),
            )),
            accent_key: "skin".into(),
            account_avatar: None,
            avatar_shape: "circle".into(),
            avatar_crop: None,
            avatar_pick_rx: None,
            _avatar_pick_task: None,
            view: Page::Overview,
            account,
            accounts,
            auth_mode: AuthMode::SignIn,
            auth_name: String::new(),
            auth_email: String::new(),
            auth_password: String::new(),
            auth_field: AuthField::Email,
            auth_error: None,
            auth_focus_pending: true,
            profile_name: String::new(),
            profile_email: String::new(),
            profile_old: String::new(),
            profile_new: String::new(),
            profile_error: None,
            profile_field: ProfileField::Name,
            profile_name_focus: cx.focus_handle(),
            profile_email_focus: cx.focus_handle(),
            profile_old_focus: cx.focus_handle(),
            profile_new_focus: cx.focus_handle(),
            cloud_access_focus: cx.focus_handle(),
            cloud_refresh_focus: cx.focus_handle(),
            cloud_client_focus: cx.focus_handle(),
            cloud_secret_focus: cx.focus_handle(),
            sync_folder_focus: cx.focus_handle(),
            sync_url_focus: cx.focus_handle(),
            sync_user_focus: cx.focus_handle(),
            sync_pass_focus: cx.focus_handle(),
            snapshots,
            cloud_access: cloud.access_token.clone(),
            cloud_refresh: cloud.refresh_token.clone(),
            cloud_client: cloud.client_id.clone(),
            cloud_secret: cloud.client_secret.clone(),
            cloud_note: None,
            cloud,
            available_update: None,
            update_note: None,
            update_busy: false,
            update_result: Arc::new(Mutex::new(None)),
            _update_task: None,
            bridge_rx: None,
            bridge_port: None,
            bridge_token: String::new(),
            bridge_note: None,
            reading_lists: Vec::new(),
            reading_items: Vec::new(),
            categories: Vec::new(),
            reminders: Vec::new(),
            notifications: Vec::new(),
            notifications_open: false,
            palette_open: false,
            palette_query: String::new(),
            palette_index: 0,
            palette_focus: cx.focus_handle(),
            quick_capture_open: false,
            quick_capture_query: String::new(),
            quick_capture_focus: cx.focus_handle(),
            shortcuts_open: false,
            shortcuts_focus: cx.focus_handle(),
            category_form: None,
            custom_statuses: Vec::new(),
            status_form: None,
            category_name_focus: cx.focus_handle(),
            category_icon_focus: cx.focus_handle(),
            edits: HashMap::new(),
            drag_edit: None,
            habit_value_draft: HashMap::new(),
            habit_value_focuses: HashMap::new(),
            habit_calendar_week: 0,
            habit_calendar_anchor: None,
            habit_calendar_picker_open: false,
            habit_calendar_picker_month: String::new(),
            habit_calendar_picker_jump: false,
            habit_calendar_picker_year: String::new(),
            habit_calendar_picker_year_focus: cx.focus_handle(),
            habit_calendar_edit: None,
            habit_calendar_value: String::new(),
            habit_calendar_focus: cx.focus_handle(),
            habit_value_subs: HashMap::new(),
            reading_list: None,
            reading_list_form: None,
            reading_list_focus: cx.focus_handle(),
            reading_title: String::new(),
            reading_url: String::new(),
            reading_note: String::new(),
            reading_open: false,
            reading_field: ReadingField::Title,
            reading_title_focus: cx.focus_handle(),
            reading_url_focus: cx.focus_handle(),
            reading_note_focus: cx.focus_handle(),
            reading_note_edit: None,
            reading_note_edit_focus: cx.focus_handle(),
            templates: Vec::new(),
            bulk_mode: false,
            bulk_selected: HashSet::new(),
            bulk_undo: None,
            saved_views: Vec::new(),
            saved_view_form: None,
            saved_view_focus: cx.focus_handle(),
            reviews: Vec::new(),
            review_open: false,
            review_note: String::new(),
            review_focus: cx.focus_handle(),
            overview_widgets: true,
            automations_open: false,
            automation_rules: HashMap::new(),
            automation_focus: cx.focus_handle(),
            journeys: Vec::new(),
            journey_entries: Vec::new(),
            journey: None,
            journey_form: None,
            journey_form_focus: cx.focus_handle(),
            entry_title: String::new(),
            entry_url: String::new(),
            entry_note: String::new(),
            entry_day: Local::now().format("%Y-%m-%d").to_string(),
            entry_open: false,
            entry_field: JourneyField::Title,
            entry_title_focus: cx.focus_handle(),
            entry_url_focus: cx.focus_handle(),
            entry_note_focus: cx.focus_handle(),
            entry_day_focus: cx.focus_handle(),
            pinned_first: true,
            sync: sync.clone(),
            sync_folder: sync.folder.clone(),
            sync_url: sync.dav_url.clone(),
            sync_user: sync.dav_user.clone(),
            sync_pass: sync.dav_pass.clone(),
            sync_note: None,
            auth_name_focus: cx.focus_handle(),
            auth_email_focus: cx.focus_handle(),
            auth_password_focus: cx.focus_handle(),
            tasks: Vec::new(),
            habits: Vec::new(),
            logs: Vec::new(),
            habit_skips: HashSet::new(),
            pauses: Vec::new(),
            moods: Vec::new(),
            trash: Vec::new(),
            profiles: Vec::new(),
            workspaces: Vec::new(),
            projects: Vec::new(),
            active_profile: None,
            active_workspace: None,
            filter: TaskFilter::All,
            project_filter: None,
            priority_filter: None,
            tag_filter: HashSet::new(),
            org_form: None,
            org_focus: cx.focus_handle(),
            rename_form: None,
            rename_focus: cx.focus_handle(),
            composer: String::new(),
            composer_parent: None,
            composer_focus: cx.focus_handle(),
            search_open: false,
            search: String::new(),
            search_focus: cx.focus_handle(),
            habit_form_open: false,
            habit_form: String::new(),
            habit_focus: cx.focus_handle(),
            habit_editor: None,
            habit_field: HabitField::Name,
            habit_name_focus: cx.focus_handle(),
            habit_unit_focus: cx.focus_handle(),
            habit_goal_focus: cx.focus_handle(),
            habit_step_focus: cx.focus_handle(),
            habit_reminder_focus: cx.focus_handle(),
            habit_note_focus: cx.focus_handle(),
            habit_day_focus: cx.focus_handle(),
            habit_date_year_focus: cx.focus_handle(),
            habit_date_month_focus: cx.focus_handle(),
            habit_date_day_focus: cx.focus_handle(),
            habit_editor_focus: cx.focus_handle(),
            habit_checklist_focus: cx.focus_handle(),
            mood_note: String::new(),
            mood_svg: String::new(),
            mood_focus: cx.focus_handle(),
            svg_focus: cx.focus_handle(),
            mood_editor: None,
            mood_field: MoodField::Search,
            mood_search_focus: cx.focus_handle(),
            mood_edit_note_focus: cx.focus_handle(),
            mood_edit_svg_focus: cx.focus_handle(),
            mood_editor_focus: cx.focus_handle(),
            picker: None,
            expanded_tasks: HashSet::new(),
            board_new_open: false,
            toast: None,
            toast_gen: 0,
            org_scroll: ScrollHandle::new(),
            main_scroll: ScrollHandle::new(),
            _toast_task: None,
            board_columns: Vec::new(),
            board_add_open: false,
            kanban_add: None,
            kanban_composer: String::new(),
            kanban_focus: cx.focus_handle(),
            drag_task: None,
            column_edit: None,
            column_move: None,
            column_focus: cx.focus_handle(),
            time: Vec::new(),
            time_edit: None,
            time_minutes: String::new(),
            time_focus: cx.focus_handle(),
            _tick_task: None,
            _reminder_task: None,
            editor: None,
            editor_field: EditField::Title,
            editor_title_focus: cx.focus_handle(),
            editor_desc_focus: cx.focus_handle(),
            editor_notes_focus: cx.focus_handle(),
            editor_tags_focus: cx.focus_handle(),
            editor_subtask_focus: cx.focus_handle(),
            editor_minutes_focus: cx.focus_handle(),
            editor_due_focus: cx.focus_handle(),
            editor_start_focus: cx.focus_handle(),
        };
        cx.bind_keys([
            KeyBinding::new("ctrl-k", OpenCommandPalette, None),
            KeyBinding::new("ctrl-shift-space", OpenQuickCapture, None),
            KeyBinding::new("f1", ShowShortcuts, None),
            KeyBinding::new("ctrl-/", ShowShortcuts, None),
            KeyBinding::new("alt-1", NavOverview, None),
            KeyBinding::new("alt-2", NavToday, None),
            KeyBinding::new("alt-3", NavTasks, None),
            KeyBinding::new("alt-4", NavBoard, None),
            KeyBinding::new("alt-5", NavHabits, None),
            KeyBinding::new("alt-6", NavMood, None),
            KeyBinding::new("alt-7", NavReading, None),
            KeyBinding::new("alt-8", NavJourneys, None),
            KeyBinding::new("alt-9", NavInsights, None),
        ]);
        this.reload();
        this.check_reminders(cx);
        this.ensure_reminder_ticker(cx);
        this.ensure_update_ticker(cx);
        this.ensure_bridge();
        if let Ok(page) = std::env::var("LATTICE_PAGE") {
            this.view = match page.as_str() {
                "today" => Page::Today,
                "tasks" => Page::Tasks,
                "board" => Page::Board,
                "habits" => Page::Habits,
                "mood" => Page::Mood,
                "reading" => Page::Reading,
                "journeys" => Page::Journeys,
                "insights" => Page::Insights,
                "statuses" => Page::Statuses,
                "structure" => Page::Structure,
                "trash" => Page::Trash,
                "profile" => Page::Profile,
                "sync" => Page::Sync,
                "settings" => Page::Settings,
                "about" => Page::About,
                _ => Page::Overview,
            };
            if this.view == Page::Profile {
                this.open_profile(cx);
            }
            if this.view == Page::Sync {
                this.snapshots = this.db.list_snapshots();
                this.sync_folder = if this.sync.folder.is_empty() {
                    this.sync.default_folder().unwrap_or_default()
                } else {
                    this.sync.folder.clone()
                };
                this.sync_url = this.sync.dav_url.clone();
                this.sync_user = this.sync.dav_user.clone();
                this.sync_pass = this.sync.dav_pass.clone();
            }
        }
        let today = Local::now().format("%Y-%m-%d").to_string();
        if this.db.get_setting("update_checked").as_deref() != Some(today.as_str()) {
            this.db.set_setting("update_checked", &today);
            this.check_for_updates(cx);
        }
        this
    }

    pub(crate) fn reload(&mut self) {
        let Some(account) = self.account.as_ref().map(|a| a.id) else {
            self.tasks.clear();
            self.habits.clear();
            self.logs.clear();
            self.habit_skips.clear();
            self.pauses.clear();
            self.moods.clear();
            self.trash.clear();
            self.profiles.clear();
            self.workspaces.clear();
            self.projects.clear();
            self.custom_statuses.clear();
            self.notifications.clear();
            self.notifications_open = false;
            self.templates.clear();
            self.bulk_mode = false;
            self.bulk_selected.clear();
            self.bulk_undo = None;
            self.saved_views.clear();
            self.saved_view_form = None;
            self.reviews.clear();
            self.review_open = false;
            self.review_note.clear();
            self.automations_open = false;
            self.automation_rules.clear();
            crate::model::set_custom_statuses(Vec::new());
            self.board_columns.clear();
            self.time.clear();
            self.reminders.clear();
            self.active_profile = None;
            self.active_workspace = None;
            return;
        };

        self.tasks = self.db.load_tasks(account).unwrap_or_default();
        self.templates = self.db.task_templates(account).unwrap_or_default();
        self.saved_views = self.db.saved_views(account).unwrap_or_default();
        self.reviews = self.db.reviews(account).unwrap_or_default();
        self.automation_rules = self
            .db
            .automation_rules(account)
            .unwrap_or_default()
            .into_iter()
            .collect();
        self.overview_widgets = self
            .db
            .get_setting(&format!("overview_widgets_{account}"))
            .map(|value| value != "0")
            .unwrap_or(true);
        self.habits = self.db.load_habits(account).unwrap_or_default();
        self.logs = self.db.load_logs().unwrap_or_default();
        self.habit_skips = self
            .db
            .load_habit_skips(account)
            .unwrap_or_default()
            .into_iter()
            .collect();
        self.pauses = self.db.load_pauses(account).unwrap_or_default();
        self.moods = self.db.load_moods(account).unwrap_or_default();
        self.trash = self.db.load_trash(account).unwrap_or_default();
        self.custom_statuses = self.db.load_custom_statuses(account).unwrap_or_default();
        crate::model::set_custom_statuses(self.custom_statuses.clone());
        self.board_columns = self.db.load_board_columns(account).unwrap_or_default();
        self.time = self.db.load_time(account).unwrap_or_default();
        self.reminders = self.db.load_reminders(account).unwrap_or_default();
        self.notifications = self.db.load_notifications(account).unwrap_or_default();
        self.pinned_first = self.db.pinned_first();
        let _ = self.db.ensure_categories(account);
        self.categories = self.db.categories(account).unwrap_or_default();
        self.accent_key = self
            .db
            .get_setting(&format!("accent_{account}"))
            .unwrap_or_else(|| "skin".into());
        self.account_avatar = self.db.account_avatar(account);
        self.avatar_shape = self
            .db
            .get_setting(&format!("avatar_shape_{account}"))
            .unwrap_or_else(|| "circle".into());
        self.reading_lists = self.db.reading_lists(account).unwrap_or_default();
        if self.reading_lists.is_empty() {
            let _ = self.db.ensure_reading_list(account);
            self.reading_lists = self.db.reading_lists(account).unwrap_or_default();
        }
        if self
            .reading_list
            .map(|id| !self.reading_lists.iter().any(|l| l.id == id))
            .unwrap_or(true)
        {
            self.reading_list = self.reading_lists.first().map(|l| l.id);
        }
        self.reading_items = self
            .db
            .reading_items(account, self.reading_list)
            .unwrap_or_default();
        self.journeys = self.db.journeys(account).unwrap_or_default();
        if self
            .journey
            .map(|id| !self.journeys.iter().any(|j| j.id == id))
            .unwrap_or(true)
        {
            self.journey = self.journeys.first().map(|j| j.id);
        }
        self.journey_entries = self
            .db
            .journey_entries(account, self.journey)
            .unwrap_or_default();
        if let Ok((profiles, workspaces, projects)) = self.db.load_org(account) {
            self.profiles = profiles;
            self.workspaces = workspaces;
            self.projects = projects;
        }
        if self
            .active_profile
            .map(|id| !self.profiles.iter().any(|p| p.id == id))
            .unwrap_or(true)
        {
            self.active_profile = self
                .profiles
                .iter()
                .find(|p| p.is_default)
                .or_else(|| self.profiles.first())
                .map(|p| p.id);
        }
        if self
            .active_workspace
            .map(|id| !self.workspaces.iter().any(|w| w.id == id))
            .unwrap_or(true)
        {
            self.active_workspace = self
                .workspaces
                .iter()
                .find(|w| {
                    self.active_profile
                        .map(|p| w.profile_ids.contains(&p))
                        .unwrap_or(false)
                })
                .map(|w| w.id);
        }
        let _ = self.db.rebuild_search_index(account);
    }

    pub(crate) fn pal(&self) -> crate::theme::Palette {
        let mut palette = self.skin.pal();
        if let Some((light, dark)) = crate::theme::accent_colors(&self.accent_key) {
            let base = if palette.diamond { dark } else { light };
            palette.accent = base;
            palette.accent_2 = crate::theme::mix(base, palette.text, 0.18);
            palette.accent_dim = crate::theme::mix(base, palette.bg, 0.42);
            palette.accent_soft = crate::theme::mix(base, palette.bg, 0.62);
            palette.accent_bg = crate::theme::mix(base, palette.bg, 0.90);
            palette.on_accent = if palette.diamond {
                palette.bg
            } else {
                0xFFF7F0
            };
        }
        palette
    }

    pub(crate) fn flash(&mut self, msg: impl Into<String>, cx: &mut Context<Self>) {
        let msg = msg.into();
        let kind = if msg.starts_with("Reminder · ") {
            "reminder"
        } else {
            "toast"
        };
        if let Some(account) = self.account.as_ref().map(|a| a.id) {
            let at = Local::now().format("%Y-%m-%d %H:%M").to_string();
            if let Ok(id) = self.db.add_notification(account, kind, &msg, &at) {
                self.notifications.insert(
                    0,
                    NotificationItem {
                        id,
                        kind: kind.to_string(),
                        text: msg.clone(),
                        at,
                        read: false,
                    },
                );
                if self.notifications.len() > 300 {
                    self.notifications.truncate(300);
                }
            }
        }
        self.toast = Some(msg);
        self.toast_gen = self.toast_gen.wrapping_add(1);
        let stamp = self.toast_gen;
        self._toast_task = Some(cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(std::time::Duration::from_millis(2400))
                .await;
            let _ = this.update(cx, |state, cx| {
                if state.toast_gen == stamp {
                    state.toast = None;
                    cx.notify();
                }
            });
        }));
    }

    // ------------------------------------------------------------- mutations

    pub(crate) fn toggle_skin(&mut self, cx: &mut Context<Self>) {
        self.skin = self.skin.next();
        self.db.set_setting("skin", self.skin.key());
        cx.notify();
    }

    pub(crate) fn unread_notifications(&self) -> usize {
        self.notifications.iter().filter(|n| !n.read).count()
    }

    pub(crate) fn mark_notifications_read(&mut self, cx: &mut Context<Self>) {
        if let Some(account) = self.account.as_ref().map(|a| a.id) {
            let _ = self.db.mark_notifications_read(account);
        }
        for note in self.notifications.iter_mut() {
            note.read = true;
        }
        cx.notify();
    }

    pub(crate) fn open_notifications(&mut self, cx: &mut Context<Self>) {
        self.notifications_open = true;
        self.mark_notifications_read(cx);
    }

    pub(crate) fn close_notifications(&mut self, cx: &mut Context<Self>) {
        self.notifications_open = false;
        cx.notify();
    }

    pub(crate) fn clear_notifications(&mut self, cx: &mut Context<Self>) {
        if let Some(account) = self.account.as_ref().map(|a| a.id) {
            let _ = self.db.clear_notifications(account);
        }
        self.notifications.clear();
        cx.notify();
    }

    fn overlay_blocked(&self) -> bool {
        self.editor.is_some()
            || self.habit_editor.is_some()
            || self.mood_editor.is_some()
            || self.category_form.is_some()
            || self.status_form.is_some()
            || self.avatar_crop.is_some()
            || self.column_edit.is_some()
            || self.column_move.is_some()
            || self.review_open
            || self.automations_open
    }

    pub(crate) fn open_palette(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.overlay_blocked() || self.quick_capture_open || self.shortcuts_open {
            return;
        }
        self.palette_open = true;
        self.palette_query.clear();
        self.palette_index = 0;
        self.palette_focus.focus(window, cx);
        cx.notify();
    }

    pub(crate) fn close_palette(&mut self, cx: &mut Context<Self>) {
        self.palette_open = false;
        cx.notify();
    }

    pub(crate) fn open_quick_capture(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.overlay_blocked() || self.palette_open || self.shortcuts_open {
            return;
        }
        self.quick_capture_open = true;
        self.quick_capture_query.clear();
        self.quick_capture_focus.focus(window, cx);
        cx.notify();
    }

    pub(crate) fn close_quick_capture(&mut self, cx: &mut Context<Self>) {
        self.quick_capture_open = false;
        self.quick_capture_query.clear();
        cx.notify();
    }

    pub(crate) fn quick_capture_submit(&mut self, cx: &mut Context<Self>) {
        let raw = self.quick_capture_query.trim().to_string();
        if raw.is_empty() {
            return;
        }
        let Some(parsed) = crate::views::quick_capture::parse_quick_capture(&raw, &self.projects)
        else {
            self.flash(
                "Add a title — #tags, !p1 and @project are optional".to_string(),
                cx,
            );
            return;
        };
        let projects: Vec<i64> = if !parsed.project_ids.is_empty() {
            parsed.project_ids.clone()
        } else {
            self.workspace_projects()
                .first()
                .map(|p| p.id)
                .or_else(|| self.profile_projects().first().map(|p| p.id))
                .map(|id| vec![id])
                .unwrap_or_default()
        };
        let Some(account) = self.account.as_ref().map(|a| a.id) else {
            return;
        };
        match self.db.insert_task(
            account,
            None,
            &projects,
            &parsed.title,
            parsed.priority,
            &parsed.tags,
        ) {
            Ok(id) => {
                if !parsed.due_date.is_empty() || !parsed.start_date.is_empty() {
                    let _ = self
                        .db
                        .set_task_planning(id, &parsed.due_date, &parsed.start_date);
                }
                self.quick_capture_query.clear();
                self.quick_capture_open = false;
                self.reload();
                self.flash(format!("Captured · #{id}"), cx);
            }
            Err(err) => self.flash(format!("Could not capture: {err}"), cx),
        }
        cx.notify();
    }

    pub(crate) fn open_shortcuts(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.overlay_blocked() {
            return;
        }
        self.palette_open = false;
        self.quick_capture_open = false;
        self.shortcuts_open = true;
        self.shortcuts_focus.focus(window, cx);
        cx.notify();
    }

    pub(crate) fn close_shortcuts(&mut self, cx: &mut Context<Self>) {
        self.shortcuts_open = false;
        cx.notify();
    }

    pub(crate) fn palette_move(&mut self, delta: i32, cx: &mut Context<Self>) {
        let count = self.palette_results().len();
        if count == 0 {
            self.palette_index = 0;
        } else {
            let current = self.palette_index.min(count - 1) as i32;
            self.palette_index = (current + delta).rem_euclid(count as i32) as usize;
        }
        cx.notify();
    }

    pub(crate) fn palette_run(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let results = self.palette_results();
        let Some(item) = results
            .get(self.palette_index.min(results.len().saturating_sub(1)))
            .cloned()
        else {
            return;
        };
        self.palette_open = false;
        self.run_palette_action(item.action, window, cx);
        cx.notify();
    }

    pub(crate) fn go(&mut self, view: Page, cx: &mut Context<Self>) {
        self.view = view;
        self.picker = None;
        self.board_new_open = false;
        self.palette_open = false;
        if view != Page::Habits {
            self.habit_calendar_picker_open = false;
        }
        self.kanban_add = None;
        self.drag_task = None;
        self.time_edit = None;
        self.column_edit = None;
        self.column_move = None;
        self.main_scroll.set_offset(point(px(0.), px(0.)));
        if view == Page::Board {
            self.filter = TaskFilter::All;
        }
        if view == Page::Profile {
            self.open_profile(cx);
            return;
        }
        if view == Page::Sync {
            self.snapshots = self.db.list_snapshots();
            self.sync_folder = if self.sync.folder.is_empty() {
                self.sync.default_folder().unwrap_or_default()
            } else {
                self.sync.folder.clone()
            };
            self.sync_url = self.sync.dav_url.clone();
            self.sync_user = self.sync.dav_user.clone();
            self.sync_pass = self.sync.dav_pass.clone();
        }
        cx.notify();
    }

    // ------------------------------------------------------------------ auth

    pub(crate) fn auth_handle(&self, field: AuthField) -> &FocusHandle {
        match field {
            AuthField::Name => &self.auth_name_focus,
            AuthField::Email => &self.auth_email_focus,
            AuthField::Password => &self.auth_password_focus,
        }
    }

    pub(crate) fn auth_focus(&mut self, field: AuthField, window: &mut Window, cx: &mut Context<Self>) {
        self.auth_field = field;
        let handle = self.auth_handle(field).clone();
        handle.focus(window, cx);
        cx.notify();
    }

    pub(crate) fn auth_field_value(&self, field: AuthField) -> String {
        match field {
            AuthField::Name => self.auth_name.clone(),
            AuthField::Email => self.auth_email.clone(),
            AuthField::Password => self.auth_password.clone(),
        }
    }

    pub(crate) fn auth_set(&mut self, field: AuthField, value: String) {
        match field {
            AuthField::Name => self.auth_name = value,
            AuthField::Email => self.auth_email = value,
            AuthField::Password => self.auth_password = value,
        }
    }

    pub(crate) fn auth_next(&mut self) -> AuthField {
        match self.auth_field {
            AuthField::Name => AuthField::Email,
            _ => AuthField::Password,
        }
    }

    pub(crate) fn set_auth_field(&mut self, field: AuthField, cx: &mut Context<Self>) {
        self.auth_field = field;
        self.auth_focus_pending = true;
        cx.notify();
    }

    pub(crate) fn set_auth_mode(&mut self, mode: AuthMode, cx: &mut Context<Self>) {
        self.auth_mode = mode;
        self.auth_error = None;
        self.auth_field = if mode == AuthMode::SignUp {
            AuthField::Name
        } else {
            AuthField::Email
        };
        self.auth_focus_pending = true;
        cx.notify();
    }

    pub(crate) fn submit_auth(&mut self, cx: &mut Context<Self>) {
        let email = self.auth_email.trim().to_string();
        let password = self.auth_password.clone();
        let name = self.auth_name.trim().to_string();
        if self.auth_mode == AuthMode::SignUp && name.is_empty() {
            self.auth_field = AuthField::Name;
            self.auth_error = None;
            cx.notify();
            return;
        }
        if email.is_empty() {
            self.auth_field = AuthField::Email;
            self.auth_error = None;
            cx.notify();
            return;
        }
        if password.is_empty() {
            self.auth_field = AuthField::Password;
            self.auth_error = None;
            cx.notify();
            return;
        }
        let result = match self.auth_mode {
            AuthMode::SignIn => self.db.verify_account(&email, &password),
            AuthMode::SignUp => {
                if name.is_empty() {
                    self.auth_error = Some("What should we call you?".into());
                    cx.notify();
                    return;
                }
                if password.len() < 4 {
                    self.auth_error = Some("Use at least four characters.".into());
                    cx.notify();
                    return;
                }
                if self.accounts.iter().any(|a| a.email.eq_ignore_ascii_case(&email)) {
                    self.auth_error = Some("That email already has a ledger.".into());
                    cx.notify();
                    return;
                }
                self.db
                    .create_account(&name, &email, &password)
                    .map(Some)
            }
        };
        match result {
            Ok(Some(account)) => {
                self.accounts = self.db.load_accounts().unwrap_or_default();
                self.enter_account(account, cx);
            }
            Ok(None) => {
                self.auth_error = Some("That email and password do not match.".into());
                cx.notify();
            }
            Err(err) => {
                self.auth_error = Some(format!("{err}"));
                cx.notify();
            }
        }
    }

    pub(crate) fn enter_account(&mut self, account: Account, cx: &mut Context<Self>) {
        self.db.set_setting("session", &account.id.to_string());
        self.account = Some(account);
        self.auth_password.clear();
        self.auth_error = None;
        self.profiles.clear();
        self.workspaces.clear();
        self.active_profile = None;
        self.active_workspace = None;
        self.project_filter = None;
        self.priority_filter = None;
        self.tag_filter.clear();
        self.filter = TaskFilter::All;
        self.view = Page::Overview;
        self.org_scroll.set_offset(point(px(0.), px(0.)));
        self.reload();
        cx.notify();
    }

    pub(crate) fn sign_out(&mut self, cx: &mut Context<Self>) {
        self.db.set_setting("session", "");
        self.account = None;
        self.tasks.clear();
        self.habits.clear();
        self.logs.clear();
        self.moods.clear();
        self.trash.clear();
        self.profiles.clear();
        self.workspaces.clear();
        self.projects.clear();
        self.active_profile = None;
        self.active_workspace = None;
        self.project_filter = None;
        self.priority_filter = None;
        self.tag_filter.clear();
        self.filter = TaskFilter::All;
        self.view = Page::Today;
        self.auth_mode = AuthMode::SignIn;
        self.auth_email.clear();
        self.auth_password.clear();
        self.auth_error = None;
        self.auth_field = AuthField::Email;
        self.auth_focus_pending = true;
        self.org_scroll.set_offset(point(px(0.), px(0.)));
        cx.notify();
    }

    pub(crate) fn pick_account(&mut self, email: &str, cx: &mut Context<Self>) {
        self.auth_mode = AuthMode::SignIn;
        self.auth_email = email.to_string();
        self.auth_password.clear();
        self.auth_error = None;
        self.auth_field = AuthField::Password;
        self.auth_focus_pending = true;
        cx.notify();
    }

    // -------------------------------------------------------------------- org

    pub(crate) fn begin_create(&mut self, kind: OrgKind, window: &mut Window, cx: &mut Context<Self>) {
        self.org_form = Some((kind, String::new()));
        self.rename_form = None;
        self.org_focus.focus(window, cx);
        cx.notify();
    }

    pub(crate) fn cancel_create(&mut self, cx: &mut Context<Self>) {
        self.org_form = None;
        cx.notify();
    }

    pub(crate) fn submit_create(&mut self, cx: &mut Context<Self>) {
        let Some((kind, raw)) = self.org_form.clone() else {
            return;
        };
        let name = raw.trim().to_string();
        if name.is_empty() {
            return;
        }
        let Some(account) = self.account.as_ref().map(|a| a.id) else {
            return;
        };
        let result = match kind {
            OrgKind::Profile => self.db.create_profile(account, &name),
            OrgKind::Workspace => {
                let profile = self.active_profile.unwrap_or_default();
                self.db.create_workspace(account, &name, profile)
            }
            OrgKind::Project => {
                let workspace = self.active_workspace_id().unwrap_or_default();
                self.db.create_project(account, &name, workspace)
            }
        };
        match result {
            Ok(id) => {
                self.org_form = None;
                match kind {
                    OrgKind::Workspace => self.active_workspace = Some(id),
                    OrgKind::Profile => {
                        self.active_profile = Some(id);
                        self.active_workspace = None;
                    }
                    _ => {}
                }
                self.reload();
                self.flash(format!("New {} · {name}", kind.noun()), cx);
            }
            Err(err) => self.flash(format!("Could not create: {err}"), cx),
        }
        cx.notify();
    }

    pub(crate) fn begin_rename(
        &mut self,
        kind: OrgKind,
        id: i64,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let current = match kind {
            OrgKind::Profile => self.profiles.iter().find(|p| p.id == id).map(|p| p.name.clone()),
            OrgKind::Workspace => self.workspaces.iter().find(|w| w.id == id).map(|w| w.name.clone()),
            OrgKind::Project => self.projects.iter().find(|p| p.id == id).map(|p| p.name.clone()),
        }
        .unwrap_or_default();
        self.rename_form = Some((kind, id, current));
        self.org_form = None;
        self.rename_focus.focus(window, cx);
        cx.notify();
    }

    pub(crate) fn cancel_rename(&mut self, cx: &mut Context<Self>) {
        self.rename_form = None;
        cx.notify();
    }

    pub(crate) fn submit_rename(&mut self, cx: &mut Context<Self>) {
        let Some((kind, id, raw)) = self.rename_form.clone() else {
            return;
        };
        let name = raw.trim().to_string();
        if name.is_empty() {
            self.rename_form = None;
            cx.notify();
            return;
        }
        let result = match kind {
            OrgKind::Profile => self.db.rename_profile(id, &name),
            OrgKind::Workspace => self.db.rename_workspace(id, &name),
            OrgKind::Project => self.db.rename_project(id, &name),
        };
        match result {
            Ok(_) => {
                self.rename_form = None;
                self.reload();
                self.flash(format!("Renamed · {name}"), cx);
            }
            Err(err) => self.flash(format!("Could not rename: {err}"), cx),
        }
        cx.notify();
    }

    pub(crate) fn remove_org(&mut self, kind: OrgKind, id: i64, cx: &mut Context<Self>) {
        let Some(account) = self.account.as_ref().map(|a| a.id) else {
            return;
        };
        let result = match kind {
            OrgKind::Profile => self.db.trash_profile(account, id),
            OrgKind::Workspace => self.db.trash_workspace(account, id),
            OrgKind::Project => self.db.trash_project(account, id),
        };
        match result {
            Ok(name) => {
                if self.project_filter == Some(id) {
                    self.project_filter = None;
                }
                if self.active_workspace == Some(id) {
                    self.active_workspace = None;
                }
                if self.active_profile == Some(id) {
                    self.active_profile = None;
                }
                self.reload();
                self.flash(format!("Moved to trash · {name}"), cx);
            }
            Err(err) => self.flash(format!("{err}"), cx),
        }
        cx.notify();
    }

    pub(crate) fn toggle_workspace_profile(&mut self, workspace: i64, profile: i64, cx: &mut Context<Self>) {
        if let Err(err) = self.db.toggle_workspace_profile(workspace, profile) {
            self.flash(format!("Could not link: {err}"), cx);
            return;
        }
        self.reload();
        cx.notify();
    }

    pub(crate) fn toggle_project_workspace(&mut self, project: i64, workspace: i64, cx: &mut Context<Self>) {
        if let Err(err) = self.db.toggle_project_workspace(project, workspace) {
            self.flash(format!("Could not link: {err}"), cx);
            return;
        }
        self.reload();
        cx.notify();
    }

    pub(crate) fn toggle_task_project(&mut self, task: i64, project: i64, cx: &mut Context<Self>) {
        if let Err(err) = self.db.toggle_task_project(task, project) {
            self.flash(format!("Could not link: {err}"), cx);
            return;
        }
        self.reload();
        cx.notify();
    }

    // ------------------------------------------------------------------ trash

    pub(crate) fn restore_trash(&mut self, id: i64, cx: &mut Context<Self>) {
        let Some(account) = self.account.as_ref().map(|a| a.id) else {
            return;
        };
        match self.db.restore_trash(account, id) {
            Ok(label) => {
                self.reload();
                self.flash(format!("Restored · {label}"), cx);
            }
            Err(err) => self.flash(format!("Could not restore: {err}"), cx),
        }
        cx.notify();
    }

    pub(crate) fn purge_trash(&mut self, id: i64, cx: &mut Context<Self>) {
        let Some(account) = self.account.as_ref().map(|a| a.id) else {
            return;
        };
        match self.db.purge_trash(account, id) {
            Ok(_) => {
                self.reload();
                self.flash("Gone for good", cx);
            }
            Err(err) => self.flash(format!("Could not delete: {err}"), cx),
        }
        cx.notify();
    }

    pub(crate) fn empty_trash(&mut self, cx: &mut Context<Self>) {
        let Some(account) = self.account.as_ref().map(|a| a.id) else {
            return;
        };
        match self.db.empty_trash(account) {
            Ok(_) => {
                self.reload();
                self.flash("Trash emptied", cx);
            }
            Err(err) => self.flash(format!("Could not empty: {err}"), cx),
        }
        cx.notify();
    }

    pub(crate) fn submit_composer(&mut self, cx: &mut Context<Self>) {
        let raw = self.composer.trim().to_string();
        if raw.is_empty() {
            return;
        }

        // Inline grammar: free words make the title, #tag adds tags, !p0..!p5 sets priority.
        let mut words: Vec<&str> = Vec::new();
        let mut tags: Vec<String> = Vec::new();
        let mut priority = TaskPriority::Unset;
        for word in raw.split_whitespace() {
            if let Some(tag) = word.strip_prefix('#') {
                if !tag.is_empty() {
                    tags.push(tag.to_string());
                }
            } else if let Some(code) = word.strip_prefix('!') {
                let code = code.to_lowercase();
                match code.as_str() {
                    "p0" => priority = TaskPriority::Critical,
                    "p1" => priority = TaskPriority::High,
                    "p2" => priority = TaskPriority::Medium,
                    "p3" => priority = TaskPriority::Low,
                    "p4" => priority = TaskPriority::Someday,
                    "p5" => priority = TaskPriority::Unset,
                    _ => words.push(word),
                }
            } else {
                words.push(word);
            }
        }
        let title = words.join(" ");
        if title.is_empty() {
            return;
        }

        let Some(account) = self.account.as_ref().map(|a| a.id) else {
            return;
        };
        let projects: Vec<i64> = self
            .composer_parent
            .and_then(|id| self.tasks.iter().find(|t| t.id == id))
            .map(|t| t.project_ids.clone())
            .filter(|ids| !ids.is_empty())
            .or_else(|| self.project_filter.map(|id| vec![id]))
            .or_else(|| {
                self.workspace_projects()
                    .first()
                    .map(|p| p.id)
                    .or_else(|| self.profile_projects().first().map(|p| p.id))
                    .map(|id| vec![id])
            })
            .unwrap_or_default();

        match self
            .db
            .insert_task(account, self.composer_parent, &projects, &title, priority, &tags)
        {
            Ok(id) => {
                self.composer.clear();
                self.composer_parent = None;
                self.reload();
                self.flash(format!("Added · #{id}"), cx);
            }
            Err(err) => self.flash(format!("Could not add: {err}"), cx),
        }
        cx.notify();
    }

    // ---------------------------------------------------------------- board

    pub(crate) fn add_board_column(&mut self, status: Status, cx: &mut Context<Self>) {
        let Some(account) = self.account.as_ref().map(|a| a.id) else {
            return;
        };
        if let Err(err) = self.db.add_board_column(account, status) {
            self.flash(format!("Could not add column: {err}"), cx);
            return;
        }
        self.reload();
        self.board_add_open = false;
        cx.notify();
    }

    pub(crate) fn remove_board_column(&mut self, status: Status, cx: &mut Context<Self>) {
        let Some(account) = self.account.as_ref().map(|a| a.id) else {
            return;
        };
        if let Err(err) = self.db.remove_board_column(account, status) {
            self.flash(format!("Could not remove column: {err}"), cx);
            return;
        }
        self.reload();
        cx.notify();
    }

    pub(crate) fn available_columns(&self) -> Vec<Status> {
        Status::all_with_custom()
            .into_iter()
            .filter(|s| !self.board_columns.contains(s))
            .collect()
    }

    pub(crate) fn open_status_form(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let focus = cx.focus_handle();
        let icon_focus = cx.focus_handle();
        focus.focus(window, cx);
        self.status_form = Some(StatusForm {
            id: None,
            name: String::new(),
            glyph: "◆".into(),
            icon: String::new(),
            icon_search: String::new(),
            icon_group: String::new(),
            tone: "accent".into(),
            group: StatusGroup::Motion,
            settled: false,
            focus,
            icon_focus,
        });
        cx.notify();
    }

    pub(crate) fn open_status_edit_form(
        &mut self,
        id: i64,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(def) = self.custom_statuses.iter().find(|d| d.id == id).cloned() else {
            self.flash("That custom status no longer exists", cx);
            cx.notify();
            return;
        };
        let focus = cx.focus_handle();
        let icon_focus = cx.focus_handle();
        focus.focus(window, cx);
        self.status_form = Some(StatusForm {
            id: Some(def.id),
            name: def.name,
            glyph: if def.glyph.trim().is_empty() {
                "◆".into()
            } else {
                def.glyph
            },
            icon: def.icon,
            icon_search: String::new(),
            icon_group: String::new(),
            tone: def.tone,
            group: def.group,
            settled: def.settled,
            focus,
            icon_focus,
        });
        cx.notify();
    }

    pub(crate) fn close_status_form(&mut self, cx: &mut Context<Self>) {
        self.status_form = None;
        cx.notify();
    }

    pub(crate) fn save_custom_status(&mut self, cx: &mut Context<Self>) {
        let Some(form) = self.status_form.clone() else {
            return;
        };
        let name = form.name.trim().to_string();
        if name.is_empty() {
            self.flash("Give the status a name first", cx);
            return;
        }
        let Some(account) = self.account.as_ref().map(|a| a.id) else {
            return;
        };
        let lower = name.to_lowercase();
        if Status::all_with_custom().iter().any(|s| {
            s.label().to_lowercase() == lower && s.custom_id() != form.id
        }) {
            self.flash("A status with that name already exists", cx);
            return;
        }
        let glyph: String = {
            let g = form.glyph.trim();
            let src = if g.is_empty() { "◆" } else { g };
            src.chars().take(2).collect()
        };
        let icon = form.icon.trim().to_string();
        if let Some(id) = form.id {
            match self.db.update_custom_status(
                account,
                id,
                &name,
                &glyph,
                &icon,
                &form.tone,
                form.group.key(),
                form.settled,
            ) {
                Ok(()) => {
                    self.flash(format!("Status “{name}” updated"), cx);
                    self.status_form = None;
                    self.reload();
                }
                Err(err) => self.flash(format!("Could not update status: {err}"), cx),
            }
            cx.notify();
            return;
        }
        match self.db.create_custom_status(
            account,
            &name,
            &glyph,
            &icon,
            &form.tone,
            form.group.key(),
            form.settled,
        ) {
            Ok(id) => {
                let custom = Status::Custom(id);
                if let Err(err) = self.db.add_board_column(account, custom) {
                    self.flash(format!("Status added, but the board column failed: {err}"), cx);
                } else {
                    self.flash(format!("Status “{name}” added · board column created"), cx);
                }
                self.status_form = None;
                self.reload();
            }
            Err(err) => self.flash(format!("Could not add status: {err}"), cx),
        }
        cx.notify();
    }

    pub(crate) fn delete_custom_status(&mut self, id: i64, cx: &mut Context<Self>) {
        let Some(account) = self.account.as_ref().map(|a| a.id) else {
            return;
        };
        match self.db.delete_custom_status(account, id) {
            Ok(()) => {
                if self.column_edit == Some(Status::Custom(id)) {
                    self.column_edit = None;
                }
                self.reload();
                self.flash("Custom status removed · its tasks moved to to-do", cx);
            }
            Err(err) => self.flash(format!("Could not remove status: {err}"), cx),
        }
        cx.notify();
    }

    /// Tasks in the current scope, grouped for the board. The status chip is
    /// not a facet here; columns are the statuses.
    pub(crate) fn board_tasks(&self, status: Status) -> Vec<TaskItem> {
        self.tasks
            .iter()
            .filter(|t| {
                t.parent_id.is_none() && t.status == status && self.facets_pass(t)
            })
            .cloned()
            .collect()
    }

    pub(crate) fn board_off_count(&self) -> usize {
        self.tasks
            .iter()
            .filter(|t| {
                t.parent_id.is_none()
                    && self.facets_pass(t)
                    && !self.board_columns.contains(&t.status)
            })
            .count()
    }

    pub(crate) fn board_total(&self) -> usize {
        self.tasks
            .iter()
            .filter(|t| t.parent_id.is_none() && self.facets_pass(t))
            .count()
    }

    pub(crate) fn drop_on_column(&mut self, task: i64, status: Status, cx: &mut Context<Self>) {
        self.drag_task = None;
        let current = self.tasks.iter().find(|t| t.id == task).map(|t| t.status);
        if current == Some(status) {
            cx.notify();
            return;
        }
        self.set_status(task, status, cx);
    }

    pub(crate) fn begin_kanban_add(
        &mut self,
        status: Status,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.kanban_add = Some(status);
        self.kanban_composer.clear();
        self.kanban_focus.focus(window, cx);
        cx.notify();
    }

    pub(crate) fn open_column_editor(
        &mut self,
        status: Status,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.column_edit = Some(status);
        self.column_move = None;
        self.column_focus.focus(window, cx);
        cx.notify();
    }

    pub(crate) fn close_column_editor(&mut self, cx: &mut Context<Self>) {
        self.column_edit = None;
        self.column_move = None;
        cx.notify();
    }

    pub(crate) fn move_task_to(
        &mut self,
        task: i64,
        status: Status,
        cx: &mut Context<Self>,
    ) {
        self.column_move = None;
        self.set_status(task, status, cx);
    }

    pub(crate) fn cancel_kanban_add(&mut self, cx: &mut Context<Self>) {
        self.kanban_add = None;
        self.kanban_composer.clear();
        cx.notify();
    }

    pub(crate) fn submit_kanban(&mut self, cx: &mut Context<Self>) {
        let Some(status) = self.kanban_add else { return };
        let raw = self.kanban_composer.trim().to_string();
        if raw.is_empty() {
            return;
        }
        let (title, tags, priority) = parse_task_grammar(&raw);
        if title.is_empty() {
            return;
        }
        let Some(account) = self.account.as_ref().map(|a| a.id) else {
            return;
        };
        let projects: Vec<i64> = self
            .project_filter
            .map(|id| vec![id])
            .or_else(|| {
                self.workspace_projects()
                    .first()
                    .map(|p| p.id)
                    .or_else(|| self.profile_projects().first().map(|p| p.id))
                    .map(|id| vec![id])
            })
            .unwrap_or_default();
        match self.db.insert_task_in_status(
            account,
            None,
            &projects,
            &title,
            status,
            priority.unwrap_or_else(|| TaskPriority::for_status(status)),
            &tags,
        ) {
            Ok(id) => {
                self.kanban_composer.clear();
                self.kanban_add = None;
                self.reload();
                self.flash(format!("Added to {} · #{id}", status.label()), cx);
            }
            Err(err) => self.flash(format!("Could not add: {err}"), cx),
        }
        cx.notify();
    }

    // ---------------------------------------------------------------- editor

    pub(crate) fn editor_focus(&self, field: EditField) -> &FocusHandle {
        match field {
            EditField::Title => &self.editor_title_focus,
            EditField::Description => &self.editor_desc_focus,
            EditField::Notes => &self.editor_notes_focus,
            EditField::NewTags => &self.editor_tags_focus,
            EditField::Subtask => &self.editor_subtask_focus,
            EditField::Minutes => &self.editor_minutes_focus,
        }
    }

    pub(crate) fn editor_goto(
        &mut self,
        field: EditField,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.editor_field = field;
        let handle = self.editor_focus(field).clone();
        handle.focus(window, cx);
        cx.notify();
    }

    /// Toggle one blocker on the open task editor draft, refusing self and
    /// dependency cycles.
    pub(crate) fn toggle_editor_dependency(&mut self, candidate: i64, cx: &mut Context<Self>) {
        let Some(task_id) = self.editor.as_ref().and_then(|editor| editor.id) else {
            return;
        };
        if candidate == task_id {
            return;
        }
        let already = self
            .editor
            .as_ref()
            .is_some_and(|editor| editor.blocked_by.contains(&candidate));
        if already {
            if let Some(editor) = self.editor.as_mut() {
                editor.blocked_by.retain(|id| *id != candidate);
            }
            cx.notify();
            return;
        }
        let mut edges: Vec<(i64, i64)> = Vec::new();
        for task in &self.tasks {
            if task.id == task_id {
                continue;
            }
            for blocker in &task.blocked_by {
                edges.push((task.id, *blocker));
            }
        }
        if let Some(editor) = self.editor.as_ref() {
            for blocker in &editor.blocked_by {
                edges.push((task_id, *blocker));
            }
        }
        if crate::views::planning::would_create_cycle(task_id, candidate, &edges) {
            self.flash("That dependency would create a loop", cx);
            return;
        }
        if let Some(editor) = self.editor.as_mut() {
            editor.blocked_by.push(candidate);
        }
        cx.notify();
    }

    // ------------------------------------------------------------- automations

    fn automation_enabled(&self, key: &str) -> bool {
        self.automation_rules.get(key).copied().unwrap_or(false)
    }

    pub(crate) fn apply_task_automations(
        &mut self,
        task_id: i64,
        status: Status,
        priority: TaskPriority,
        due_date: &str,
    ) {
        if status.settled() {
            return;
        }
        if self.automation_enabled("high_focus")
            && matches!(priority, TaskPriority::Critical | TaskPriority::High)
        {
            let _ = self.db.add_task_tag(task_id, "focus");
        }
        if self.automation_enabled("due_soon") && !due_date.trim().is_empty() {
            let today = Local::now().date_naive();
            let soon = (today + Duration::days(1)).format("%Y-%m-%d").to_string();
            if due_date.trim() <= soon.as_str() {
                let _ = self.db.add_task_tag(task_id, "due-soon");
            }
        }
        if self.automation_enabled("critical_pin") && priority == TaskPriority::Critical {
            let _ = self.db.set_task_pinned(task_id, true);
        }
    }

    pub(crate) fn open_automations(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.overlay_blocked()
            || self.palette_open
            || self.quick_capture_open
            || self.shortcuts_open
        {
            return;
        }
        self.automations_open = true;
        self.automation_focus.clone().focus(window, cx);
        cx.notify();
    }

    pub(crate) fn close_automations(&mut self, cx: &mut Context<Self>) {
        self.automations_open = false;
        cx.notify();
    }

    pub(crate) fn toggle_automation(&mut self, key: &str, cx: &mut Context<Self>) {
        let next = !self.automation_enabled(key);
        if let Some(account) = self.account.as_ref().map(|a| a.id) {
            let _ = self.db.set_automation(account, key, next);
        }
        self.automation_rules.insert(key.to_string(), next);
        self.flash(
            format!(
                "Automation {} · {}",
                if next { "enabled" } else { "disabled" },
                key
            ),
            cx,
        );
        cx.notify();
    }

    // ---------------------------------------------------------- review & widgets

    pub(crate) fn open_review(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.overlay_blocked() || self.palette_open || self.quick_capture_open || self.shortcuts_open {
            return;
        }
        let week = crate::views::review::week_start_iso(Local::now().date_naive());
        self.review_note = self
            .reviews
            .iter()
            .find(|review| review.week_start == week)
            .map(|review| review.note.clone())
            .unwrap_or_default();
        self.review_open = true;
        self.review_focus.clone().focus(window, cx);
        cx.notify();
    }

    pub(crate) fn close_review(&mut self, cx: &mut Context<Self>) {
        self.review_open = false;
        cx.notify();
    }

    pub(crate) fn save_review(&mut self, cx: &mut Context<Self>) {
        let Some(account) = self.account.as_ref().map(|a| a.id) else {
            return;
        };
        let week = crate::views::review::week_start_iso(Local::now().date_naive());
        let note = self.review_note.trim().to_string();
        match self.db.save_review(account, &week, &note) {
            Ok(()) => {
                self.reviews = self.db.reviews(account).unwrap_or_default();
                self.review_open = false;
                self.flash(format!("Weekly review saved · week of {week}"), cx);
            }
            Err(err) => self.flash(format!("Could not save review: {err}"), cx),
        }
        cx.notify();
    }

    pub(crate) fn toggle_overview_widgets(&mut self, cx: &mut Context<Self>) {
        self.overview_widgets = !self.overview_widgets;
        if let Some(account) = self.account.as_ref().map(|a| a.id) {
            self.db.set_setting(
                &format!("overview_widgets_{account}"),
                if self.overview_widgets { "1" } else { "0" },
            );
        }
        self.flash(
            format!(
                "Overview widgets {}",
                if self.overview_widgets {
                    "shown"
                } else {
                    "hidden"
                }
            ),
            cx,
        );
        cx.notify();
    }

    pub(crate) fn tasks_settled_this_week(&self) -> usize {
        let monday = crate::views::review::week_start_iso(Local::now().date_naive());
        self.tasks
            .iter()
            .filter(|task| {
                task.status.settled()
                    && task
                        .done_at
                        .as_ref()
                        .is_some_and(|done| done.as_str() >= monday.as_str())
            })
            .count()
    }

    fn mood_pairs(&self, metric: impl Fn(&str) -> f32) -> (Vec<f32>, Vec<f32>) {
        let mut xs = Vec::new();
        let mut ys = Vec::new();
        for offset in (0..30i64).rev() {
            let day = day_of(offset);
            let scores: Vec<f32> = self
                .moods
                .iter()
                .filter(|mood| mood.day == day)
                .map(|mood| crate::model::mood_def(&mood.key).score as f32)
                .collect();
            if scores.is_empty() {
                continue;
            }
            xs.push(scores.iter().sum::<f32>() / scores.len() as f32);
            ys.push(metric(&day));
        }
        (xs, ys)
    }

    pub(crate) fn mood_habit_correlation(&self) -> Option<f32> {
        let roots = self.root_habits();
        let (xs, ys) = self.mood_pairs(|day| {
            if roots.is_empty() {
                0.0
            } else {
                roots
                    .iter()
                    .map(|habit| self.habit_day_ratio(habit.id, day))
                    .sum::<f32>()
                    / roots.len() as f32
            }
        });
        crate::views::review::pearson(&xs, &ys)
    }

    pub(crate) fn mood_task_correlation(&self) -> Option<f32> {
        let (xs, ys) = self.mood_pairs(|day| {
            self.tasks
                .iter()
                .filter(|task| {
                    task.done_at
                        .as_ref()
                        .is_some_and(|done| done.starts_with(day))
                })
                .count() as f32
        });
        crate::views::review::pearson(&xs, &ys)
    }

    // ------------------------------------------------------------ smart lists

    fn default_saved_view_name(&self) -> String {
        if !self.search.trim().is_empty() {
            self.search.trim().chars().take(40).collect()
        } else {
            match self.filter {
                TaskFilter::Open => "Open tasks".to_string(),
                TaskFilter::Settled => "Settled tasks".to_string(),
                TaskFilter::All => "All tasks".to_string(),
            }
        }
    }

    pub(crate) fn open_saved_view_form(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.saved_view_form.is_some() {
            self.saved_view_form = None;
            cx.notify();
            return;
        }
        self.saved_view_form = Some(self.default_saved_view_name());
        self.saved_view_focus.clone().focus(window, cx);
        cx.notify();
    }

    pub(crate) fn cancel_saved_view(&mut self, cx: &mut Context<Self>) {
        self.saved_view_form = None;
        cx.notify();
    }

    pub(crate) fn submit_saved_view(&mut self, cx: &mut Context<Self>) {
        let Some(raw_name) = self.saved_view_form.take() else {
            return;
        };
        let name = raw_name.trim().to_string();
        if name.is_empty() {
            self.flash("Give the smart list a name first", cx);
            cx.notify();
            return;
        }
        let Some(account) = self.account.as_ref().map(|a| a.id) else {
            return;
        };
        let view = SavedView {
            id: 0,
            name: name.clone(),
            query: self.search.trim().to_string(),
            filter: match self.filter {
                TaskFilter::All => "all".to_string(),
                TaskFilter::Open => "open".to_string(),
                TaskFilter::Settled => "settled".to_string(),
            },
            priority: self
                .priority_filter
                .map(|priority| priority.key().to_string())
                .unwrap_or_default(),
            project_id: self.project_filter,
            tag: self.tag_filter.iter().next().cloned().unwrap_or_default(),
        };
        match self.db.save_saved_view(account, &view) {
            Ok(_) => {
                self.saved_views = self.db.saved_views(account).unwrap_or_default();
                self.flash(format!("Smart list saved · {name}"), cx);
            }
            Err(err) => self.flash(format!("Could not save smart list: {err}"), cx),
        }
        cx.notify();
    }

    pub(crate) fn apply_saved_view(&mut self, id: i64, cx: &mut Context<Self>) {
        let Some(view) = self.saved_views.iter().find(|view| view.id == id).cloned() else {
            return;
        };
        if self.view != Page::Tasks {
            self.go(Page::Tasks, cx);
        }
        self.search = view.query;
        self.search_open = false;
        self.filter = match view.filter.as_str() {
            "open" => TaskFilter::Open,
            "settled" => TaskFilter::Settled,
            _ => TaskFilter::All,
        };
        self.priority_filter = if view.priority.trim().is_empty() {
            None
        } else {
            Some(TaskPriority::from_key(&view.priority))
        };
        self.project_filter = view.project_id;
        self.tag_filter.clear();
        if !view.tag.trim().is_empty() {
            self.tag_filter.insert(view.tag.trim().to_lowercase());
        }
        self.flash(format!("Smart list · {}", view.name), cx);
        cx.notify();
    }

    pub(crate) fn delete_saved_view(&mut self, id: i64, cx: &mut Context<Self>) {
        let _ = self.db.delete_saved_view(id);
        if let Some(account) = self.account.as_ref().map(|a| a.id) {
            self.saved_views = self.db.saved_views(account).unwrap_or_default();
        }
        self.flash("Smart list removed", cx);
        cx.notify();
    }

    // ------------------------------------------------------- templates & bulk

    /// Capture the open editor draft as a named template (name = title).
    pub(crate) fn save_editor_as_template(&mut self, cx: &mut Context<Self>) {
        let Some(editor) = self.editor.as_ref() else {
            return;
        };
        let name = editor.title.trim().to_string();
        if name.is_empty() {
            self.flash("Add a title before saving this draft as a template", cx);
            return;
        }
        let template = TaskTemplate {
            name: name.clone(),
            title: editor.title.trim().to_string(),
            description: editor.description.clone(),
            notes: editor.notes.clone(),
            status_key: editor.status.key().to_string(),
            priority_key: editor.priority.key().to_string(),
            tags: editor.tags.clone(),
            project_ids: editor.project_ids.clone(),
            category_id: editor.category_id,
            repeat: editor.repeat.clone(),
            repeat_interval: editor.repeat_interval.max(1),
            repeat_days: editor.repeat_days,
        };
        let Some(account) = self.account.as_ref().map(|a| a.id) else {
            return;
        };
        match self.db.save_task_template(account, &template) {
            Ok(()) => {
                self.templates = self.db.task_templates(account).unwrap_or_default();
                self.flash(format!("Template saved · {name}"), cx);
            }
            Err(err) => self.flash(format!("Could not save template: {err}"), cx),
        }
        cx.notify();
    }

    pub(crate) fn apply_template_to_editor(&mut self, name: &str, cx: &mut Context<Self>) {
        let Some(template) = self.templates.iter().find(|t| t.name == name).cloned() else {
            return;
        };
        let Some(editor) = self.editor.as_mut() else {
            return;
        };
        editor.title = template.title;
        editor.description = template.description;
        editor.notes = template.notes;
        editor.status = Status::from_key(&template.status_key);
        editor.priority = TaskPriority::from_key(&template.priority_key);
        editor.tags = template.tags;
        editor.project_ids = template.project_ids;
        editor.category_id = template.category_id;
        editor.repeat = template.repeat;
        editor.repeat_interval = template.repeat_interval.max(1);
        editor.repeat_days = template.repeat_days;
        editor.error = None;
        cx.notify();
    }

    pub(crate) fn delete_template(&mut self, name: &str, cx: &mut Context<Self>) {
        let Some(account) = self.account.as_ref().map(|a| a.id) else {
            return;
        };
        let _ = self.db.delete_task_template(account, name);
        self.templates = self.db.task_templates(account).unwrap_or_default();
        self.flash(format!("Template removed · {name}"), cx);
        cx.notify();
    }

    pub(crate) fn open_template_editor(
        &mut self,
        name: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.open_new_task(window, cx);
        self.apply_template_to_editor(name, cx);
    }

    pub(crate) fn toggle_bulk_mode(&mut self, cx: &mut Context<Self>) {
        self.bulk_mode = !self.bulk_mode;
        self.bulk_selected.clear();
        cx.notify();
    }

    pub(crate) fn toggle_bulk_selected(&mut self, id: i64, cx: &mut Context<Self>) {
        if !self.bulk_selected.remove(&id) {
            self.bulk_selected.insert(id);
        }
        cx.notify();
    }

    pub(crate) fn clear_bulk_selection(&mut self, cx: &mut Context<Self>) {
        self.bulk_selected.clear();
        cx.notify();
    }

    pub(crate) fn bulk_apply(&mut self, action: BulkAction, cx: &mut Context<Self>) {
        if self.bulk_selected.is_empty() {
            self.flash("Select a few tasks first", cx);
            return;
        }
        let ids: Vec<i64> = self.bulk_selected.iter().copied().collect();
        let today = Local::now().date_naive();
        let mut undo: Vec<(i64, Status, TaskPriority, String)> = Vec::new();
        let mut changed = 0usize;
        for id in ids {
            let Some(task) = self.tasks.iter().find(|t| t.id == id).cloned() else {
                continue;
            };
            undo.push((task.id, task.status, task.priority, task.snooze_until.clone()));
            let result = match action {
                BulkAction::Done => self.db.set_status(task.id, Status::Done),
                BulkAction::Reopen => self.db.set_status(task.id, Status::Todo),
                BulkAction::Snooze => {
                    let until = crate::views::planning::snooze_until(today, 1);
                    self.db.set_task_snooze(task.id, &until)
                }
                BulkAction::High => self.db.set_priority(task.id, TaskPriority::High),
            };
            if result.is_ok() {
                changed += 1;
            }
        }
        if changed == 0 {
            self.flash("Could not apply the bulk action", cx);
            cx.notify();
            return;
        }
        self.bulk_undo = Some(undo);
        self.reload();
        self.flash(
            format!("Bulk {} · {changed} tasks · Undo available", action.label()),
            cx,
        );
        cx.notify();
    }

    pub(crate) fn bulk_undo_last(&mut self, cx: &mut Context<Self>) {
        let Some(rows) = self.bulk_undo.take() else {
            return;
        };
        let count = rows.len();
        for (id, status, priority, snooze_until) in rows {
            let _ = self.db.set_status(id, status);
            let _ = self.db.set_priority(id, priority);
            let _ = self.db.set_task_snooze(id, &snooze_until);
        }
        self.reload();
        self.flash(format!("Undid bulk action · {count} tasks restored"), cx);
        cx.notify();
    }

    /// Open settled count of tasks: how many blockers are still open.
    pub(crate) fn open_blocker_count(&self, task: &TaskItem) -> usize {
        task.blocked_by
            .iter()
            .filter(|blocker| {
                self.tasks
                    .iter()
                    .any(|other| other.id == **blocker && !other.status.settled())
            })
            .count()
    }

    /// Open tasks with a due date in the past, today or the next seven days,
    /// not yet started (start date in the future), not snoozed and not settled.
    /// Overdue first, then soonest due date, then manual order.
    pub(crate) fn agenda_tasks(&self) -> Vec<TaskItem> {
        let today = Local::now().date_naive();
        let today_str = today.format("%Y-%m-%d").to_string();
        let horizon = (today + Duration::days(7)).format("%Y-%m-%d").to_string();
        let mut rows: Vec<TaskItem> = self
            .tasks
            .iter()
            .filter(|task| {
                !task.status.settled()
                    && !task.due_date.trim().is_empty()
                    && task.due_date.as_str() <= horizon.as_str()
                    && !crate::views::planning::is_snoozed(&task.snooze_until, today)
                    && (task.start_date.trim().is_empty()
                        || task.start_date.as_str() <= today_str.as_str())
            })
            .cloned()
            .collect();
        rows.sort_by(|a, b| {
            a.due_date
                .cmp(&b.due_date)
                .then(a.position.cmp(&b.position))
                .then(a.id.cmp(&b.id))
        });
        rows
    }

    pub(crate) fn open_editor(&mut self, id: i64, window: &mut Window, cx: &mut Context<Self>) {
        let Some(task) = self.tasks.iter().find(|t| t.id == id).cloned() else {
            return;
        };
        let reminder_drafts: Vec<TaskReminderDraft> = self
            .reminders_for("task", task.id)
            .into_iter()
            .map(|r| TaskReminderDraft {
                at: r.at,
                note: r.note,
                at_focus: cx.focus_handle(),
                note_focus: cx.focus_handle(),
            })
            .collect();
        self.editor = Some(TaskEditor {
            id: Some(task.id),
            title: task.title,
            description: task.description,
            notes: task.note,
            status: task.status,
            priority: task.priority,
            project_ids: task.project_ids,
            tags: task.tags,
            new_tags: String::new(),
            tags_open: false,
            preview: false,
            subtask: String::new(),
            minutes: String::new(),
            pinned: task.pinned,
            category_id: task.category_id,
            repeat: task.repeat,
            repeat_interval: task.repeat_interval.max(1),
            repeat_days: task.repeat_days,
            repeat_anchor: task.repeat_anchor,
            due_date: task.due_date,
            start_date: task.start_date,
            snooze_until: task.snooze_until,
            blocked_by: task.blocked_by,
            reminders: reminder_drafts,
            error: None,
        });
        self.editor_field = EditField::Title;
        self.time_edit = None;
        self.column_edit = None;
        self.column_move = None;
        self.editor_title_focus.focus(window, cx);
        cx.notify();
    }

    pub(crate) fn close_editor(&mut self, cx: &mut Context<Self>) {
        self.editor = None;
        cx.notify();
    }

    pub(crate) fn open_new_task(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let projects: Vec<i64> = self
            .project_filter
            .map(|id| vec![id])
            .or_else(|| {
                self.workspace_projects()
                    .first()
                    .map(|p| p.id)
                    .or_else(|| self.profile_projects().first().map(|p| p.id))
                    .map(|id| vec![id])
            })
            .unwrap_or_default();
        self.editor = Some(TaskEditor {
            id: None,
            title: String::new(),
            description: String::new(),
            notes: String::new(),
            status: Status::Todo,
            priority: TaskPriority::Unset,
            project_ids: projects,
            tags: Vec::new(),
            new_tags: String::new(),
            tags_open: false,
            preview: false,
            subtask: String::new(),
            minutes: String::new(),
            pinned: false,
            category_id: None,
            repeat: "none".into(),
            repeat_interval: 1,
            repeat_days: 0,
            repeat_anchor: String::new(),
            due_date: String::new(),
            start_date: String::new(),
            snooze_until: String::new(),
            blocked_by: Vec::new(),
            reminders: Vec::new(),
            error: None,
        });
        self.editor_field = EditField::Title;
        self.time_edit = None;
        self.column_edit = None;
        self.column_move = None;
        self.editor_title_focus.focus(window, cx);
        cx.notify();
    }

    pub(crate) fn save_editor(&mut self, cx: &mut Context<Self>) {
        let Some(editor) = self.editor.as_ref() else { return };
        let id_opt = editor.id;
        let title = editor.title.trim().to_string();
        if title.is_empty() {
            if let Some(editor) = self.editor.as_mut() {
                editor.error = Some("A task needs a title.".into());
            }
            cx.notify();
            return;
        }
        let description = editor.description.clone();
        let notes = editor.notes.clone();
        let status = editor.status;
        let priority = editor.priority;
        let tags = editor.tags.clone();
        let projects = editor.project_ids.clone();
        let pinned = editor.pinned;
        let category_id = editor.category_id;
        let repeat = editor.repeat.clone();
        let repeat_interval = editor.repeat_interval.max(1);
        let repeat_days = editor.repeat_days;
        let due_date = editor.due_date.trim().to_string();
        let start_date = editor.start_date.trim().to_string();
        let snooze_until = editor.snooze_until.trim().to_string();
        let mut blocked_by = editor.blocked_by.clone();
        blocked_by.sort();
        blocked_by.dedup();
        if let Err(message) = crate::views::planning::validate_plan_dates(&due_date, &start_date) {
            if let Some(editor) = self.editor.as_mut() {
                editor.error = Some(message.to_string());
            }
            self.flash(message, cx);
            cx.notify();
            return;
        }
        let reminder_items: Vec<(String, String)> = editor
            .reminders
            .iter()
            .filter(|r| !r.at.trim().is_empty())
            .map(|r| (r.at.trim().to_string(), r.note.trim().to_string()))
            .collect();
        for (at, _) in &reminder_items {
            if parse_task_reminder(at).is_none() {
                self.flash("Reminder date should look like 2026-12-16 09:00", cx);
                return;
            }
        }
        let old_task = id_opt.and_then(|id| self.tasks.iter().find(|t| t.id == id).cloned());
        let old_status = old_task.as_ref().map(|t| t.status);
        let mut repeat_anchor = editor.repeat_anchor.clone();
        if repeat == "none" {
            repeat_anchor.clear();
        } else {
            let unchanged = old_task
                .as_ref()
                .map(|t| {
                    t.repeat == repeat
                        && t.repeat_interval == repeat_interval
                        && t.repeat_days == repeat_days
                        && !t.repeat_anchor.is_empty()
                })
                .unwrap_or(false);
            if !unchanged {
                repeat_anchor = day_of(0);
            }
        }

        let id = match id_opt {
            Some(id) => id,
            None => {
                let Some(account) = self.account.as_ref().map(|a| a.id) else {
                    return;
                };
                match self.db.insert_task_in_status(
                    account,
                    None,
                    &projects,
                    &title,
                    status,
                    priority,
                    &tags,
                ) {
                    Ok(id) => id,
                    Err(err) => {
                        self.flash(format!("Could not create: {err}"), cx);
                        return;
                    }
                }
            }
        };

        if id_opt.is_some() {
            if let Some(account) = self.account.as_ref().map(|a| a.id) {
                let _ = self.db.record_task_revision(account, id);
            }
        }
        if let Err(err) = self
            .db
            .update_task_details(id, &title, &description, &notes, status, priority)
        {
            self.flash(format!("Could not save: {err}"), cx);
            return;
        }
        if let Err(err) = self.db.set_task_tags(id, &tags) {
            self.flash(format!("Could not save tags: {err}"), cx);
            return;
        }
        if let Err(err) = self.db.set_task_projects(id, &projects) {
            self.flash(format!("Could not save projects: {err}"), cx);
            return;
        }
        if let Err(err) = self.db.set_task_pinned(id, pinned) {
            self.flash(format!("Could not save the pin: {err}"), cx);
            return;
        }
        if let Err(err) = self.db.set_task_category(id, category_id) {
            self.flash(format!("Could not save the category: {err}"), cx);
            return;
        }
        if let Err(err) = self.db.set_task_planning(id, &due_date, &start_date) {
            self.flash(format!("Could not save dates: {err}"), cx);
            return;
        }
        if let Err(err) = self.db.set_task_snooze(id, &snooze_until) {
            self.flash(format!("Could not save snooze: {err}"), cx);
            return;
        }
        if let Err(err) = self.db.set_task_dependencies(id, &blocked_by) {
            self.flash(format!("Could not save dependencies: {err}"), cx);
            return;
        }
        if let Err(err) = self
            .db
            .set_task_repeat(id, &repeat, repeat_interval, repeat_days, &repeat_anchor)
        {
            self.flash(format!("Could not save the repeat: {err}"), cx);
            return;
        }
        if let Some(account) = self.account.as_ref().map(|a| a.id) {
            if let Err(err) = self.db.replace_reminders(account, "task", id, &reminder_items) {
                self.flash(format!("Could not save reminders: {err}"), cx);
                return;
            }
        }
        self.apply_task_automations(id, status, priority, &due_date);
        let created = id_opt.is_none();
        let became_done = status == Status::Done && old_status != Some(Status::Done);
        self.editor = None;
        self.reload();
        let mut next_note = String::new();
        if became_done && repeat != "none" {
            if let Some(next_date) = self.spawn_next_recurrence(id) {
                self.reload();
                next_note = format!(" · next {next_date}");
            }
        }
        self.flash(
            if created {
                format!("Created · {title}{next_note}")
            } else {
                format!("Saved · {title}{next_note}")
            },
            cx,
        );
        cx.notify();
    }

    pub(crate) fn toggle_editor_tag(&mut self, tag: &str, cx: &mut Context<Self>) {
        if let Some(editor) = self.editor.as_mut() {
            if let Some(pos) = editor.tags.iter().position(|t| t == tag) {
                editor.tags.remove(pos);
            } else {
                editor.tags.push(tag.to_string());
            }
            editor.tags.sort();
        }
        cx.notify();
    }

    pub(crate) fn create_editor_tags(&mut self, cx: &mut Context<Self>) {
        let Some(editor) = self.editor.as_mut() else { return };
        let raw = std::mem::take(&mut editor.new_tags);
        for piece in raw.split([',', ' ', ';']) {
            let clean = piece.trim().trim_start_matches('#').to_lowercase();
            if !clean.is_empty() && !editor.tags.contains(&clean) {
                editor.tags.push(clean);
            }
        }
        editor.tags.sort();
        editor.error = None;
        cx.notify();
    }

    pub(crate) fn add_editor_subtask(&mut self, cx: &mut Context<Self>) {
        let Some(editor) = self.editor.as_ref() else { return };
        let Some(parent) = editor.id else { return };
        let title = editor.subtask.trim().to_string();
        if title.is_empty() {
            return;
        }
        let projects = editor.project_ids.clone();
        let Some(account) = self.account.as_ref().map(|a| a.id) else {
            return;
        };
        match self
            .db
            .insert_task(account, Some(parent), &projects, &title, TaskPriority::Unset, &[])
        {
            Ok(_) => {
                if let Some(editor) = self.editor.as_mut() {
                    editor.subtask.clear();
                }
                self.reload();
                self.flash(format!("Nested under · {}", self.title_of(parent)), cx);
            }
            Err(err) => self.flash(format!("Could not nest: {err}"), cx),
        }
        cx.notify();
    }

    /// Key handling for every editor field; Enter advances (Notes keeps a newline).
    pub(crate) fn editor_key(
        &mut self,
        field: EditField,
        ev: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.editor_field = field;
        if ev.keystroke.key == "escape" {
            self.close_editor(cx);
            return;
        }
        match ev.keystroke.key.as_str() {
            "enter" => match field {
                EditField::Title => {
                    self.editor_goto(EditField::Description, window, cx);
                }
                EditField::Description => {
                    self.editor_goto(EditField::Notes, window, cx);
                }
                EditField::Notes => {
                    if let Some(editor) = self.editor.as_mut() {
                        editor.notes.push('\n');
                    }
                    cx.notify();
                }
                EditField::NewTags => self.create_editor_tags(cx),
                EditField::Subtask => self.add_editor_subtask(cx),
                EditField::Minutes => self.add_editor_minutes(cx),
            },
            "tab" => {
                let next = match field {
                    EditField::Title => EditField::Description,
                    EditField::Description => EditField::Notes,
                    EditField::Notes => EditField::NewTags,
                    EditField::NewTags => EditField::Subtask,
                    EditField::Subtask => EditField::Minutes,
                    EditField::Minutes => EditField::Title,
                };
                self.editor_goto(next, window, cx);
            }
            "backspace" => {
                if let Some(editor) = self.editor.as_mut() {
                    match field {
                        EditField::Title => {
                            editor.title.pop();
                        }
                        EditField::Description => {
                            editor.description.pop();
                        }
                        EditField::Notes => {
                            editor.notes.pop();
                        }
                        EditField::NewTags => {
                            editor.new_tags.pop();
                        }
                        EditField::Subtask => {
                            editor.subtask.pop();
                        }
                        EditField::Minutes => {
                            editor.minutes.pop();
                        }
                    }
                }
                cx.notify();
            }
            _ => {
                let Some(ch) = &ev.keystroke.key_char else {
                    return;
                };
                if ev.keystroke.modifiers.control || ev.keystroke.modifiers.platform {
                    return;
                }
                if ch.chars().any(|c| c.is_control()) {
                    return;
                }
                let Some(ch) = ch.chars().next() else { return };
                if let Some(editor) = self.editor.as_mut() {
                    match field {
                        EditField::Title => editor.title.push(ch),
                        EditField::Description => editor.description.push(ch),
                        EditField::Notes => editor.notes.push(ch),
                        EditField::NewTags => editor.new_tags.push(ch),
                        EditField::Subtask => editor.subtask.push(ch),
                        EditField::Minutes => editor.minutes.push(ch),
                    }
                }
                cx.notify();
            }
        }
    }

    // ------------------------------------------------------------------ time

    pub(crate) fn running_entry(&self) -> Option<&TimeEntry> {
        self.time.iter().find(|e| e.running())
    }

    pub(crate) fn time_for_task(&self, id: i64) -> i64 {
        self.time
            .iter()
            .filter(|e| e.task_id == Some(id))
            .map(|e| e.elapsed())
            .sum()
    }

    /// Direct project entries plus every task that lives in the project.
    pub(crate) fn time_for_project(&self, id: i64) -> i64 {
        self.time
            .iter()
            .filter(|e| {
                e.project_id == Some(id)
                    || e.task_id
                        .and_then(|task| self.tasks.iter().find(|t| t.id == task))
                        .map(|task| task.project_ids.contains(&id))
                        .unwrap_or(false)
            })
            .map(|e| e.elapsed())
            .sum()
    }

    pub(crate) fn open_time(
        &mut self,
        task: Option<i64>,
        project: Option<i64>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.time_edit = Some(TimeTarget { task, project });
        self.time_minutes = "15".to_string();
        self.time_focus.focus(window, cx);
        cx.notify();
    }

    pub(crate) fn close_time(&mut self, cx: &mut Context<Self>) {
        self.time_edit = None;
        self.time_minutes.clear();
        cx.notify();
    }

    pub(crate) fn time_key(
        &mut self,
        ev: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match ev.keystroke.key.as_str() {
            "escape" => self.close_time(cx),
            "enter" => self.add_time_from_drawer(cx),
            "backspace" => {
                self.time_minutes.pop();
                cx.notify();
            }
            _ => {
                if let Some(ch) = &ev.keystroke.key_char {
                    if !ev.keystroke.modifiers.control && !ev.keystroke.modifiers.platform {
                        if let Some(ch) = ch.chars().next() {
                            if ch.is_ascii_digit() || ch == '.' || ch == ':' || ch == 'h' || ch == 'm'
                            {
                                self.time_minutes.push(ch);
                                cx.notify();
                            }
                        }
                    }
                }
            }
        }
        let _ = window;
    }

    pub(crate) fn add_time_from_drawer(&mut self, cx: &mut Context<Self>) {
        let Some(target) = self.time_edit else { return };
        let seconds = parse_duration(&self.time_minutes).unwrap_or(0);
        if seconds <= 0 {
            self.flash("Enter minutes like 25 or 1.5h", cx);
            return;
        }
        self.log_time(target.task, target.project, seconds, cx);
        self.time_minutes = "15".to_string();
        cx.notify();
    }

    pub(crate) fn add_editor_minutes(&mut self, cx: &mut Context<Self>) {
        let Some(editor) = self.editor.as_mut() else { return };
        let raw = std::mem::take(&mut editor.minutes);
        let Some(id) = editor.id else { return };
        match parse_duration(&raw) {
            Some(seconds) if seconds > 0 => {
                self.log_time(Some(id), None, seconds, cx);
                self.flash(format!("Logged {}", fmt_duration(seconds)), cx);
            }
            _ => {
                if let Some(editor) = self.editor.as_mut() {
                    editor.error = Some("Time wants minutes like 25 or 1.5h.".into());
                }
            }
        }
        cx.notify();
    }

    pub(crate) fn log_time(
        &mut self,
        task: Option<i64>,
        project: Option<i64>,
        seconds: i64,
        cx: &mut Context<Self>,
    ) {
        let Some(account) = self.account.as_ref().map(|a| a.id) else {
            return;
        };
        if let Err(err) = self.db.insert_manual_time(account, task, project, seconds) {
            self.flash(format!("Could not log time: {err}"), cx);
            return;
        }
        self.reload_time();
        self.flash(format!("Logged {}", fmt_duration(seconds)), cx);
        cx.notify();
    }

    pub(crate) fn toggle_timer(
        &mut self,
        task: Option<i64>,
        project: Option<i64>,
        cx: &mut Context<Self>,
    ) {
        let running = self
            .running_entry()
            .map(|e| (e.task_id, e.project_id));
        if running == Some((task, project)) {
            self.stop_timer(cx);
            return;
        }
        let Some(account) = self.account.as_ref().map(|a| a.id) else {
            return;
        };
        if let Err(err) = self.db.start_time_entry(account, task, project) {
            self.flash(format!("Could not start: {err}"), cx);
            return;
        }
        self.reload_time();
        self.ensure_ticker(cx);
        self.flash(
            format!(
                "Tracking · {}",
                task.map(|id| self.title_of(id))
                    .or_else(|| project.and_then(|id| {
                        self.projects.iter().find(|p| p.id == id).map(|p| p.name.clone())
                    }))
                    .unwrap_or_else(|| "focus".into())
            ),
            cx,
        );
        cx.notify();
    }

    pub(crate) fn stop_timer(&mut self, cx: &mut Context<Self>) {
        let Some(account) = self.account.as_ref().map(|a| a.id) else {
            return;
        };
        if let Err(err) = self.db.stop_running_time(account) {
            self.flash(format!("Could not stop: {err}"), cx);
            return;
        }
        self._tick_task = None;
        self.reload_time();
        self.flash("Timer stopped", cx);
        cx.notify();
    }

    fn reload_time(&mut self) {
        if let Some(account) = self.account.as_ref().map(|a| a.id) {
            self.time = self.db.load_time(account).unwrap_or_default();
        }
    }

    fn ensure_ticker(&mut self, cx: &mut Context<Self>) {
        if self._tick_task.is_some() {
            return;
        }
        self._tick_task = Some(cx.spawn(async move |this, cx| loop {
            cx.background_executor()
                .timer(std::time::Duration::from_secs(1))
                .await;
            let keep = this
                .update(cx, |state, cx| {
                    cx.notify();
                    state.running_entry().is_some()
                })
                .unwrap_or(false);
            if !keep {
                break;
            }
        }));
    }

    pub(crate) fn switch_profile(&mut self, id: i64, cx: &mut Context<Self>) {
        self.active_profile = Some(id);
        self.active_workspace = self
            .workspaces
            .iter()
            .find(|w| w.profile_ids.contains(&id))
            .map(|w| w.id);
        self.project_filter = None;
        self.tag_filter.clear();
        self.priority_filter = None;
        self.view = Page::Today;
        cx.notify();
    }

    pub(crate) fn filter_project(&mut self, id: Option<i64>, cx: &mut Context<Self>) {
        self.project_filter = id;
        self.view = Page::Tasks;
        self.picker = None;
        cx.notify();
    }

    pub(crate) fn toggle_tag(&mut self, tag: &str, cx: &mut Context<Self>) {
        if self.tag_filter.contains(tag) {
            self.tag_filter.remove(tag);
        } else {
            self.tag_filter.insert(tag.to_string());
        }
        cx.notify();
    }

    pub(crate) fn set_priority_filter(&mut self, p: Option<TaskPriority>, cx: &mut Context<Self>) {
        self.priority_filter = p;
        cx.notify();
    }

    pub(crate) fn clear_filters(&mut self, cx: &mut Context<Self>) {
        self.filter = TaskFilter::All;
        self.project_filter = None;
        self.priority_filter = None;
        self.tag_filter.clear();
        cx.notify();
    }

    pub(crate) fn cycle_priority(&mut self, id: i64, cx: &mut Context<Self>) {
        let Some(task) = self.tasks.iter().find(|t| t.id == id).cloned() else {
            return;
        };
        let next = match task.priority {
            TaskPriority::Critical => TaskPriority::High,
            TaskPriority::High => TaskPriority::Medium,
            TaskPriority::Medium => TaskPriority::Low,
            TaskPriority::Low => TaskPriority::Someday,
            TaskPriority::Someday => TaskPriority::Unset,
            TaskPriority::Unset => TaskPriority::Critical,
        };
        if let Err(err) = self.db.set_priority(id, next) {
            self.flash(format!("Could not save: {err}"), cx);
            return;
        }
        self.reload();
        self.flash(format!("{} · {}", next.code(), next.label()), cx);
        cx.notify();
    }

    pub(crate) fn begin_nest(&mut self, id: i64, window: &mut Window, cx: &mut Context<Self>) {
        self.composer_parent = Some(id);
        self.composer_focus.focus(window, cx);
        self.flash(format!("{} — the next task nests here", self.title_of(id)), cx);
        cx.notify();
    }

    pub(crate) fn cancel_nest(&mut self, cx: &mut Context<Self>) {
        self.composer_parent = None;
        self.composer.clear();
        cx.notify();
    }

    pub(crate) fn set_status(&mut self, id: i64, status: Status, cx: &mut Context<Self>) {
        let before = self.tasks.iter().find(|t| t.id == id).cloned();
        if let Err(err) = self.db.set_status(id, status) {
            self.flash(format!("Could not save: {err}"), cx);
            return;
        }
        self.reload();
        self.picker = None;
        let mut next_note = String::new();
        if status == Status::Done {
            let repeats = before
                .as_ref()
                .map(|t| t.status != Status::Done && t.repeat != "none")
                .unwrap_or(false);
            if repeats {
                if let Some(next_date) = self.spawn_next_recurrence(id) {
                    self.reload();
                    next_note = format!(" · next {next_date}");
                }
            }
        }
        self.flash(
            format!("{} · {}{next_note}", status.after_click(), self.title_of(id)),
            cx,
        );
        cx.notify();
    }

    /// Spawn the next occurrence of a recurring task after it was completed.
    /// Returns the next anchor date on success.
    pub(crate) fn spawn_next_recurrence(&mut self, source_id: i64) -> Option<String> {
        let task = self.tasks.iter().find(|t| t.id == source_id).cloned()?;
        if task.repeat == "none" {
            return None;
        }
        let account = self.account.as_ref()?.id;
        let today = NaiveDate::parse_from_str(&day_of(0), "%Y-%m-%d").ok()?;
        let anchor = NaiveDate::parse_from_str(&task.repeat_anchor, "%Y-%m-%d").unwrap_or(today);
        let next = next_repeat_date(
            &task.repeat,
            task.repeat_interval,
            task.repeat_days,
            anchor,
            today,
        );
        let next_str = next.format("%Y-%m-%d").to_string();
        let new_id = self
            .db
            .insert_task_in_status(
                account,
                task.parent_id,
                &task.project_ids,
                &task.title,
                Status::Todo,
                task.priority,
                &task.tags,
            )
            .ok()?;
        let _ = self.db.update_task_details(
            new_id,
            &task.title,
            &task.description,
            &task.note,
            Status::Todo,
            task.priority,
        );
        let _ = self.db.set_task_projects(new_id, &task.project_ids);
        let _ = self.db.set_task_category(new_id, task.category_id);
        let _ = self.db.set_task_time_label(new_id, &task.time_label);
        let _ = self
            .db
            .set_task_repeat(new_id, &task.repeat, task.repeat_interval, task.repeat_days, &next_str);
        Some(next_str)
    }

    pub(crate) fn remove_task(&mut self, id: i64, cx: &mut Context<Self>) {
        let title = self.title_of(id);
        let Some(account) = self.account.as_ref().map(|a| a.id) else {
            return;
        };
        if let Err(err) = self.db.trash_task(account, id) {
            self.flash(format!("Could not delete: {err}"), cx);
            return;
        }
        self.reload();
        self.picker = None;
        self.flash(format!("Moved to trash · {title}"), cx);
        cx.notify();
    }

    // ---------------------------------------------------------------- habits

    pub(crate) fn habit_editor_focus(&self, field: HabitField) -> &FocusHandle {
        match field {
            HabitField::Name => &self.habit_name_focus,
            HabitField::Unit => &self.habit_unit_focus,
            HabitField::Goal => &self.habit_goal_focus,
            HabitField::Step => &self.habit_step_focus,
            HabitField::Reminder => &self.habit_reminder_focus,
            HabitField::Note => &self.habit_note_focus,
        }
    }

    pub(crate) fn open_habit_editor(
        &mut self,
        id: i64,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(habit) = self.habits.iter().find(|h| h.id == id).cloned() else {
            return;
        };
        let today = Local::now().format("%Y-%m-%d").to_string();
        let today_amount = self
            .logs
            .iter()
            .find(|l| l.habit_id == id && l.day == today)
            .map(|l| l.amount)
            .unwrap_or(0.0);
        let mut reminder_drafts: Vec<HabitReminderDraft> = self
            .reminders_for("habit", habit.id)
            .into_iter()
            .map(|r| HabitReminderDraft {
                time: r.at,
                focus: cx.focus_handle(),
            })
            .collect();
        if reminder_drafts.is_empty() && !habit.reminder.trim().is_empty() {
            reminder_drafts.push(HabitReminderDraft {
                time: habit.reminder.clone(),
                focus: cx.focus_handle(),
            });
        }
        let reminders = reminder_drafts;
        let _ = &reminders;
        self.habit_editor = Some(HabitEditor {
            id: Some(habit.id),
            name: habit.name,
            unit: habit.unit,
            goal: trim_num(habit.goal),
            step: trim_num(habit.step),
            tone: habit.tone,
            note: habit.note,
            reminder: habit.reminder,
            days: habit.reminder_days,
            grace_days: habit.grace_days,
            pending: HashMap::new(),
            editing_day: Some(today),
            day_input: if today_amount > 0.0 {
                trim_num(today_amount)
            } else {
                String::new()
            },
            calendar_offset: 0,
            date_year: Local::now().format("%Y").to_string(),
            date_month: Local::now().format("%-m").to_string(),
            date_day: Local::now().format("%-d").to_string(),
            category_id: habit.category_id,
            mode: habit.mode.clone(),
            checklist_target: Some(habit.id),
            pending_target: None,
            checklist_input: String::new(),
            pending_items: Vec::new(),
            next_pending_key: 1,
            reminders,
        });
        self.habit_field = HabitField::Name;
        self.habit_editor_focus.focus(window, cx);
        self.habit_name_focus.focus(window, cx);
        cx.notify();
    }

    pub(crate) fn close_habit_editor(&mut self, cx: &mut Context<Self>) {
        self.habit_editor = None;
        cx.notify();
    }

    pub(crate) fn habit_date_focus(&self, field: HabitDateField) -> &FocusHandle {
        match field {
            HabitDateField::Year => &self.habit_date_year_focus,
            HabitDateField::Month => &self.habit_date_month_focus,
            HabitDateField::Day => &self.habit_date_day_focus,
        }
    }

    pub(crate) fn habit_date_goto(
        &mut self,
        field: HabitDateField,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.habit_date_focus(field).clone().focus(window, cx);
        cx.notify();
    }

    pub(crate) fn habit_date_key(
        &mut self,
        field: HabitDateField,
        ev: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match ev.keystroke.key.as_str() {
            "escape" => self.cancel_habit_day(cx),
            "enter" => self.jump_habit_date(window, cx),
            "backspace" => {
                if let Some(editor) = self.habit_editor.as_mut() {
                    match field {
                        HabitDateField::Year => {
                            editor.date_year.pop();
                        }
                        HabitDateField::Month => {
                            editor.date_month.pop();
                        }
                        HabitDateField::Day => {
                            editor.date_day.pop();
                        }
                    }
                }
                cx.notify();
            }
            _ => {
                if let Some(ch) = &ev.keystroke.key_char {
                    if let Some(ch) = ch.chars().next() {
                        if ch.is_ascii_digit() {
                            if let Some(editor) = self.habit_editor.as_mut() {
                                match field {
                                    HabitDateField::Year => {
                                        if editor.date_year.len() < 4 {
                                            editor.date_year.push(ch)
                                        }
                                    }
                                    HabitDateField::Month => {
                                        if editor.date_month.len() < 2 {
                                            editor.date_month.push(ch)
                                        }
                                    }
                                    HabitDateField::Day => {
                                        if editor.date_day.len() < 2 {
                                            editor.date_day.push(ch)
                                        }
                                    }
                                }
                            }
                            cx.notify();
                        }
                    }
                }
            }
        }
    }

    /// Jump to any year/month/day and open its progress field, so history can
    /// be filled in from any point in the past.
    pub(crate) fn jump_habit_date(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(editor) = self.habit_editor.as_ref() else {
            return;
        };
        let year = editor.date_year.parse::<i32>().unwrap_or(0);
        let month = editor.date_month.parse::<u32>().unwrap_or(0);
        let day = editor.date_day.parse::<u32>().unwrap_or(0);
        if !(1900..=2200).contains(&year) || !(1..=12).contains(&month) || day == 0 {
            self.flash("Choose a year (1900–2200), month 1–12 and a day", cx);
            return;
        }
        let mut day = day;
        let date = loop {
            if day == 0 {
                self.flash("That day does not exist in this month", cx);
                return;
            }
            if let Some(date) = chrono::NaiveDate::from_ymd_opt(year, month, day) {
                break date;
            }
            day -= 1;
        };
        let day_key = date.format("%Y-%m-%d").to_string();
        let today = Local::now().date_naive();
        let offset = (year - today.year()) * 12 + month as i32 - today.month() as i32;
        let amount = self.habit_editor_day_amount(&day_key);
        if let Some(editor) = self.habit_editor.as_mut() {
            editor.calendar_offset = offset;
            editor.editing_day = Some(day_key);
            editor.date_year = date.format("%Y").to_string();
            editor.date_month = date.format("%-m").to_string();
            editor.date_day = date.format("%-d").to_string();
            editor.day_input = if amount > 0.0 {
                trim_num(amount)
            } else {
                String::new()
            };
        }
        self.habit_day_focus.focus(window, cx);
        cx.notify();
    }

    /// First day of the month currently shown in the habit calendar.
    pub(crate) fn habit_calendar_month(&self) -> chrono::NaiveDate {
        let now = Local::now().date_naive();
        let offset = self
            .habit_editor
            .as_ref()
            .map(|e| e.calendar_offset)
            .unwrap_or(0);
        let mut year = now.year();
        let mut month = now.month() as i32 + offset;
        while month < 1 {
            month += 12;
            year -= 1;
        }
        while month > 12 {
            month -= 12;
            year += 1;
        }
        chrono::NaiveDate::from_ymd_opt(year, month as u32, 1).unwrap_or(now)
    }

    pub(crate) fn shift_habit_month(&mut self, delta: i32, cx: &mut Context<Self>) {
        if let Some(editor) = self.habit_editor.as_mut() {
            editor.calendar_offset += delta;
            editor.editing_day = None;
        }
        let month = self.habit_calendar_month();
        if let Some(editor) = self.habit_editor.as_mut() {
            editor.date_year = month.format("%Y").to_string();
            editor.date_month = month.format("%-m").to_string();
            editor.date_day = "1".to_string();
        }
        cx.notify();
    }

    /// Amount for one day, from the saved logs or the unsaved draft.
    pub(crate) fn habit_editor_day_amount(&self, day: &str) -> f64 {
        let Some(editor) = self.habit_editor.as_ref() else {
            return 0.0;
        };
        match editor.id {
            Some(id) => self
                .logs
                .iter()
                .find(|l| l.habit_id == id && l.day == day)
                .map(|l| l.amount)
                .unwrap_or(0.0),
            None => editor.pending.get(day).copied().unwrap_or(0.0),
        }
    }

    pub(crate) fn begin_habit_day(
        &mut self,
        day: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let amount = self.habit_editor_day_amount(day);
        if let Some(editor) = self.habit_editor.as_mut() {
            editor.editing_day = Some(day.to_string());
            editor.day_input = if amount > 0.0 {
                trim_num(amount)
            } else {
                String::new()
            };
            if let Some((y, rest)) = day.split_once('-') {
                if let Some((m, d)) = rest.split_once('-') {
                    editor.date_year = y.to_string();
                    editor.date_month = m.trim_start_matches('0').to_string();
                    editor.date_day = d.trim_start_matches('0').to_string();
                }
            }
        }
        self.habit_day_focus.focus(window, cx);
        cx.notify();
    }

    pub(crate) fn cancel_habit_day(&mut self, cx: &mut Context<Self>) {
        if let Some(editor) = self.habit_editor.as_mut() {
            editor.editing_day = None;
            editor.day_input.clear();
        }
        cx.notify();
    }

    pub(crate) fn habit_day_key(
        &mut self,
        ev: &KeyDownEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match ev.keystroke.key.as_str() {
            "escape" => self.cancel_habit_day(cx),
            "enter" => self.save_habit_day(cx),
            "backspace" => {
                if let Some(editor) = self.habit_editor.as_mut() {
                    editor.day_input.pop();
                }
                cx.notify();
            }
            _ => {
                if let Some(ch) = &ev.keystroke.key_char {
                    if let Some(ch) = ch.chars().next() {
                        if ch.is_ascii_digit() || ch == '.' {
                            if let Some(editor) = self.habit_editor.as_mut() {
                                editor.day_input.push(ch);
                            }
                            cx.notify();
                        }
                    }
                }
            }
        }
    }

    pub(crate) fn save_habit_day(&mut self, cx: &mut Context<Self>) {
        let Some(editor) = self.habit_editor.as_ref() else {
            return;
        };
        let Some(day) = editor.editing_day.clone() else {
            return;
        };
        let amount = editor.day_input.trim().parse::<f64>().unwrap_or(0.0).max(0.0);
        match editor.id {
            Some(habit) => {
                if let Err(err) = self.db.set_habit_log(habit, &day, amount) {
                    self.flash(format!("Could not save day: {err}"), cx);
                    return;
                }
                self.reload();
            }
            None => {
                if let Some(editor) = self.habit_editor.as_mut() {
                    if amount > 0.0 {
                        editor.pending.insert(day.clone(), amount);
                    } else {
                        editor.pending.remove(&day);
                    }
                }
            }
        }
        if let Some(editor) = self.habit_editor.as_mut() {
            editor.editing_day = None;
            editor.day_input.clear();
        }
        self.flash(
            if amount > 0.0 {
                format!("Progress · {} on {}", trim_num(amount), day)
            } else {
                format!("Cleared {day}")
            },
            cx,
        );
        cx.notify();
    }

    pub(crate) fn open_new_habit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let today = Local::now().format("%Y-%m-%d").to_string();
        self.habit_editor = Some(HabitEditor {
            id: None,
            name: String::new(),
            unit: String::new(),
            goal: String::new(),
            step: "1".to_string(),
            tone: "accent".to_string(),
            note: String::new(),
            reminder: String::new(),
            days: 127,
            grace_days: 0,
            pending: HashMap::new(),
            editing_day: Some(today),
            day_input: String::new(),
            calendar_offset: 0,
            date_year: Local::now().format("%Y").to_string(),
            date_month: Local::now().format("%-m").to_string(),
            date_day: Local::now().format("%-d").to_string(),
            category_id: None,
            mode: "quantity".into(),
            checklist_target: None,
            pending_target: None,
            checklist_input: String::new(),
            pending_items: Vec::new(),
            next_pending_key: 1,
            reminders: Vec::new(),
        });
        self.habit_field = HabitField::Name;
        self.habit_editor_focus.focus(window, cx);
        self.habit_name_focus.focus(window, cx);
        cx.notify();
    }

    pub(crate) fn habit_goto(
        &mut self,
        field: HabitField,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.habit_field = field;
        let handle = self.habit_editor_focus(field).clone();
        handle.focus(window, cx);
        cx.notify();
    }

    pub(crate) fn habit_key(
        &mut self,
        field: HabitField,
        ev: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.habit_field = field;
        if ev.keystroke.key == "escape" {
            self.close_habit_editor(cx);
            return;
        }
        if ev.keystroke.key == "enter" {
            match field {
                HabitField::Name => self.habit_goto(HabitField::Unit, window, cx),
                HabitField::Unit => self.habit_goto(HabitField::Goal, window, cx),
                HabitField::Goal => self.habit_goto(HabitField::Step, window, cx),
                HabitField::Step => self.habit_goto(HabitField::Reminder, window, cx),
                HabitField::Reminder => self.habit_goto(HabitField::Note, window, cx),
                HabitField::Note => {
                    if let Some(editor) = self.habit_editor.as_mut() {
                        editor.note.push('\n');
                    }
                    cx.notify();
                }
            }
            return;
        }
        if ev.keystroke.key == "backspace" {
            if let Some(editor) = self.habit_editor.as_mut() {
                match field {
                    HabitField::Name => {
                        editor.name.pop();
                    }
                    HabitField::Unit => {
                        editor.unit.pop();
                    }
                    HabitField::Goal => {
                        editor.goal.pop();
                    }
                    HabitField::Step => {
                        editor.step.pop();
                    }
                    HabitField::Reminder => {
                        editor.reminder.pop();
                    }
                    HabitField::Note => {
                        editor.note.pop();
                    }
                }
            }
            cx.notify();
            return;
        }
        let Some(ch) = &ev.keystroke.key_char else { return };
        if ev.keystroke.modifiers.control || ev.keystroke.modifiers.platform {
            return;
        }
        let Some(ch) = ch.chars().next() else { return };
        if let Some(editor) = self.habit_editor.as_mut() {
            match field {
                HabitField::Name => editor.name.push(ch),
                HabitField::Unit => editor.unit.push(ch),
                HabitField::Goal => {
                    if ch.is_ascii_digit() || ch == '.' {
                        editor.goal.push(ch)
                    }
                }
                HabitField::Step => {
                    if ch.is_ascii_digit() || ch == '.' || ch == ':' {
                        editor.step.push(ch)
                    }
                }
                HabitField::Reminder => {
                    if ch.is_ascii_digit() || ch == ':' {
                        editor.reminder.push(ch)
                    }
                }
                HabitField::Note => editor.note.push(ch),
            }
        }
        cx.notify();
    }

    pub(crate) fn save_habit_editor(&mut self, cx: &mut Context<Self>) {
        let Some(editor) = self.habit_editor.as_ref() else {
            return;
        };
        let id_opt = editor.id;
        let is_checklist = editor.mode == "checklist";
        let is_boolean = editor.mode == "boolean";
        let pending = editor.pending.clone();
        let category_id = editor.category_id;
        let name = editor.name.trim().to_string();
        if name.is_empty() {
            self.flash("A habit needs a name", cx);
            return;
        }
        let goal = if is_checklist || is_boolean {
            1.0
        } else {
            editor.goal.parse::<f64>().unwrap_or(1.0).max(0.1)
        };
        let step = if is_checklist || is_boolean {
            1.0
        } else {
            editor.step.parse::<f64>().unwrap_or(1.0).max(0.1)
        };
        let unit = if is_checklist {
            String::new()
        } else if is_boolean {
            "done".to_string()
        } else {
            editor.unit.clone()
        };
        let reminder_items: Vec<(String, String)> = editor
            .reminders
            .iter()
            .filter(|r| !r.time.trim().is_empty())
            .map(|r| (r.time.trim().to_string(), String::new()))
            .collect();
        for (at, _) in &reminder_items {
            if parse_hhmm(at).is_none() {
                self.flash("Reminder times should look like 07:30", cx);
                return;
            }
        }
        let account = self.account.as_ref().map(|a| a.id);
        let mode_key = editor.mode.clone();
        let tone = editor.tone.clone();
        let note = editor.note.clone();
        let reminder = reminder_items
            .first()
            .map(|(at, _)| at.clone())
            .unwrap_or_default();
        let reminder_items_for_save = reminder_items.clone();
        let days = editor.days;
        let grace_days = editor.grace_days;
        let drafts = if is_checklist {
            editor.pending_items.clone()
        } else {
            Vec::new()
        };
        let old_mode = id_opt.and_then(|id| {
            self.habits
                .iter()
                .find(|h| h.id == id)
                .map(|h| h.mode.clone())
        });
        let id = match id_opt {
            Some(id) => id,
            None => {
                let Some(account) = account else {
                    return;
                };
                match self.db.insert_habit(account, &name, &unit, goal, step) {
                    Ok(id) => id,
                    Err(err) => {
                        self.flash(format!("Could not create: {err}"), cx);
                        return;
                    }
                }
            }
        };
        if let Err(err) = self.db.update_habit(
            id,
            &name,
            &unit,
            goal,
            step,
            &tone,
            &note,
            &reminder,
            days,
        ) {
            self.flash(format!("Could not save: {err}"), cx);
            return;
        }
        if let Err(err) = self.db.set_habit_mode(id, &mode_key) {
            self.flash(format!("Could not save the mode: {err}"), cx);
            return;
        }
        if let Err(err) = self.db.set_habit_grace(id, grace_days) {
            self.flash(format!("Could not save grace days: {err}"), cx);
            return;
        }
        if old_mode.as_deref() == Some("checklist") && !is_checklist {
            let _ = self.db.detach_habit_children(id);
        }
        if let Err(err) = self.db.set_habit_category(id, category_id) {
            self.flash(format!("Could not save the category: {err}"), cx);
            return;
        }
        if let Some(account) = account {
            if let Err(err) = self
                .db
                .replace_reminders(account, "habit", id, &reminder_items_for_save)
            {
                self.flash(format!("Could not save reminders: {err}"), cx);
                return;
            }
        }
        if id_opt.is_none() {
            for (day, amount) in &pending {
                let _ = self.db.set_habit_log(id, day, *amount);
            }
            if is_checklist {
                if let Some(account) = account {
                    let mut map: HashMap<usize, i64> = HashMap::new();
                    for draft in &drafts {
                        let parent_db = match draft.parent {
                            Some(parent_key) => map.get(&parent_key).copied().unwrap_or(id),
                            None => id,
                        };
                        if let Ok(child_id) =
                            self.db
                                .insert_child_habit(account, parent_db, &draft.name, &tone, category_id)
                        {
                            map.insert(draft.key, child_id);
                        }
                    }
                }
            }
        }
        self.habit_editor = None;
        self.reload();
        self.flash(format!("Saved · {name}"), cx);
        cx.notify();
    }

    // ------------------------------------------------------- checklist habits

    pub(crate) fn habit_checklist_key(
        &mut self,
        ev: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if ev.keystroke.key == "escape" {
            self.close_habit_editor(cx);
            return;
        }
        if ev.keystroke.key == "enter" {
            self.add_habit_checklist_item(window, cx);
            return;
        }
        let Some(editor) = self.habit_editor.as_mut() else {
            return;
        };
        if ev.keystroke.key == "backspace" {
            editor.checklist_input.pop();
        } else if let Some(ch) = &ev.keystroke.key_char {
            if !ev.keystroke.modifiers.control && !ev.keystroke.modifiers.platform {
                editor.checklist_input.push_str(ch);
            }
        }
        cx.notify();
    }

    pub(crate) fn add_habit_checklist_item(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(editor) = self.habit_editor.as_ref() else {
            return;
        };
        let name = editor.checklist_input.trim().to_string();
        if name.is_empty() {
            return;
        }
        let id_opt = editor.id;
        let tone = editor.tone.clone();
        let category = editor.category_id;
        if let Some(parent_id) = id_opt {
            let requested = editor.checklist_target.unwrap_or(parent_id);
            let target = if requested == parent_id
                || self.habits.iter().any(|h| h.id == requested)
            {
                requested
            } else {
                parent_id
            };
            let Some(account) = self.account.as_ref().map(|a| a.id) else {
                return;
            };
            match self.db.insert_child_habit(account, target, &name, &tone, category) {
                Ok(_) => {
                    if let Some(editor) = self.habit_editor.as_mut() {
                        editor.checklist_input.clear();
                    }
                    self.reload();
                    self.flash(format!("Added · {name}"), cx);
                }
                Err(err) => self.flash(format!("Could not add item: {err}"), cx),
            }
        } else {
            let Some(editor) = self.habit_editor.as_mut() else {
                return;
            };
            let key = editor.next_pending_key;
            editor.next_pending_key += 1;
            let parent = editor.pending_target;
            editor.pending_items.push(ChecklistItemDraft {
                key,
                parent,
                name: name.clone(),
            });
            editor.checklist_input.clear();
            self.flash(format!("Added · {name}"), cx);
        }
        self.habit_checklist_focus.clone().focus(window, cx);
        cx.notify();
    }

    pub(crate) fn remove_habit_checklist_existing(&mut self, id: i64, cx: &mut Context<Self>) {
        let Some(parent_id) = self.habit_editor.as_ref().and_then(|e| e.id) else {
            return;
        };
        if id == parent_id {
            return;
        }
        let _ = self.db.delete_habit(id);
        if let Some(editor) = self.habit_editor.as_mut() {
            if editor.checklist_target == Some(id) {
                editor.checklist_target = Some(parent_id);
            }
        }
        self.reload();
        self.flash("Checklist item removed", cx);
        cx.notify();
    }

    pub(crate) fn remove_habit_checklist_pending(&mut self, key: usize, cx: &mut Context<Self>) {
        let Some(editor) = self.habit_editor.as_mut() else {
            return;
        };
        let mut doomed = vec![key];
        let mut index = 0;
        while index < doomed.len() {
            let current = doomed[index];
            for item in &editor.pending_items {
                if item.parent == Some(current) && !doomed.contains(&item.key) {
                    doomed.push(item.key);
                }
            }
            index += 1;
        }
        editor.pending_items.retain(|item| !doomed.contains(&item.key));
        if let Some(target) = editor.pending_target {
            if doomed.contains(&target) {
                editor.pending_target = None;
            }
        }
        cx.notify();
    }

    /// Toggle a checklist leaf, or an entire checklist branch, for today.
    pub(crate) fn toggle_habit_node(&mut self, id: i64, cx: &mut Context<Self>) {
        let Some(habit) = self.habits.iter().find(|h| h.id == id).cloned() else {
            return;
        };
        let today = self.habit_active_day();
        let complete = self.habit_day_ratio(id, &today) >= 0.999;
        let leaves = self.habit_leaf_ids(id);
        for leaf in &leaves {
            let Some(leaf_habit) = self.habits.iter().find(|h| h.id == *leaf).cloned() else {
                continue;
            };
            let target = if leaf_habit.mode == "checklist" || leaf_habit.mode == "boolean" {
                1.0
            } else {
                leaf_habit.goal.max(0.1)
            };
            let amount = if complete { 0.0 } else { target };
            let _ = self.db.set_habit_log(*leaf, &today, amount);
        }
        self.reload();
        self.flash(
            format!(
                "{} · {}",
                if complete { "Cleared" } else { "Checked" },
                habit.name
            ),
            cx,
        );
        cx.notify();
    }

    /// The date the Habits week calendar and top-bar date pill are anchored to.
    pub(crate) fn habit_calendar_anchor_date(&self) -> chrono::NaiveDate {
        self.habit_calendar_anchor
            .as_deref()
            .and_then(|day| chrono::NaiveDate::parse_from_str(day, "%Y-%m-%d").ok())
            .unwrap_or_else(|| chrono::Local::now().date_naive())
    }

    /// The day that the Habits page is currently logging to: today by default,
    /// or the date chosen from the calendar pill. Every habit card, toggle,
    /// stepper and direct input on the Habits page reads and writes this day.
    pub(crate) fn habit_active_day(&self) -> String {
        self.habit_calendar_anchor_date()
            .format("%Y-%m-%d")
            .to_string()
    }

    pub(crate) fn habit_active_is_today(&self) -> bool {
        self.habit_active_day() == day_of(0)
    }

    pub(crate) fn habits_done_for_day(&self, day: &str) -> usize {
        self.root_habits()
            .iter()
            .filter(|h| self.habit_day_ratio(h.id, day) >= 0.999)
            .count()
    }

    /// Seven-day completion ratio across root habits for the seven days ending
    /// on `day`.
    pub(crate) fn week_rhythm_for_day(&self, day: &str) -> f32 {
        let roots = self.root_habits();
        let Ok(end) = chrono::NaiveDate::parse_from_str(day, "%Y-%m-%d") else {
            return self.week_rhythm();
        };
        if roots.is_empty() {
            return 0.0;
        }
        let mut total = 0.0f32;
        for offset in 0..7 {
            let key = (end - chrono::Duration::days(offset)).format("%Y-%m-%d").to_string();
            for habit in &roots {
                total += self.habit_day_ratio(habit.id, &key);
            }
        }
        total / (roots.len() as f32 * 7.0)
    }

    /// Seven-day ratios ending on `day`, oldest first.
    pub(crate) fn habit_week_for(&self, habit_id: i64, day: &str) -> Vec<f32> {
        let Ok(end) = chrono::NaiveDate::parse_from_str(day, "%Y-%m-%d") else {
            return self.habit_week(habit_id);
        };
        (0..7)
            .rev()
            .map(|offset| {
                let key = (end - chrono::Duration::days(offset)).format("%Y-%m-%d").to_string();
                self.habit_day_ratio(habit_id, &key)
            })
            .collect()
    }

    pub(crate) fn open_habit_date_picker(
        &mut self,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.view != Page::Habits {
            return;
        }
        let anchor = self.habit_calendar_anchor_date();
        self.habit_calendar_picker_month = anchor.format("%Y-%m").to_string();
        self.habit_calendar_picker_year = anchor.format("%Y").to_string();
        self.habit_calendar_picker_jump = false;
        self.habit_calendar_picker_open = true;
        self.habit_calendar_edit = None;
        cx.notify();
    }

    pub(crate) fn close_habit_date_picker(&mut self, cx: &mut Context<Self>) {
        self.habit_calendar_picker_open = false;
        self.habit_calendar_picker_jump = false;
        cx.notify();
    }

    fn habit_picker_ym(&self) -> (i32, u32) {
        let anchor = self.habit_calendar_anchor_date();
        let fallback = (
            anchor.format("%Y").to_string().parse::<i32>().unwrap_or(2026),
            anchor.format("%m").to_string().parse::<u32>().unwrap_or(1),
        );
        self.habit_calendar_picker_month
            .split_once('-')
            .and_then(|(y, m)| Some((y.parse::<i32>().ok()?, m.parse::<u32>().ok()?)))
            .map(|(y, m)| (y.clamp(1900, 2200), m.clamp(1, 12)))
            .unwrap_or(fallback)
    }

    pub(crate) fn open_habit_picker_jump(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let (year, _) = self.habit_picker_ym();
        self.habit_calendar_picker_year = year.to_string();
        self.habit_calendar_picker_jump = true;
        self.habit_calendar_picker_year_focus.focus(window, cx);
        cx.notify();
    }

    pub(crate) fn close_habit_picker_jump(&mut self, cx: &mut Context<Self>) {
        self.habit_calendar_picker_jump = false;
        cx.notify();
    }

    pub(crate) fn habit_picker_year_changed(&mut self, text: String) {
        self.habit_calendar_picker_year = text;
        if let Ok(year) = self.habit_calendar_picker_year.trim().parse::<i32>() {
            if (1900..=2200).contains(&year) {
                let (_, month) = self.habit_picker_ym();
                self.habit_calendar_picker_month = format!("{year:04}-{month:02}");
            }
        }
    }

    pub(crate) fn habit_picker_apply_year_input(&mut self, cx: &mut Context<Self>) {
        let (year, month) = self.habit_picker_ym();
        let parsed = self
            .habit_calendar_picker_year
            .trim()
            .parse::<i32>()
            .ok()
            .map(|value| value.clamp(1900, 2200))
            .unwrap_or(year);
        self.habit_calendar_picker_year = parsed.to_string();
        self.habit_calendar_picker_month = format!("{parsed:04}-{month:02}");
        cx.notify();
    }

    pub(crate) fn habit_picker_step_year(&mut self, delta: i32, cx: &mut Context<Self>) {
        let (year, month) = self.habit_picker_ym();
        let next = (year + delta).clamp(1900, 2200);
        self.habit_calendar_picker_year = next.to_string();
        self.habit_calendar_picker_month = format!("{next:04}-{month:02}");
        cx.notify();
    }

    pub(crate) fn habit_picker_set_month(&mut self, month: u32, cx: &mut Context<Self>) {
        let (current_year, _) = self.habit_picker_ym();
        let year = self
            .habit_calendar_picker_year
            .trim()
            .parse::<i32>()
            .ok()
            .map(|value| value.clamp(1900, 2200))
            .unwrap_or(current_year);
        self.habit_calendar_picker_year = year.to_string();
        self.habit_calendar_picker_month = format!("{year:04}-{:02}", month.clamp(1, 12));
        self.habit_calendar_picker_jump = false;
        cx.notify();
    }

    pub(crate) fn shift_habit_picker_month(&mut self, delta: i32, cx: &mut Context<Self>) {
        let anchor = self.habit_calendar_anchor_date();
        let fallback = (anchor.format("%Y").to_string().parse::<i32>().unwrap_or(2026), anchor.format("%m").to_string().parse::<i32>().unwrap_or(1));
        let (year, month) = self
            .habit_calendar_picker_month
            .split_once('-')
            .and_then(|(y, m)| Some((y.parse::<i32>().ok()?, m.parse::<i32>().ok()?)))
            .unwrap_or(fallback);
        let total = (year * 12 + (month - 1) + delta).clamp(1900 * 12, 2200 * 12 - 1);
        let new_year = total.div_euclid(12);
        let new_month = total.rem_euclid(12) + 1;
        self.habit_calendar_picker_month = format!("{new_year:04}-{new_month:02}");
        cx.notify();
    }

    pub(crate) fn pick_habit_calendar_date(&mut self, day: String, cx: &mut Context<Self>) {
        let Ok(parsed) = chrono::NaiveDate::parse_from_str(&day, "%Y-%m-%d") else {
            return;
        };
        let today = chrono::Local::now().date_naive();
        if parsed > today {
            return;
        }
        self.habit_calendar_anchor = Some(parsed.format("%Y-%m-%d").to_string());
        self.habit_calendar_week = 0;
        self.habit_calendar_edit = None;
        self.habit_value_draft.clear();
        self.habit_calendar_picker_open = false;
        self.habit_calendar_picker_jump = false;
        cx.notify();
    }

    pub(crate) fn shift_habit_calendar_week(&mut self, delta: i64, cx: &mut Context<Self>) {
        // delta +1 goes one week back in time, -1 comes forward; never past this week.
        self.habit_calendar_week = (self.habit_calendar_week + delta).clamp(0, 520);
        self.habit_calendar_edit = None;
        cx.notify();
    }

    pub(crate) fn open_habit_calendar_editor(
        &mut self,
        id: i64,
        day: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(habit) = self.habits.iter().find(|h| h.id == id).cloned() else {
            return;
        };
        let value = if habit.mode == "quantity" && habit.parent_id.is_none() {
            self.raw_habit_amount(id, &day)
        } else {
            self.habit_day_value(id, &day)
        };
        self.habit_calendar_edit = Some((id, day));
        self.habit_calendar_value = trim_num(value);
        self.habit_calendar_focus.focus(window, cx);
        cx.notify();
    }

    pub(crate) fn close_habit_calendar_editor(&mut self, cx: &mut Context<Self>) {
        self.habit_calendar_edit = None;
        self.habit_calendar_value.clear();
        cx.notify();
    }

    pub(crate) fn commit_habit_calendar_value(&mut self, cx: &mut Context<Self>) {
        let Some((id, day)) = self.habit_calendar_edit.clone() else {
            return;
        };
        let Some(habit) = self.habits.iter().find(|h| h.id == id).cloned() else {
            return;
        };
        let raw = self.habit_calendar_value.trim().replace(',', ".");
        let value = if raw.is_empty() {
            0.0
        } else {
            match raw.parse::<f64>() {
                Ok(v) if v >= 0.0 && v.is_finite() => v,
                _ => {
                    self.flash("Enter a number for that day", cx);
                    cx.notify();
                    return;
                }
            }
        };
        let target = if habit.mode == "boolean" {
            if value >= 0.5 { 1.0 } else { 0.0 }
        } else if habit.mode == "checklist" {
            if value >= 0.5 { 1.0 } else { 0.0 }
        } else {
            value
        };
        let leaves = self.habit_leaf_ids(id);
        for leaf in leaves {
            let Some(leaf_habit) = self.habits.iter().find(|h| h.id == leaf).cloned() else {
                continue;
            };
            let amount = if leaf == id {
                target
            } else if leaf_habit.mode == "checklist" || leaf_habit.mode == "boolean" {
                if value >= 0.5 { 1.0 } else { 0.0 }
            } else {
                let goal = leaf_habit.goal.max(0.1);
                (target / 1.0).clamp(0.0, goal)
            };
            let _ = self.db.set_habit_log(leaf, &day, amount);
        }
        self.reload();
        self.habit_calendar_edit = None;
        self.flash(format!("{} · {} updated", habit.name, day), cx);
        cx.notify();
    }

    pub(crate) fn set_habit_calendar_done(&mut self, done: bool, cx: &mut Context<Self>) {
        let Some((id, day)) = self.habit_calendar_edit.clone() else {
            return;
        };
        let Some(habit) = self.habits.iter().find(|h| h.id == id).cloned() else {
            return;
        };
        let leaves = self.habit_leaf_ids(id);
        for leaf in &leaves {
            let Some(leaf_habit) = self.habits.iter().find(|h| h.id == *leaf).cloned() else {
                continue;
            };
            let target = if leaf_habit.mode == "checklist" || leaf_habit.mode == "boolean" {
                1.0
            } else {
                leaf_habit.goal.max(0.1)
            };
            let amount = if done { target } else { 0.0 };
            let _ = self.db.set_habit_log(*leaf, &day, amount);
        }
        self.reload();
        self.habit_calendar_edit = None;
        self.flash(
            format!(
                "{} · {} {}",
                habit.name,
                day,
                if done { "ticked" } else { "cleared" }
            ),
            cx,
        );
        cx.notify();
    }

    pub(crate) fn delete_habit(&mut self, id: i64, cx: &mut Context<Self>) {
        if let Err(err) = self.db.delete_habit(id) {
            self.flash(format!("Could not delete: {err}"), cx);
            return;
        }
        self.habit_editor = None;
        self.reload();
        self.flash("Habit removed", cx);
        cx.notify();
    }

    /// Fires in-app reminders for habits whose time has come and which are not
    /// complete yet. One notification per habit per day.
    pub(crate) fn add_habit_reminder(&mut self, cx: &mut Context<Self>) {
        let focus = cx.focus_handle();
        if let Some(editor) = self.habit_editor.as_mut() {
            let suggestion = match editor.reminders.len() {
                0 => "08:00",
                1 => "12:00",
                2 => "18:00",
                3 => "21:00",
                _ => "09:00",
            };
            editor.reminders.push(HabitReminderDraft {
                time: suggestion.to_string(),
                focus,
            });
        }
        cx.notify();
    }

    pub(crate) fn remove_habit_reminder(&mut self, index: usize, cx: &mut Context<Self>) {
        if let Some(editor) = self.habit_editor.as_mut() {
            if index < editor.reminders.len() {
                editor.reminders.remove(index);
            }
        }
        cx.notify();
    }

    pub(crate) fn add_task_reminder(&mut self, cx: &mut Context<Self>) {
        let at_focus = cx.focus_handle();
        let note_focus = cx.focus_handle();
        let suggestion = (Local::now() + Duration::hours(1))
            .format("%Y-%m-%d %H:00")
            .to_string();
        if let Some(editor) = self.editor.as_mut() {
            editor.reminders.push(TaskReminderDraft {
                at: suggestion,
                note: String::new(),
                at_focus,
                note_focus,
            });
        }
        cx.notify();
    }

    pub(crate) fn remove_task_reminder(&mut self, index: usize, cx: &mut Context<Self>) {
        if let Some(editor) = self.editor.as_mut() {
            if index < editor.reminders.len() {
                editor.reminders.remove(index);
            }
        }
        cx.notify();
    }

    pub(crate) fn check_reminders(&mut self, cx: &mut Context<Self>) {
        let now = Local::now();
        let today = day_of(0);
        let minutes = now.hour() as i64 * 60 + now.minute() as i64;
        let bit = 1u8 << now.weekday().num_days_from_monday();

        // Habits: every due time for the chosen habit is marked together so an
        // app opened late does not replay the whole day's reminders.
        let mut habit_choice: Option<(i64, String, Vec<i64>)> = None;
        let mut best_minute = -1i64;
        for habit in self.habits.clone() {
            if habit.reminder_days & bit == 0 {
                continue;
            }
            if self.habit_day_ratio(habit.id, &today) >= 0.999 {
                continue;
            }
            let due: Vec<(Reminder, i64)> = self
                .reminders
                .iter()
                .filter(|r| r.kind == "habit" && r.owner_id == habit.id && r.last_fired != today)
                .filter_map(|r| {
                    parse_hhmm(&r.at)
                        .filter(|m| *m <= minutes)
                        .map(|m| (r.clone(), m))
                })
                .collect();
            if due.is_empty() {
                continue;
            }
            let latest = due.iter().map(|(_, m)| *m).max().unwrap_or(0);
            if latest > best_minute {
                best_minute = latest;
                let ids: Vec<i64> = due.iter().map(|(r, _)| r.id).collect();
                let message = if habit.note.trim().is_empty() {
                    if habit.mode == "checklist" {
                        format!("Reminder · {} - checklist", habit.name)
                    } else if habit.mode == "boolean" {
                        format!(
                            "Reminder · {} - {}",
                            habit.name,
                            if self.habit_today(habit.id) >= 0.5 {
                                "done"
                            } else {
                                "not done yet"
                            }
                        )
                    } else {
                        format!(
                            "Reminder · {} - {} / {} {}",
                            habit.name,
                            trim_num(self.habit_today(habit.id)),
                            trim_num(self.habit_day_goal_value(habit.id)),
                            habit.unit
                        )
                    }
                } else {
                    format!("Reminder · {} - {}", habit.name, habit.note)
                };
                habit_choice = Some((habit.id, message, ids));
            }
        }
        if let Some((_, message, ids)) = habit_choice {
            for id in ids {
                self.db.mark_reminder_fired(id, &today);
            }
            self.flash(message, cx);
            self.reload();
            cx.notify();
            return;
        }

        // Tasks: fire one task's due reminders when their date-time arrives.
        let now_naive = now.naive_local();
        let stamp = now.format("%Y-%m-%d %H:%M").to_string();
        let mut task_choice: Option<(String, Vec<i64>, String)> = None;
        let mut best_due: Option<chrono::NaiveDateTime> = None;
        for task in self.tasks.clone() {
            if task.status == Status::Done || task.status == Status::Canceled {
                continue;
            }
            let due: Vec<(Reminder, chrono::NaiveDateTime)> = self
                .reminders
                .iter()
                .filter(|r| r.kind == "task" && r.owner_id == task.id && r.last_fired.is_empty())
                .filter_map(|r| {
                    parse_task_reminder(&r.at)
                        .filter(|dt| *dt <= now_naive)
                        .map(|dt| (r.clone(), dt))
                })
                .collect();
            if due.is_empty() {
                continue;
            }
            let latest = due.iter().map(|(_, dt)| *dt).max().unwrap();
            if best_due.map(|b| latest > b).unwrap_or(true) {
                best_due = Some(latest);
                let note = due
                    .iter()
                    .max_by_key(|(_, dt)| *dt)
                    .map(|(r, _)| r.note.clone())
                    .unwrap_or_default();
                let ids: Vec<i64> = due.iter().map(|(r, _)| r.id).collect();
                let message = if note.trim().is_empty() {
                    format!("Reminder · {}", task.title)
                } else {
                    format!("Reminder · {} - {}", task.title, note)
                };
                task_choice = Some((message, ids, stamp.clone()));
            }
        }
        if let Some((message, ids, stamp)) = task_choice {
            for id in ids {
                self.db.mark_reminder_fired(id, &stamp);
            }
            self.flash(message, cx);
            self.reload();
            cx.notify();
        }
    }

    fn ensure_reminder_ticker(&mut self, cx: &mut Context<Self>) {
        if self._reminder_task.is_some() {
            return;
        }
        self._reminder_task = Some(cx.spawn(async move |this, cx| loop {
            cx.background_executor()
                .timer(std::time::Duration::from_secs(20))
                .await;
            let _ = this.update(cx, |state, cx| state.check_reminders(cx));
        }));
    }

    pub(crate) fn commit_habit_value(&mut self, id: i64, cx: &mut Context<Self>) {
        let Some(raw) = self.habit_value_draft.remove(&id) else {
            return;
        };
        let mut text = raw.trim().replace(',', ".").to_string();
        if text.ends_with('.') {
            text.pop();
        }
        let value = if text.is_empty() {
            Some(0.0)
        } else {
            text.parse::<f64>().ok().filter(|v| v.is_finite() && *v >= 0.0)
        };
        let Some(value) = value else {
            self.flash("Progress wants a number like 24 or 1.5", cx);
            cx.notify();
            return;
        };
        let name = self
            .habits
            .iter()
            .find(|h| h.id == id)
            .map(|h| h.name.clone())
            .unwrap_or_default();
        let day = self.habit_active_day();
        match self.db.set_habit_log(id, &day, value) {
            Ok(_) => {
                self.reload();
                self.flash(format!("{} — {} · {}", name, trim_num(value), day), cx);
            }
            Err(err) => self.flash(format!("Could not save progress: {err}"), cx),
        }
        cx.notify();
    }

    pub(crate) fn cancel_habit_value(&mut self, id: i64, cx: &mut Context<Self>) {
        self.habit_value_draft.remove(&id);
        cx.notify();
    }

    pub(crate) fn bump_habit(&mut self, id: i64, delta: f64, cx: &mut Context<Self>) {
        if self.habit_value_draft.contains_key(&id) {
            self.commit_habit_value(id, cx);
        }
        let habit = self.habits.iter().find(|h| h.id == id).cloned();
        let Some(habit) = habit else { return };
        if habit.mode == "checklist" || habit.mode == "boolean" {
            self.toggle_habit_node(id, cx);
            return;
        }
        let day = self.habit_active_day();
        let amount = (self.raw_habit_amount(id, &day) + delta).max(0.0);
        match self.db.set_habit_log(id, &day, amount) {
            Ok(_) => {
                self.reload();
                if delta > 0.0 {
                    self.flash(
                        format!(
                            "{} · {} of {} {} · {}",
                            habit.name,
                            trim_num(amount),
                            trim_num(habit.goal),
                            habit.unit,
                            day
                        ),
                        cx,
                    );
                }
            }
            Err(err) => self.flash(format!("Could not log: {err}"), cx),
        }
        cx.notify();
    }

    pub(crate) fn submit_habit(&mut self, cx: &mut Context<Self>) {
        let raw = self.habit_form.trim().to_string();
        if raw.is_empty() {
            return;
        }
        let parts: Vec<&str> = raw
            .split(['·', '|', ','])
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .collect();
        let name = parts.first().copied().unwrap_or("Habit").to_string();
        let unit = parts
            .get(1)
            .map(|s| s.to_string())
            .unwrap_or_else(|| "times".into());
        let goal = parts
            .get(2)
            .and_then(|s| s.parse::<f64>().ok())
            .unwrap_or(1.0)
            .max(0.1);
        let step = if goal >= 10.0 { 5.0 } else { 1.0 };
        let Some(account) = self.account.as_ref().map(|a| a.id) else {
            return;
        };
        match self.db.insert_habit(account, &name, &unit, goal, step) {
            Ok(_) => {
                self.habit_form.clear();
                self.habit_form_open = false;
                self.reload();
                self.flash(format!("New habit · {name}"), cx);
            }
            Err(err) => self.flash(format!("Could not add: {err}"), cx),
        }
        cx.notify();
    }

    pub(crate) fn log_mood(&mut self, key: &str, cx: &mut Context<Self>) {
        let def = mood_def(key);
        let note = self.mood_note.trim().to_string();
        let Some(account) = self.account.as_ref().map(|a| a.id) else {
            return;
        };
        match self.db.insert_mood(account, def.key, def.emoji, &note, None) {
            Ok(_) => {
                self.mood_note.clear();
                self.reload();
                self.flash(format!("Mood · {}", def.line), cx);
            }
            Err(err) => self.flash(format!("Could not log: {err}"), cx),
        }
        cx.notify();
    }

    pub(crate) fn mood_editor_focus(&self, field: MoodField) -> &FocusHandle {
        match field {
            MoodField::Search => &self.mood_search_focus,
            MoodField::Note => &self.mood_edit_note_focus,
            MoodField::Svg => &self.mood_edit_svg_focus,
        }
    }

    pub(crate) fn open_mood_editor(
        &mut self,
        entry: Option<MoodEntry>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let today = self.mood_today().cloned();
        let (id, key, note, svg, ts) = match entry.or(today) {
            Some(entry) => (
                Some(entry.id),
                entry.key,
                entry.note,
                entry.svg.unwrap_or_default(),
                entry.ts.replace('T', " · "),
            ),
            None => (
                None,
                "calm".to_string(),
                String::new(),
                String::new(),
                Local::now().format("%Y-%m-%d · %H:%M").to_string(),
            ),
        };
        self.mood_editor = Some(MoodEditor {
            id,
            key,
            note,
            svg,
            search: String::new(),
            ts,
        });
        self.mood_field = MoodField::Search;
        self.mood_editor_focus.focus(window, cx);
        self.mood_search_focus.focus(window, cx);
        cx.notify();
    }

    pub(crate) fn open_new_mood_editor(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.mood_editor = Some(MoodEditor {
            id: None,
            key: "calm".to_string(),
            note: String::new(),
            svg: String::new(),
            search: String::new(),
            ts: Local::now().format("%Y-%m-%d · %H:%M").to_string(),
        });
        self.mood_field = MoodField::Search;
        self.mood_editor_focus.focus(window, cx);
        self.mood_search_focus.focus(window, cx);
        cx.notify();
    }

    pub(crate) fn close_mood_editor(&mut self, cx: &mut Context<Self>) {
        self.mood_editor = None;
        cx.notify();
    }

    pub(crate) fn mood_goto(
        &mut self,
        field: MoodField,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.mood_field = field;
        let handle = self.mood_editor_focus(field).clone();
        handle.focus(window, cx);
        cx.notify();
    }

    pub(crate) fn mood_key(
        &mut self,
        field: MoodField,
        ev: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.mood_field = field;
        if ev.keystroke.key == "escape" {
            self.close_mood_editor(cx);
            return;
        }
        if ev.keystroke.key == "enter" {
            match field {
                MoodField::Search => self.mood_goto(MoodField::Note, window, cx),
                MoodField::Note => self.mood_goto(MoodField::Svg, window, cx),
                MoodField::Svg => self.save_mood_editor(cx),
            }
            return;
        }
        if ev.keystroke.key == "backspace" {
            if let Some(editor) = self.mood_editor.as_mut() {
                match field {
                    MoodField::Search => {
                        editor.search.pop();
                    }
                    MoodField::Note => {
                        editor.note.pop();
                    }
                    MoodField::Svg => {
                        editor.svg.pop();
                    }
                }
            }
            cx.notify();
            return;
        }
        let Some(ch) = &ev.keystroke.key_char else { return };
        if ev.keystroke.modifiers.control || ev.keystroke.modifiers.platform {
            return;
        }
        let Some(ch) = ch.chars().next() else { return };
        if let Some(editor) = self.mood_editor.as_mut() {
            match field {
                MoodField::Search => editor.search.push(ch),
                MoodField::Note => editor.note.push(ch),
                MoodField::Svg => editor.svg.push(ch),
            }
        }
        cx.notify();
    }

    pub(crate) fn pick_mood_in_editor(&mut self, key: &str, cx: &mut Context<Self>) {
        if let Some(editor) = self.mood_editor.as_mut() {
            editor.key = key.to_string();
        }
        cx.notify();
    }

    pub(crate) fn save_mood_editor(&mut self, cx: &mut Context<Self>) {
        let Some(editor) = self.mood_editor.as_ref() else {
            return;
        };
        let def = mood_def(&editor.key);
        let svg = if editor.svg.trim().is_empty() {
            None
        } else {
            Some(editor.svg.trim())
        };
        let Some(account) = self.account.as_ref().map(|a| a.id) else {
            return;
        };
        let result = match editor.id {
            Some(id) => self
                .db
                .update_mood(id, def.key, def.emoji, &editor.note, svg),
            None => self.db.insert_mood(account, def.key, def.emoji, &editor.note, svg),
        };
        match result {
            Ok(_) => {
                self.mood_editor = None;
                self.reload();
                self.flash(format!("Mood · {}", def.line), cx);
            }
            Err(err) => self.flash(format!("Could not save: {err}"), cx),
        }
        cx.notify();
    }

    pub(crate) fn delete_mood_entry(&mut self, id: i64, cx: &mut Context<Self>) {
        if let Err(err) = self.db.delete_mood(id) {
            self.flash(format!("Could not delete: {err}"), cx);
            return;
        }
        self.mood_editor = None;
        self.reload();
        self.flash("Mood entry removed", cx);
        cx.notify();
    }

    pub(crate) fn apply_svg(&mut self, cx: &mut Context<Self>) {
        let raw = self.mood_svg.trim().to_string();
        if raw.is_empty() {
            return;
        }
        let today = day_of(0);
        let latest = self.moods.iter().find(|m| m.day == today).cloned();
        let value = Some(raw.as_str());
        let Some(account) = self.account.as_ref().map(|a| a.id) else {
            return;
        };
        let result = match latest {
            Some(entry) => self.db.set_mood_svg(entry.id, value),
            None => self
                .db
                .insert_mood(account, "calm", mood_def("calm").emoji, "", value),
        };
        match result {
            Ok(_) => {
                self.reload();
                self.flash("Mood mark saved", cx);
            }
            Err(err) => self.flash(format!("Could not save: {err}"), cx),
        }
        cx.notify();
    }

    // --------------------------------------------------------------- derived

    pub(crate) fn title_of(&self, id: i64) -> String {
        self.tasks
            .iter()
            .find(|t| t.id == id)
            .map(|t| t.title.clone())
            .unwrap_or_else(|| "task".into())
    }

    pub(crate) fn scope_count(&self) -> usize {
        self.tasks.iter().filter(|t| self.in_scope(t)).count()
    }

    pub(crate) fn open_count(&self) -> usize {
        self.tasks
            .iter()
            .filter(|t| self.in_scope(t) && !t.status.settled())
            .count()
    }

    pub(crate) fn settled_count(&self) -> usize {
        self.tasks
            .iter()
            .filter(|t| self.in_scope(t) && t.status.settled())
            .count()
    }

    pub(crate) fn done_today(&self) -> usize {
        let today = day_of(0);
        self.tasks
            .iter()
            .filter(|t| {
                t.done_at
                    .as_ref()
                    .map(|d| d.starts_with(&today))
                    .unwrap_or(false)
            })
            .count()
    }

    pub(crate) fn important_count(&self) -> usize {
        self.tasks
            .iter()
            .filter(|t| t.status == Status::Important && !t.status.settled())
            .count()
    }

    /// Tasks the ledger is currently looking at: always the active profile
    /// (or everything when no profile is pinned). Facets narrow this further.
    pub(crate) fn in_scope(&self, task: &TaskItem) -> bool {
        if self.active_profile.is_none() {
            return true;
        }
        let ids = self.profile_project_ids();
        task.project_ids.is_empty()
            || task.project_ids.iter().any(|p| ids.contains(p))
    }

    /// Everything but the status chip: project, priority, tags, profile, search.
    fn facets_pass(&self, task: &TaskItem) -> bool {
        let by_tags = self
            .tag_filter
            .iter()
            .all(|tag| task.tags.iter().any(|t| t == tag));
        by_tags && self.facets_without_tags(task)
    }

    /// The same facets minus tags, so the tag row can count its own options
    /// without narrowing to the tags already chosen.
    fn facets_without_tags(&self, task: &TaskItem) -> bool {
        let by_area = self
            .project_filter
            .map(|id| task.project_ids.contains(&id))
            .unwrap_or(true);
        let by_priority = self
            .priority_filter
            .map(|p| task.priority == p)
            .unwrap_or(true);
        let by_profile = self.in_scope(task);
        let q = self.search.trim().to_lowercase();
        let by_search = q.is_empty()
            || task.title.to_lowercase().contains(&q)
            || task.project.to_lowercase().contains(&q)
            || task.priority.label().contains(&q)
            || task.tags.iter().any(|t| t.contains(&q));
        by_area && by_priority && by_profile && by_search
    }

    fn passes(&self, task: &TaskItem) -> bool {
        let by_filter = match self.filter {
            TaskFilter::All => true,
            TaskFilter::Open => !task.status.settled(),
            TaskFilter::Settled => task.status.settled(),
        };
        by_filter && self.facets_pass(task)
    }

    /// (all, open, settled) for the current facets, ignoring the status chip.
    /// Keeps the Tasks header and its All/Open/Settled chips honest.
    pub(crate) fn facet_counts(&self) -> (usize, usize, usize) {
        let mut open = 0;
        let mut settled = 0;
        for task in self.tasks.iter().filter(|t| self.facets_pass(t)) {
            if task.status.settled() {
                settled += 1;
            } else {
                open += 1;
            }
        }
        (open + settled, open, settled)
    }

    /// Flattened tree rows: (TaskItem, depth). Ancestors of a match are kept so
    /// nesting stays legible while filtering.
    pub(crate) fn tree_rows(&self) -> Vec<(TaskItem, usize)> {
        let keep: HashSet<i64> = self
            .tasks
            .iter()
            .filter(|t| self.passes(t))
            .map(|t| t.id)
            .collect();
        self.rows_from_keep(keep)
    }

    /// Profile-scope rows for Today, deliberately ignoring Tasks-page facets.
    pub(crate) fn scope_rows(&self) -> Vec<(TaskItem, usize)> {
        let keep: HashSet<i64> = self
            .tasks
            .iter()
            .filter(|t| self.in_scope(t))
            .map(|t| t.id)
            .collect();
        self.rows_from_keep(keep)
    }

    fn rows_from_keep(&self, mut keep: HashSet<i64>) -> Vec<(TaskItem, usize)> {
        for id in keep.clone() {
            let mut cursor = self.tasks.iter().find(|t| t.id == id).and_then(|t| t.parent_id);
            while let Some(pid) = cursor {
                if !keep.insert(pid) {
                    break;
                }
                cursor = self.tasks.iter().find(|t| t.id == pid).and_then(|t| t.parent_id);
            }
        }
        if keep.is_empty() {
            return Vec::new();
        }

        fn walk(
            all: &[TaskItem],
            keep: &HashSet<i64>,
            parent: Option<i64>,
            depth: usize,
            out: &mut Vec<(TaskItem, usize)>,
        ) {
            for task in all.iter().filter(|t| t.parent_id == parent && keep.contains(&t.id)) {
                out.push((task.clone(), depth));
                walk(all, keep, Some(task.id), depth + 1, out);
            }
        }

        let mut out = Vec::new();
        walk(&self.tasks, &keep, None, 0, &mut out);
        out
    }

    pub(crate) fn area_counts(&self) -> Vec<(String, usize)> {
        let mut map: HashMap<String, usize> = HashMap::new();
        for task in &self.tasks {
            if task.project.trim().is_empty() {
                continue;
            }
            *map.entry(task.project.clone()).or_insert(0) += 1;
        }
        let mut rows: Vec<(String, usize)> = map.into_iter().collect();
        rows.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        rows.truncate(4);
        rows
    }

    /// Project ids that belong to the profile currently in focus. A project can
    /// sit in several workspaces, so membership is an intersection, not a chain.
    pub(crate) fn profile_project_ids(&self) -> HashSet<i64> {
        let Some(profile) = self.active_profile else {
            return self.projects.iter().map(|p| p.id).collect();
        };
        let workspaces: HashSet<i64> = self
            .workspaces
            .iter()
            .filter(|w| w.profile_ids.contains(&profile))
            .map(|w| w.id)
            .collect();
        self.projects
            .iter()
            .filter(|p| p.workspace_ids.iter().any(|w| workspaces.contains(w)))
            .map(|p| p.id)
            .collect()
    }

    /// Projects that belong to the profile currently in focus.
    pub(crate) fn profile_projects(&self) -> Vec<Project> {
        let Some(profile) = self.active_profile else {
            return Vec::new();
        };
        let workspaces: HashSet<i64> = self
            .workspaces
            .iter()
            .filter(|w| w.profile_ids.contains(&profile))
            .map(|w| w.id)
            .collect();
        self.projects
            .iter()
            .filter(|p| p.workspace_ids.iter().any(|w| workspaces.contains(w)))
            .cloned()
            .collect()
    }

    /// Workspaces + their projects for the active profile.
    pub(crate) fn profile_tree(&self) -> Vec<(Workspace, Vec<Project>)> {
        let Some(profile) = self.active_profile else {
            return Vec::new();
        };
        self.workspaces
            .iter()
            .filter(|w| w.profile_ids.contains(&profile))
            .map(|w| {
                let projects = self
                    .projects
                    .iter()
                    .filter(|p| p.workspace_ids.contains(&w.id))
                    .cloned()
                    .collect();
                (w.clone(), projects)
            })
            .collect()
    }

    pub(crate) fn project_task_count(&self, id: i64) -> usize {
        self.tasks
            .iter()
            .filter(|t| t.project_ids.contains(&id))
            .count()
    }

    /// Workspaces under the profile currently in focus.
    pub(crate) fn profile_workspaces(&self) -> Vec<Workspace> {
        let Some(profile) = self.active_profile else {
            return Vec::new();
        };
        self.workspaces
            .iter()
            .filter(|w| w.profile_ids.contains(&profile))
            .cloned()
            .collect()
    }

    /// The workspace in focus, falling back to the profile's first one.
    pub(crate) fn active_workspace_id(&self) -> Option<i64> {
        self.active_workspace
            .filter(|id| self.workspaces.iter().any(|w| w.id == *id))
            .or_else(|| self.profile_workspaces().first().map(|w| w.id))
    }

    /// Projects under the workspace in focus.
    pub(crate) fn workspace_projects(&self) -> Vec<Project> {
        let Some(ws) = self.active_workspace_id() else {
            return Vec::new();
        };
        self.projects
            .iter()
            .filter(|p| p.workspace_ids.contains(&ws))
            .cloned()
            .collect()
    }

    pub(crate) fn workspace_name(&self, id: i64) -> String {
        self.workspaces
            .iter()
            .find(|w| w.id == id)
            .map(|w| w.name.clone())
            .unwrap_or_default()
    }

    pub(crate) fn switch_workspace(&mut self, id: i64, cx: &mut Context<Self>) {
        self.active_workspace = Some(id);
        self.project_filter = None;
        self.tag_filter.clear();
        self.priority_filter = None;
        cx.notify();
    }

    pub(crate) fn profile_task_count(&self, profile: i64) -> usize {
        let ws: HashSet<i64> = self
            .workspaces
            .iter()
            .filter(|w| w.profile_ids.contains(&profile))
            .map(|w| w.id)
            .collect();
        let projects: HashSet<i64> = self
            .projects
            .iter()
            .filter(|p| p.workspace_ids.iter().any(|w| ws.contains(w)))
            .map(|p| p.id)
            .collect();
        self.tasks
            .iter()
            .filter(|t| t.project_ids.iter().any(|p| projects.contains(p)))
            .count()
    }

    /// Tags ordered by how often they are used.
    pub(crate) fn tag_counts(&self) -> Vec<(String, usize)> {
        let mut map: HashMap<String, usize> = HashMap::new();
        for task in self.tasks.iter().filter(|t| self.facets_without_tags(t)) {
            for tag in &task.tags {
                *map.entry(tag.clone()).or_insert(0) += 1;
            }
        }
        let mut rows: Vec<(String, usize)> = map.into_iter().collect();
        rows.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        rows
    }

    pub(crate) fn child_count(&self, id: i64) -> usize {
        self.tasks.iter().filter(|t| t.parent_id == Some(id)).count()
    }

    // --------------------------------------------------------------- habits

    pub(crate) fn habit_children(&self, id: i64) -> Vec<Habit> {
        self.habits
            .iter()
            .filter(|h| h.parent_id == Some(id))
            .cloned()
            .collect()
    }

    pub(crate) fn root_habits(&self) -> Vec<Habit> {
        self.habits
            .iter()
            .filter(|h| h.parent_id.is_none())
            .cloned()
            .collect()
    }

    pub(crate) fn root_habit_count(&self) -> usize {
        self.habits
            .iter()
            .filter(|h| h.parent_id.is_none())
            .count()
    }

    pub(crate) fn habit_descendant_ids(&self, id: i64) -> Vec<i64> {
        let mut out = vec![id];
        let mut index = 0;
        while index < out.len() {
            let current = out[index];
            for child in self.habits.iter().filter(|h| h.parent_id == Some(current)) {
                if !out.contains(&child.id) {
                    out.push(child.id);
                }
            }
            index += 1;
        }
        out
    }

    pub(crate) fn habit_leaf_ids(&self, id: i64) -> Vec<i64> {
        let children = self.habit_children(id);
        if children.is_empty() {
            return vec![id];
        }
        let mut out = Vec::new();
        for child in children {
            out.extend(self.habit_leaf_ids(child.id));
        }
        out
    }

    fn raw_habit_amount(&self, habit_id: i64, day: &str) -> f64 {
        self.logs
            .iter()
            .find(|l| l.habit_id == habit_id && l.day == day)
            .map(|l| l.amount)
            .unwrap_or(0.0)
    }

    fn habit_day_counts(&self, id: i64, day: &str) -> (usize, usize) {
        let Some(habit) = self.habits.iter().find(|h| h.id == id) else {
            return (0, 1);
        };
        let children = self.habit_children(id);
        if !children.is_empty() {
            let mut done = 0usize;
            let mut total = 0usize;
            for child in children {
                let (d, t) = self.habit_day_counts(child.id, day);
                done += d;
                total += t;
            }
            (done, total.max(1))
        } else {
            let target = if habit.mode == "checklist" || habit.mode == "boolean" {
                1.0
            } else {
                habit.goal.max(0.1)
            };
            let done = if self.raw_habit_amount(id, day) + 1e-9 >= target {
                1
            } else {
                0
            };
            (done, 1)
        }
    }

    /// Today's display value: raw quantity for Quantity habits, completed leaf
    /// count for Checklist parents, 0/1 for Checklist leaves.
    pub(crate) fn habit_day_value(&self, id: i64, day: &str) -> f64 {
        let Some(habit) = self.habits.iter().find(|h| h.id == id) else {
            return 0.0;
        };
        let children = self.habit_children(id);
        if !children.is_empty() {
            self.habit_day_counts(id, day).0 as f64
        } else if habit.mode == "checklist" || habit.mode == "boolean" {
            if self.raw_habit_amount(id, day) >= 1.0 {
                1.0
            } else {
                0.0
            }
        } else {
            self.raw_habit_amount(id, day)
        }
    }

    pub(crate) fn habit_day_goal_value(&self, id: i64) -> f64 {
        let Some(habit) = self.habits.iter().find(|h| h.id == id) else {
            return 1.0;
        };
        let children = self.habit_children(id);
        if !children.is_empty() {
            self.habit_day_counts(id, &day_of(0)).1 as f64
        } else if habit.mode == "checklist" || habit.mode == "boolean" {
            1.0
        } else {
            habit.goal.max(0.1)
        }
    }

    pub(crate) fn habit_day_ratio(&self, id: i64, day: &str) -> f32 {
        let Some(habit) = self.habits.iter().find(|h| h.id == id) else {
            return 0.0;
        };
        if self.habit_exempt(id, day) {
            return 1.0;
        }
        let children = self.habit_children(id);
        if !children.is_empty() {
            let (done, total) = self.habit_day_counts(id, day);
            (done as f32 / total.max(1) as f32).clamp(0.0, 1.0)
        } else if habit.mode == "checklist" || habit.mode == "boolean" {
            if self.raw_habit_amount(id, day) >= 1.0 {
                1.0
            } else {
                0.0
            }
        } else {
            (self.raw_habit_amount(id, day) / habit.goal.max(0.1)).clamp(0.0, 1.0) as f32
        }
    }

    pub(crate) fn habit_today(&self, habit_id: i64) -> f64 {
        self.habit_day_value(habit_id, &day_of(0))
    }

    /// Seven-day completion ratios, oldest first.
    pub(crate) fn habit_week(&self, habit_id: i64) -> Vec<f32> {
        (0..7)
            .rev()
            .map(|offset| self.habit_day_ratio(habit_id, &day_of(offset)))
            .collect()
    }

    /// Last 30 days of a habit, oldest first, as completion ratios.
    pub(crate) fn habit_month(&self, habit_id: i64) -> Vec<f32> {
        (0..30)
            .rev()
            .map(|offset| self.habit_day_ratio(habit_id, &day_of(offset)))
            .collect()
    }

    pub(crate) fn habit_days_kept(&self, habit_id: i64) -> usize {
        let ids = self.habit_descendant_ids(habit_id);
        let mut days: HashSet<String> = HashSet::new();
        for log in self
            .logs
            .iter()
            .filter(|l| ids.contains(&l.habit_id) && l.amount > 0.0)
        {
            days.insert(log.day.clone());
        }
        days.into_iter()
            .filter(|day| self.habit_day_ratio(habit_id, day) >= 0.999)
            .count()
    }

    pub(crate) fn habit_rate(&self, habit_id: i64) -> f32 {
        let week = self.habit_week(habit_id);
        let grace = self
            .habits
            .iter()
            .find(|habit| habit.id == habit_id)
            .map(|habit| habit.grace_days.max(0) as usize)
            .unwrap_or(0);
        crate::views::wellbeing::grace_average(&week, grace)
    }

    /// True when a day does not count against a habit: a per-day skip, or any
    /// account-wide pause range that covers the day.
    pub(crate) fn habit_exempt(&self, habit_id: i64, day: &str) -> bool {
        if self.habit_skips.contains(&(habit_id, day.to_string())) {
            return true;
        }
        self.pauses.iter().any(|pause| {
            day >= pause.start_day.as_str() && day <= pause.end_day.as_str()
        })
    }

    pub(crate) fn toggle_habit_skip_today(&mut self, habit_id: i64, cx: &mut Context<Self>) {
        let Some(habit) = self.habits.iter().find(|h| h.id == habit_id).cloned() else {
            return;
        };
        let today = day_of(0);
        let key = (habit_id, today.clone());
        let skipped = !self.habit_skips.contains(&key);
        let _ = self.db.set_habit_skip(habit_id, &today, skipped);
        self.reload();
        self.flash(
            format!(
                "{} · {}",
                if skipped { "Skipped today" } else { "Unskipped today" },
                habit.name
            ),
            cx,
        );
        cx.notify();
    }

    pub(crate) fn pause_habits(&mut self, days: i64, cx: &mut Context<Self>) {
        let Some(account) = self.account.as_ref().map(|a| a.id) else {
            return;
        };
        let today = Local::now().date_naive();
        let start = today.format("%Y-%m-%d").to_string();
        let end = (today + Duration::days(days.max(1) - 1))
            .format("%Y-%m-%d")
            .to_string();
        let label = format!("Paused for {days} days");
        if let Err(err) = self.db.add_pause(account, &start, &end, &label) {
            self.flash(format!("Could not pause habits: {err}"), cx);
        } else {
            self.reload();
            self.flash(format!("Habits paused through {end} · exempt days count as kept"), cx);
        }
        cx.notify();
    }

    pub(crate) fn resume_habits(&mut self, cx: &mut Context<Self>) {
        let Some(account) = self.account.as_ref().map(|a| a.id) else {
            return;
        };
        let had = !self.pauses.is_empty();
        let _ = self.db.clear_pauses(account);
        self.reload();
        self.flash(
            if had {
                "Habit tracking resumed · pauses cleared"
            } else {
                "No active habit pauses"
            },
            cx,
        );
        cx.notify();
    }

    pub(crate) fn export_insights_png(&mut self, cx: &mut Context<Self>) {
        use crate::views::png_export::{rgba_from_hsla, render_insights_png, InsightsPngData};
        let pal = self.pal();
        let rgba = |color: gpui_kit::Hsla| rgba_from_hsla(color.h, color.s, color.l, color.a);
        let total = self.tasks.len();
        let settled = self.settled_count();
        let roots = self.root_habits();
        let heat = crate::views::heatmap::build_heatmap(Local::now().date_naive(), 30, |day| {
            if roots.is_empty() {
                0.0
            } else {
                roots
                    .iter()
                    .map(|habit| self.habit_day_ratio(habit.id, day))
                    .sum::<f32>()
                    / roots.len() as f32
            }
        });
        let data = InsightsPngData {
            bg: rgba(crate::theme::c(pal.bg)),
            surface: rgba(crate::theme::c(pal.surface)),
            line: rgba(crate::theme::c(pal.line)),
            text: rgba(crate::theme::c(pal.text)),
            muted: rgba(crate::theme::c(pal.text_3)),
            accent: rgba(crate::theme::c(pal.accent)),
            olive: rgba(crate::theme::c(pal.olive)),
            teal: rgba(crate::theme::c(pal.teal)),
            blue: rgba(crate::theme::c(pal.blue)),
            plum: rgba(crate::theme::c(pal.plum)),
            tasks_total: total,
            settled,
            habits_done: self.habits_done_today(),
            habits_total: self.root_habit_count(),
            mood_avg: self.mood_avg(30),
            week_rhythm: self.week_rhythm(),
            statuses: self
                .status_counts()
                .into_iter()
                .map(|(status, count)| (status.label().to_string(), count))
                .collect(),
            mood_series: self.mood_series(30),
            heatmap: heat
                .columns
                .iter()
                .map(|column| {
                    column
                        .iter()
                        .map(|cell| if cell.active { cell.level } else { u8::MAX })
                        .collect()
                })
                .collect(),
        };
        let img = render_insights_png(&data);
        let dir = self.db.exports_dir();
        let stamp = Local::now().format("%Y%m%d-%H%M%S").to_string();
        let result = std::fs::create_dir_all(&dir).map_err(|err| err.to_string()).and_then(|_| {
            let mut name = format!("lattice-insights-{stamp}.png");
            let mut suffix = 1;
            while dir.join(&name).exists() {
                name = format!("lattice-insights-{stamp}-{suffix}.png");
                suffix += 1;
            }
            img.save(dir.join(&name))
                .map(|_| name)
                .map_err(|err| err.to_string())
        });
        match result {
            Ok(name) => self.flash(
                format!("Insights PNG exported · exports/{name} · {}x{}", crate::views::png_export::PNG_W, crate::views::png_export::PNG_H),
                cx,
            ),
            Err(err) => self.flash(format!("Could not export PNG: {err}"), cx),
        }
        cx.notify();
    }

    pub(crate) fn export_mood_journal_csv(&mut self, cx: &mut Context<Self>) {
        let mut rows: Vec<crate::views::export::MoodJournalRow> = self
            .moods
            .iter()
            .map(|mood| {
                let def = crate::model::mood_def(&mood.key);
                crate::views::export::MoodJournalRow {
                    day: mood.day.clone(),
                    ts: mood.ts.clone(),
                    mood: def.label.to_string(),
                    score: def.score,
                    tags: crate::views::wellbeing::extract_mood_tags(&mood.note),
                    note: mood.note.clone(),
                }
            })
            .collect();
        rows.sort_by(|a, b| a.ts.cmp(&b.ts));
        let csv = crate::views::export::build_mood_journal_csv(&rows);
        let dir = self.db.exports_dir();
        let stamp = Local::now().format("%Y%m%d-%H%M%S").to_string();
        let write_result = std::fs::create_dir_all(&dir).and_then(|_| {
            let mut name = format!("lattice-mood-journal-{stamp}.csv");
            let mut suffix = 1;
            while dir.join(&name).exists() {
                name = format!("lattice-mood-journal-{stamp}-{suffix}.csv");
                suffix += 1;
            }
            std::fs::write(dir.join(&name), csv.as_bytes())?;
            Ok(name)
        });
        match write_result {
            Ok(name) => {
                cx.write_to_clipboard(ClipboardItem::new_string(csv));
                self.flash(
                    format!(
                        "Mood journal exported · exports/{name} · {} entries · copied",
                        rows.len()
                    ),
                    cx,
                );
            }
            Err(err) => self.flash(format!("Could not export mood journal: {err}"), cx),
        }
        cx.notify();
    }

    pub(crate) fn habits_done_today(&self) -> usize {
        let today = day_of(0);
        self.root_habits()
            .iter()
            .filter(|h| self.habit_day_ratio(h.id, &today) >= 0.999)
            .count()
    }

    /// Days in the last 30 with at least one habit check-in.
    pub(crate) fn rhythm_days(&self) -> usize {
        let horizon = day_of(29);
        let mut days: HashSet<&str> = HashSet::new();
        for log in &self.logs {
            if log.amount > 0.0
                && log.day.as_str() >= horizon.as_str()
                && self.habits.iter().any(|h| h.id == log.habit_id)
            {
                days.insert(log.day.as_str());
            }
        }
        days.len()
    }

    /// Seven-day completion ratio, oldest first, plus day initials.
    pub(crate) fn week_bars(&self) -> Vec<(String, f32)> {
        let roots = self.root_habits();
        if roots.is_empty() {
            return Vec::new();
        }
        (0..7)
            .rev()
            .map(|offset| {
                let day = day_of(offset);
                let initial = (Local::now() - Duration::days(offset))
                    .format("%a")
                    .to_string()
                    .chars()
                    .next()
                    .unwrap_or('·')
                    .to_string();
                let mut sum = 0.0f32;
                for habit in &roots {
                    sum += self.habit_day_ratio(habit.id, &day);
                }
                (initial, sum / roots.len() as f32)
            })
            .collect()
    }

    pub(crate) fn week_rhythm(&self) -> f32 {
        let bars = self.week_bars();
        if bars.is_empty() {
            return 0.0;
        }
        bars.iter().map(|(_, v)| v).sum::<f32>() / bars.len() as f32
    }

    // ----------------------------------------------------------------- moods

    pub(crate) fn mood_today(&self) -> Option<&MoodEntry> {
        let today = day_of(0);
        self.moods.iter().find(|m| m.day == today)
    }

    pub(crate) fn mood_series(&self, days: usize) -> Vec<f32> {
        let mut by_day: HashMap<&str, (f32, f32)> = HashMap::new();
        for mood in &self.moods {
            let score = mood_def(&mood.key).score as f32;
            let entry = by_day.entry(mood.day.as_str()).or_insert((0.0, 0.0));
            entry.0 += score;
            entry.1 += 1.0;
        }
        let mut series = Vec::with_capacity(days);
        let mut last = 3.6f32;
        for offset in (0..days).rev() {
            let day = day_of(offset as i64);
            if let Some((sum, count)) = by_day.get(day.as_str()) {
                last = sum / count.max(1.0);
            }
            series.push(last);
        }
        series
    }

    pub(crate) fn mood_avg(&self, days: usize) -> f32 {
        let series = self.mood_series(days);
        if series.is_empty() {
            return 0.0;
        }
        series.iter().sum::<f32>() / series.len() as f32
    }

    pub(crate) fn mood_streak(&self) -> usize {
        let mut days: HashSet<&str> = HashSet::new();
        for mood in &self.moods {
            days.insert(mood.day.as_str());
        }
        let mut streak = 0;
        for offset in 0..60 {
            let day = day_of(offset);
            if days.contains(day.as_str()) {
                streak += 1;
            } else {
                break;
            }
        }
        streak
    }

    pub(crate) fn mood_counts(&self) -> Vec<(MoodDef, usize)> {
        MOODS
            .iter()
            .map(|def| {
                let count = self.moods.iter().filter(|m| m.key == def.key).count();
                (*def, count)
            })
            .filter(|(_, count)| *count > 0)
            .collect()
    }

    // --------------------------------------------------------------- status

    pub(crate) fn group_counts(&self) -> Vec<(StatusGroup, usize)> {
        StatusGroup::ALL
            .iter()
            .map(|group| {
                let count = self
                    .tasks
                    .iter()
                    .filter(|t| t.status.group() == *group)
                    .count();
                (*group, count)
            })
            .collect()
    }

    pub(crate) fn status_counts(&self) -> Vec<(Status, usize)> {
        Status::all_with_custom()
            .into_iter()
            .map(|status| {
                let count = self.tasks.iter().filter(|t| t.status == status).count();
                (status, count)
            })
            .collect()
    }

    pub(crate) fn mood_mark(&self) -> Option<Vec<u8>> {
        let entry = self.mood_today()?;
        let svg = entry.svg.as_ref()?;
        let path = svg.trim();
        let path = path.strip_prefix("file://").unwrap_or(path);
        let path = path.trim_start_matches('/');
        let path = if cfg!(windows) {
            path.replace('/', "\\")
        } else {
            path.to_string()
        };
        std::fs::read(&path).ok()
    }

    // ---------------------------------------------------------------- profile

    pub(crate) fn open_profile(&mut self, cx: &mut Context<Self>) {
        if let Some(account) = &self.account {
            self.profile_name = account.name.clone();
            self.profile_email = account.email.clone();
        }
        self.profile_old.clear();
        self.profile_new.clear();
        self.profile_error = None;
        self.snapshots = self.db.list_snapshots();
        if self.cloud.provider.is_empty() {
            self.cloud.provider = "Google Drive".into();
        }
        self.cloud_access = self.cloud.access_token.clone();
        self.cloud_refresh = self.cloud.refresh_token.clone();
        self.cloud_client = self.cloud.client_id.clone();
        self.cloud_secret = self.cloud.client_secret.clone();
        self.sync_folder = if self.sync.folder.is_empty() {
            self.sync.default_folder().unwrap_or_default()
        } else {
            self.sync.folder.clone()
        };
        self.sync_url = self.sync.dav_url.clone();
        self.sync_user = self.sync.dav_user.clone();
        self.sync_pass = self.sync.dav_pass.clone();
        self.view = Page::Profile;
        cx.notify();
    }

    pub(crate) fn profile_focus(&self, field: ProfileField) -> &FocusHandle {
        match field {
            ProfileField::Name => &self.profile_name_focus,
            ProfileField::Email => &self.profile_email_focus,
            ProfileField::OldPassword => &self.profile_old_focus,
            ProfileField::NewPassword => &self.profile_new_focus,
            ProfileField::CloudAccess => &self.cloud_access_focus,
            ProfileField::CloudRefresh => &self.cloud_refresh_focus,
            ProfileField::CloudClient => &self.cloud_client_focus,
            ProfileField::CloudSecret => &self.cloud_secret_focus,
            ProfileField::SyncFolder => &self.sync_folder_focus,
            ProfileField::DavUrl => &self.sync_url_focus,
            ProfileField::DavUser => &self.sync_user_focus,
            ProfileField::DavPass => &self.sync_pass_focus,
        }
    }

    pub(crate) fn profile_goto(
        &mut self,
        field: ProfileField,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.profile_field = field;
        self.profile_focus(field).clone().focus(window, cx);
        cx.notify();
    }

    pub(crate) fn profile_key(
        &mut self,
        field: ProfileField,
        ev: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.profile_field = field;
        let command = ev.keystroke.modifiers.control || ev.keystroke.modifiers.platform;
        if command && ev.keystroke.key.eq_ignore_ascii_case("v") {
            if let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) {
                let text = text.trim().to_string();
                match field {
                    ProfileField::Name => self.profile_name.push_str(&text),
                    ProfileField::Email => self.profile_email.push_str(&text),
                    ProfileField::OldPassword => self.profile_old.push_str(&text),
                    ProfileField::NewPassword => self.profile_new.push_str(&text),
                    ProfileField::CloudAccess => self.cloud_access.push_str(&text),
                    ProfileField::CloudRefresh => self.cloud_refresh.push_str(&text),
                    ProfileField::CloudClient => self.cloud_client.push_str(&text),
                    ProfileField::CloudSecret => self.cloud_secret.push_str(&text),
                    ProfileField::SyncFolder => self.sync_folder.push_str(&text),
                    ProfileField::DavUrl => self.sync_url.push_str(&text),
                    ProfileField::DavUser => self.sync_user.push_str(&text),
                    ProfileField::DavPass => self.sync_pass.push_str(&text),
                }
                cx.notify();
            }
            return;
        }
        if ev.keystroke.key == "escape" {
            self.profile_error = None;
            cx.notify();
            return;
        }
        if ev.keystroke.key == "enter" {
            match field {
                ProfileField::Name => self.profile_goto(ProfileField::Email, window, cx),
                ProfileField::Email => self.save_profile_account(cx),
                ProfileField::OldPassword => self.profile_goto(ProfileField::NewPassword, window, cx),
                ProfileField::NewPassword => self.change_profile_password(cx),
                ProfileField::CloudAccess => self.profile_goto(ProfileField::CloudRefresh, window, cx),
                ProfileField::CloudRefresh => self.profile_goto(ProfileField::CloudClient, window, cx),
                ProfileField::CloudClient => self.profile_goto(ProfileField::CloudSecret, window, cx),
                ProfileField::CloudSecret => self.save_cloud_tokens(cx),
                ProfileField::SyncFolder => self.save_sync_config(cx),
                ProfileField::DavUrl => self.profile_goto(ProfileField::DavUser, window, cx),
                ProfileField::DavUser => self.profile_goto(ProfileField::DavPass, window, cx),
                ProfileField::DavPass => self.save_sync_config(cx),
            }
            return;
        }
        if ev.keystroke.key == "backspace" {
            match field {
                ProfileField::Name => {
                    self.profile_name.pop();
                }
                ProfileField::Email => {
                    self.profile_email.pop();
                }
                ProfileField::OldPassword => {
                    self.profile_old.pop();
                }
                ProfileField::NewPassword => {
                    self.profile_new.pop();
                }
                ProfileField::CloudAccess => {
                    self.cloud_access.pop();
                }
                ProfileField::CloudRefresh => {
                    self.cloud_refresh.pop();
                }
                ProfileField::CloudClient => {
                    self.cloud_client.pop();
                }
                ProfileField::CloudSecret => {
                    self.cloud_secret.pop();
                }
                ProfileField::SyncFolder => {
                    self.sync_folder.pop();
                }
                ProfileField::DavUrl => {
                    self.sync_url.pop();
                }
                ProfileField::DavUser => {
                    self.sync_user.pop();
                }
                ProfileField::DavPass => {
                    self.sync_pass.pop();
                }
            }
            cx.notify();
            return;
        }
        let Some(ch) = &ev.keystroke.key_char else { return };
        if command {
            return;
        }
        let Some(ch) = ch.chars().next() else { return };
        match field {
            ProfileField::Name => self.profile_name.push(ch),
            ProfileField::Email => self.profile_email.push(ch),
            ProfileField::OldPassword => self.profile_old.push(ch),
            ProfileField::NewPassword => self.profile_new.push(ch),
            ProfileField::CloudAccess => self.cloud_access.push(ch),
            ProfileField::CloudRefresh => self.cloud_refresh.push(ch),
            ProfileField::CloudClient => self.cloud_client.push(ch),
            ProfileField::CloudSecret => self.cloud_secret.push(ch),
            ProfileField::SyncFolder => self.sync_folder.push(ch),
            ProfileField::DavUrl => self.sync_url.push(ch),
            ProfileField::DavUser => self.sync_user.push(ch),
            ProfileField::DavPass => self.sync_pass.push(ch),
        }
        cx.notify();
    }

    pub(crate) fn save_profile_account(&mut self, cx: &mut Context<Self>) {
        let Some(account) = self.account.as_ref() else { return };
        let name = self.profile_name.trim().to_string();
        let email = self.profile_email.trim().to_string();
        if name.is_empty() || !email.contains('@') {
            self.profile_error = Some("A name and a valid email, please.".into());
            cx.notify();
            return;
        }
        match self.db.update_account(account.id, &name, &email) {
            Ok(_) => {
                self.accounts = self.db.load_accounts().unwrap_or_default();
                self.account = self.db.account_by_id(account.id).ok().flatten();
                self.profile_error = None;
                self.flash("Account updated", cx);
            }
            Err(err) => self.profile_error = Some(format!("{err}")),
        }
        cx.notify();
    }

    pub(crate) fn change_profile_password(&mut self, cx: &mut Context<Self>) {
        let Some(account) = self.account.as_ref() else { return };
        let old = self.profile_old.clone();
        let new = self.profile_new.clone();
        if new.chars().count() < 4 {
            self.profile_error = Some("The new password needs at least 4 characters.".into());
            cx.notify();
            return;
        }
        match self.db.change_password(account.id, &old, &new) {
            Ok(true) => {
                self.profile_old.clear();
                self.profile_new.clear();
                self.profile_error = None;
                self.flash("Password changed", cx);
            }
            Ok(false) => self.profile_error = Some("The current password is not right.".into()),
            Err(err) => self.profile_error = Some(format!("{err}")),
        }
        cx.notify();
    }

    // -------------------------------------------------------- archive & repair

    pub(crate) fn export_archive(&mut self, cx: &mut Context<Self>) {
        let json = match self.db.export_archive_json() {
            Ok(json) => json,
            Err(err) => {
                self.flash(format!("Could not build archive: {err}"), cx);
                cx.notify();
                return;
            }
        };
        let dir = self.db.exports_dir();
        let stamp = Local::now().format("%Y%m%d-%H%M%S").to_string();
        let write_result = std::fs::create_dir_all(&dir).and_then(|_| {
            let mut name = format!("lattice-archive-{stamp}.json");
            let mut suffix = 1;
            while dir.join(&name).exists() {
                name = format!("lattice-archive-{stamp}-{suffix}.json");
                suffix += 1;
            }
            std::fs::write(dir.join(&name), json.as_bytes())?;
            Ok(name)
        });
        match write_result {
            Ok(name) => self.flash(
                format!("Archive exported · exports/{name} · {}", crate::files::fmt_size(json.len() as u64)),
                cx,
            ),
            Err(err) => self.flash(format!("Could not write archive: {err}"), cx),
        }
        cx.notify();
    }

    pub(crate) fn import_latest_archive(&mut self, cx: &mut Context<Self>) {
        let dir = self.db.exports_dir();
        let latest = std::fs::read_dir(&dir).ok().and_then(|entries| {
            let mut names: Vec<String> = entries
                .flatten()
                .filter_map(|entry| entry.file_name().into_string().ok())
                .filter(|name| name.starts_with("lattice-archive-") && name.ends_with(".json"))
                .collect();
            names.sort();
            names.pop()
        });
        let Some(name) = latest else {
            self.flash("No archive in exports/ — export one first", cx);
            cx.notify();
            return;
        };
        let path = dir.join(&name);
        let text = match std::fs::read_to_string(&path) {
            Ok(text) => text,
            Err(err) => {
                self.flash(format!("Could not read archive: {err}"), cx);
                cx.notify();
                return;
            }
        };
        let account_id = self.account.as_ref().map(|a| a.id);
        let _ = self.db.create_snapshot();
        match self.db.import_archive_json(&text) {
            Ok(rows) => {
                self.refresh_snapshots();
                self.account = account_id.and_then(|id| self.db.account_by_id(id).ok().flatten());
                if self.account.is_none() {
                    self.sign_out(cx);
                    self.flash("Archive imported · sign in again", cx);
                    return;
                }
                self.reload();
                self.flash(format!("Archive imported · {rows} rows from {name}"), cx);
            }
            Err(err) => self.flash(format!("Could not import archive: {err}"), cx),
        }
        cx.notify();
    }

    pub(crate) fn repair_database(&mut self, cx: &mut Context<Self>) {
        match self.db.repair_database() {
            Ok(report) => {
                self.refresh_snapshots();
                self.reload();
                self.flash(format!("Repaired · {report}"), cx);
            }
            Err(err) => self.flash(format!("Repair failed: {err}"), cx),
        }
        cx.notify();
    }

    // --------------------------------------------------------------- snapshots

    pub(crate) fn refresh_snapshots(&mut self) {
        self.snapshots = self.db.list_snapshots();
    }

    pub(crate) fn backup_now(&mut self, cx: &mut Context<Self>) {
        match self.db.create_snapshot() {
            Ok(snapshot) => {
                self.refresh_snapshots();
                self.flash(format!("Snapshot · {}", snapshot.name), cx);
            }
            Err(err) => self.flash(format!("Could not snapshot: {err}"), cx),
        }
        cx.notify();
    }

    pub(crate) fn restore_snapshot(&mut self, path: String, cx: &mut Context<Self>) {
        let account_id = self.account.as_ref().map(|a| a.id);
        // Safety net: keep the state we are about to leave.
        let _ = self.db.create_snapshot();
        match self.db.restore_snapshot(Path::new(&path)) {
            Ok(_) => {
                self.refresh_snapshots();
                self.account = account_id
                    .and_then(|id| self.db.account_by_id(id).ok().flatten());
                if self.account.is_none() {
                    self.sign_out(cx);
                    self.flash("Snapshot restored · sign in again", cx);
                    return;
                }
                self.reload();
                if let Some(account) = &self.account {
                    self.profile_name = account.name.clone();
                    self.profile_email = account.email.clone();
                }
                self.view = Page::Profile;
                self.flash("Snapshot restored", cx);
            }
            Err(err) => self.flash(format!("Could not restore: {err}"), cx),
        }
        cx.notify();
    }

    pub(crate) fn verify_latest_snapshot(&mut self, cx: &mut Context<Self>) {
        let Some(snapshot) = self.snapshots.first().cloned() else {
            self.flash("No snapshots to verify — take a snapshot first", cx);
            cx.notify();
            return;
        };
        match self.db.verify_snapshot(Path::new(&snapshot.path)) {
            Ok(result) if result.eq_ignore_ascii_case("ok") => {
                self.flash(format!("Verified · {} passed SQLite integrity check", snapshot.name), cx)
            }
            Ok(result) => self.flash(format!("Backup needs attention · {result}"), cx),
            Err(err) => self.flash(format!("Could not verify backup: {err}"), cx),
        }
        cx.notify();
    }

    pub(crate) fn verify_snapshot_at(&mut self, path: String, cx: &mut Context<Self>) {
        let name = Path::new(&path)
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| "snapshot".to_string());
        match self.db.verify_snapshot(Path::new(&path)) {
            Ok(result) if result.eq_ignore_ascii_case("ok") => {
                self.flash(format!("Verified · {name} passed SQLite integrity check"), cx)
            }
            Ok(result) => self.flash(format!("{name} needs attention · {result}"), cx),
            Err(err) => self.flash(format!("Could not verify {name}: {err}"), cx),
        }
        cx.notify();
    }

    pub(crate) fn verify_live_database(&mut self, cx: &mut Context<Self>) {
        match self.db.verify_live() {
            Ok(result) if result.eq_ignore_ascii_case("ok") => {
                self.flash("Database is healthy · integrity check passed", cx)
            }
            Ok(result) => self.flash(format!("Database needs attention · {result}"), cx),
            Err(err) => self.flash(format!("Could not check database: {err}"), cx),
        }
        cx.notify();
    }

    pub(crate) fn rotate_snapshots(&mut self, cx: &mut Context<Self>) {
        match self.db.prune_snapshots(8) {
            Ok(0) => self.flash("Backups already lean — nothing older than the last 8", cx),
            Ok(removed) => {
                self.refresh_snapshots();
                self.flash(
                    format!(
                        "Rotated backups · removed {removed} older snapshot{}",
                        if removed == 1 { "" } else { "s" }
                    ),
                    cx,
                );
            }
            Err(err) => self.flash(format!("Could not rotate backups: {err}"), cx),
        }
        cx.notify();
    }

    pub(crate) fn remove_snapshot(&mut self, path: String, cx: &mut Context<Self>) {
        match self.db.delete_snapshot(Path::new(&path)) {
            Ok(_) => {
                self.refresh_snapshots();
                self.flash("Snapshot deleted", cx);
            }
            Err(err) => self.flash(format!("Could not delete: {err}"), cx),
        }
        cx.notify();
    }

    // ------------------------------------------------------------ cloud sync

    fn persist_cloud(&mut self) {
        self.cloud.access_token = self.cloud_access.trim().to_string();
        self.cloud.refresh_token = self.cloud_refresh.trim().to_string();
        self.cloud.client_id = self.cloud_client.trim().to_string();
        self.cloud.client_secret = self.cloud_secret.trim().to_string();
        if let Ok(json) = serde_json::to_string(&self.cloud) {
            self.db.set_setting("cloud", &json);
        }
    }

    pub(crate) fn select_cloud_provider(&mut self, provider: &str, cx: &mut Context<Self>) {
        if self.cloud.provider == provider {
            return;
        }
        self.cloud.provider = provider.to_string();
        self.cloud.access_token.clear();
        self.cloud.refresh_token.clear();
        self.cloud.account_label.clear();
        self.cloud.expires_at = 0;
        self.cloud_access.clear();
        self.cloud_refresh.clear();
        self.cloud_note = Some(format!(
            "Paste a {} access token below",
            provider
        ));
        self.persist_cloud();
        cx.notify();
    }

    pub(crate) fn save_cloud_tokens(&mut self, cx: &mut Context<Self>) {
        if self.cloud_access.trim().is_empty() && self.cloud_refresh.trim().is_empty() {
            self.cloud_note = Some("Paste an access token (or a refresh token) first".into());
            cx.notify();
            return;
        }
        self.cloud.access_token = self.cloud_access.trim().to_string();
        self.cloud.refresh_token = self.cloud_refresh.trim().to_string();
        self.cloud.client_id = self.cloud_client.trim().to_string();
        self.cloud.client_secret = self.cloud_secret.trim().to_string();
        self.cloud.expires_at = 0;
        self.cloud.account_label.clear();
        // A refresh token alone is enough: mint the first access token now.
        if self.cloud.access_token.is_empty() && !self.cloud.refresh_token.is_empty() {
            match cloud::refresh(&self.cloud) {
                Ok(tokens) => {
                    self.cloud.access_token = tokens.access_token;
                    self.cloud.refresh_token = tokens.refresh_token;
                    self.cloud.expires_at = tokens.expires_at;
                    self.cloud_access = self.cloud.access_token.clone();
                    self.cloud_refresh = self.cloud.refresh_token.clone();
                }
                Err(err) => {
                    self.cloud_note = Some(format!("Token saved, refresh failed · {err}"));
                    self.persist_cloud();
                    cx.notify();
                    return;
                }
            }
        }
        self.persist_cloud();        let provider = self.cloud.provider.clone();
        self.cloud_note = Some(match self.cloud.account_label.as_str() {
            "" => format!("Token saved for {provider}"),
            label => format!("Connected · {label} · {provider}"),
        });
        self.flash("Cloud token saved", cx);
        cx.notify();
    }

    pub(crate) fn disconnect_cloud(&mut self, cx: &mut Context<Self>) {
        self.cloud.access_token.clear();
        self.cloud.refresh_token.clear();
        self.cloud.client_id.clear();
        self.cloud.client_secret.clear();
        self.cloud.account_label.clear();
        self.cloud.expires_at = 0;
        self.cloud_access.clear();
        self.cloud_refresh.clear();
        self.cloud_client.clear();
        self.cloud_secret.clear();
        self.persist_cloud();
        self.cloud_note = Some("Disconnected · tokens removed".into());
        self.flash("Cloud disconnected", cx);
        cx.notify();
    }

    /// Refresh the access token when the provider said it was expiring (or when
    /// only a refresh token exists). Returns a user-facing error otherwise.
    fn ensure_cloud(&mut self) -> Result<(), String> {
        if !self.cloud.connected() && self.cloud.refresh_token.is_empty() {
            return Err("Paste an access token first".into());
        }
        let needs_refresh = self.cloud.expires_at == 0 && !self.cloud.refresh_token.is_empty()
            || self.cloud.expiring();
        if needs_refresh {
            if self.cloud.refresh_token.is_empty() {
                return Err("The access token expired; paste a fresh one".into());
            }
            let tokens = cloud::refresh(&self.cloud)?;
            self.cloud.access_token = tokens.access_token;
            self.cloud.refresh_token = tokens.refresh_token;
            self.cloud.expires_at = tokens.expires_at;
            self.cloud_access = self.cloud.access_token.clone();
            self.cloud_refresh = self.cloud.refresh_token.clone();
            self.persist_cloud();
        }
        Ok(())
    }

    pub(crate) fn cloud_backup_now(&mut self, cx: &mut Context<Self>) {
        if let Err(err) = self.ensure_cloud() {
            self.cloud_note = Some(format!("Sync failed · {err}"));
            self.flash(format!("Cloud sync: {err}"), cx);
            cx.notify();
            return;
        }
        let snapshot = match self.db.create_snapshot() {
            Ok(snapshot) => snapshot,
            Err(err) => {
                self.cloud_note = Some(format!("Snapshot failed · {err}"));
                cx.notify();
                return;
            }
        };
        self.refresh_snapshots();
        match cloud::upload(&self.cloud, &snapshot) {
            Ok(name) => {
                self.cloud_note = Some(format!("Uploaded {name} to {}", self.cloud.provider));
                self.flash("Snapshot uploaded to the cloud", cx);
            }
            Err(err) => {
                self.cloud_note = Some(format!("Upload failed · {err}"));
                self.flash(format!("Cloud upload: {err}"), cx);
            }
        }
        cx.notify();
    }

    pub(crate) fn cloud_restore_latest(&mut self, cx: &mut Context<Self>) {
        if let Err(err) = self.ensure_cloud() {
            self.cloud_note = Some(format!("Restore failed · {err}"));
            self.flash(format!("Cloud restore: {err}"), cx);
            cx.notify();
            return;
        }
        let dir = self.db.backup_dir();
        match cloud::download_latest(&self.cloud, &dir) {
            Ok(path) => {
                self.cloud_note = Some(format!(
                    "Downloaded {} from {}",
                    Path::new(&path)
                        .file_name()
                        .map(|n| n.to_string_lossy().to_string())
                        .unwrap_or_else(|| path.clone()),
                    self.cloud.provider
                ));
                self.restore_snapshot(path, cx);
            }
            Err(err) => {
                self.cloud_note = Some(format!("Download failed · {err}"));
                self.flash(format!("Cloud download: {err}"), cx);
            }
        }
        cx.notify();
    }

    // --------------------------------------------------------------- reading

    pub(crate) fn reload_reading(&mut self) {
        if let Some(account) = self.account.as_ref().map(|a| a.id) {
            self.reading_lists = self.db.reading_lists(account).unwrap_or_default();
            self.reading_items = self
                .db
                .reading_items(account, self.reading_list)
                .unwrap_or_default();
        }
    }

    pub(crate) fn adjust_reading_progress(
        &mut self,
        id: i64,
        delta: i64,
        cx: &mut Context<Self>,
    ) {
        let Some(item) = self.reading_items.iter().find(|item| item.id == id) else {
            return;
        };
        let next = crate::views::reading::step_progress(item.progress, delta);
        let _ = self.db.set_reading_progress(id, next);
        self.reload_reading();
        cx.notify();
    }

    pub(crate) fn open_reading_highlight_edit(
        &mut self,
        id: i64,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let current = self
            .reading_items
            .iter()
            .find(|item| item.id == id)
            .map(|item| item.highlights.clone())
            .unwrap_or_default();
        self.reading_note_edit = Some((id, current));
        self.reading_note_edit_focus.clone().focus(window, cx);
        cx.notify();
    }

    pub(crate) fn cancel_reading_highlight_edit(&mut self, cx: &mut Context<Self>) {
        self.reading_note_edit = None;
        cx.notify();
    }

    pub(crate) fn save_reading_highlight_edit(&mut self, cx: &mut Context<Self>) {
        let Some((id, text)) = self.reading_note_edit.take() else {
            return;
        };
        let _ = self.db.set_reading_highlights(id, text.trim());
        self.reload_reading();
        cx.notify();
    }

    pub(crate) fn select_reading_list(&mut self, list: i64, cx: &mut Context<Self>) {
        self.reading_list = Some(list);
        self.reload_reading();
        cx.notify();
    }

    pub(crate) fn open_reading_list_form(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.reading_list_form = Some(String::new());
        self.reading_list_focus.clone().focus(window, cx);
        cx.notify();
    }

    pub(crate) fn reading_list_key(
        &mut self,
        ev: &KeyDownEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(form) = self.reading_list_form.as_mut() else {
            return;
        };
        match ev.keystroke.key.as_str() {
            "escape" => self.reading_list_form = None,
            "enter" => {
                let name = form.trim().to_string();
                if !name.is_empty() {
                    if let Some(account) = self.account.as_ref().map(|a| a.id) {
                        if let Ok(id) = self.db.create_reading_list(account, &name) {
                            self.reading_list = Some(id);
                        }
                    }
                    self.reading_list_form = None;
                    self.reload_reading();
                    self.flash("Reading list created", cx);
                }
            }
            "backspace" => {
                form.pop();
            }
            _ => {
                if let Some(ch) = &ev.keystroke.key_char {
                    if !ev.keystroke.modifiers.control && !ev.keystroke.modifiers.platform {
                        form.push_str(ch);
                    }
                }
            }
        }
        cx.notify();
    }

    pub(crate) fn reading_focus(&self, field: ReadingField) -> &FocusHandle {
        match field {
            ReadingField::Title => &self.reading_title_focus,
            ReadingField::Url => &self.reading_url_focus,
            ReadingField::Note => &self.reading_note_focus,
        }
    }

    pub(crate) fn reading_goto(
        &mut self,
        field: ReadingField,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.reading_field = field;
        self.reading_focus(field).clone().focus(window, cx);
        cx.notify();
    }

    pub(crate) fn open_reading_form(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.reading_open = true;
        self.reading_title.clear();
        self.reading_url.clear();
        self.reading_note.clear();
        self.reading_field = ReadingField::Title;
        self.reading_title_focus.clone().focus(window, cx);
        cx.notify();
    }

    pub(crate) fn reading_key(
        &mut self,
        field: ReadingField,
        ev: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.reading_field = field;
        if ev.keystroke.key == "escape" {
            self.reading_open = false;
            cx.notify();
            return;
        }
        if ev.keystroke.key == "enter" {
            match field {
                ReadingField::Title => self.reading_goto(ReadingField::Url, window, cx),
                ReadingField::Url => self.reading_goto(ReadingField::Note, window, cx),
                ReadingField::Note => self.submit_reading(cx),
            }
            return;
        }
        if ev.keystroke.key == "backspace" {
            match field {
                ReadingField::Title => {
                    self.reading_title.pop();
                }
                ReadingField::Url => {
                    self.reading_url.pop();
                }
                ReadingField::Note => {
                    self.reading_note.pop();
                }
            }
            cx.notify();
            return;
        }
        if let Some(ch) = &ev.keystroke.key_char {
            if ev.keystroke.modifiers.control || ev.keystroke.modifiers.platform {
                return;
            }
            if let Some(ch) = ch.chars().next() {
                match field {
                    ReadingField::Title => self.reading_title.push(ch),
                    ReadingField::Url => self.reading_url.push(ch),
                    ReadingField::Note => self.reading_note.push(ch),
                }
                cx.notify();
            }
        }
    }

    pub(crate) fn submit_reading(&mut self, cx: &mut Context<Self>) {
        let Some(account) = self.account.as_ref().map(|a| a.id) else {
            return;
        };
        let title = self.reading_title.trim().to_string();
        if title.is_empty() {
            self.flash("Give the link a title", cx);
            return;
        }
        let url = self.reading_url.trim().to_string();
        let note = self.reading_note.trim().to_string();
        if let Ok(id) = self.db.add_reading_item(account, self.reading_list, &title, &url, &note) {
            self.reload_reading();
            self.reading_open = false;
            self.reading_title.clear();
            self.reading_url.clear();
            self.reading_note.clear();
            if id == 0 {
                self.flash("That link is already in this list", cx);
            } else {
                self.flash("Saved to your reading list", cx);
            }
        }
        cx.notify();
    }

    pub(crate) fn toggle_reading_read(&mut self, id: i64, read: bool, cx: &mut Context<Self>) {
        let _ = self.db.set_reading_read(id, read);
        self.reload_reading();
        cx.notify();
    }

    pub(crate) fn remove_reading_item(&mut self, id: i64, cx: &mut Context<Self>) {
        let _ = self.db.delete_reading_item(id);
        self.reload_reading();
        self.flash("Removed from reading list", cx);
        cx.notify();
    }

    pub(crate) fn remove_reading_list(&mut self, id: i64, cx: &mut Context<Self>) {
        let _ = self.db.delete_reading_list(id);
        if self.reading_list == Some(id) {
            self.reading_list = None;
        }
        self.reload_reading();
        cx.notify();
    }

    // --------------------------------------------------------------- journeys

    pub(crate) fn reload_journeys(&mut self) {
        if let Some(account) = self.account.as_ref().map(|a| a.id) {
            self.journeys = self.db.journeys(account).unwrap_or_default();
            self.journey_entries = self
                .db
                .journey_entries(account, self.journey)
                .unwrap_or_default();
        }
    }

    pub(crate) fn select_journey(&mut self, id: i64, cx: &mut Context<Self>) {
        self.journey = Some(id);
        self.reload_journeys();
        cx.notify();
    }

    pub(crate) fn open_journey_form(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.journey_form = Some(String::new());
        self.journey_form_focus.clone().focus(window, cx);
        cx.notify();
    }

    pub(crate) fn journey_form_key(
        &mut self,
        ev: &KeyDownEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(form) = self.journey_form.as_mut() else {
            return;
        };
        match ev.keystroke.key.as_str() {
            "escape" => self.journey_form = None,
            "enter" => {
                let name = form.trim().to_string();
                if !name.is_empty() {
                    if let Some(account) = self.account.as_ref().map(|a| a.id) {
                        if let Ok(id) = self.db.create_journey(account, &name, "") {
                            self.journey = Some(id);
                        }
                    }
                    self.journey_form = None;
                    self.reload_journeys();
                    self.flash("Journey started", cx);
                }
            }
            "backspace" => {
                form.pop();
            }
            _ => {
                if let Some(ch) = &ev.keystroke.key_char {
                    if !ev.keystroke.modifiers.control && !ev.keystroke.modifiers.platform {
                        form.push_str(ch);
                    }
                }
            }
        }
        cx.notify();
    }

    pub(crate) fn remove_journey(&mut self, id: i64, cx: &mut Context<Self>) {
        let _ = self.db.delete_journey(id);
        if self.journey == Some(id) {
            self.journey = None;
        }
        self.reload_journeys();
        cx.notify();
    }

    pub(crate) fn entry_focus(&self, field: JourneyField) -> &FocusHandle {
        match field {
            JourneyField::Title => &self.entry_title_focus,
            JourneyField::Url => &self.entry_url_focus,
            JourneyField::Note => &self.entry_note_focus,
            JourneyField::Day => &self.entry_day_focus,
        }
    }

    pub(crate) fn entry_goto(
        &mut self,
        field: JourneyField,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.entry_field = field;
        self.entry_focus(field).clone().focus(window, cx);
        cx.notify();
    }

    pub(crate) fn open_entry_form(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.entry_open = true;
        self.entry_title.clear();
        self.entry_url.clear();
        self.entry_note.clear();
        self.entry_day = Local::now().format("%Y-%m-%d").to_string();
        self.entry_field = JourneyField::Title;
        self.entry_title_focus.clone().focus(window, cx);
        cx.notify();
    }

    pub(crate) fn entry_key(
        &mut self,
        field: JourneyField,
        ev: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.entry_field = field;
        if ev.keystroke.key == "escape" {
            self.entry_open = false;
            cx.notify();
            return;
        }
        if ev.keystroke.key == "enter" {
            match field {
                JourneyField::Title => self.entry_goto(JourneyField::Url, window, cx),
                JourneyField::Url => self.entry_goto(JourneyField::Note, window, cx),
                JourneyField::Note => self.entry_goto(JourneyField::Day, window, cx),
                JourneyField::Day => self.submit_entry(cx),
            }
            return;
        }
        if ev.keystroke.key == "backspace" {
            match field {
                JourneyField::Title => {
                    self.entry_title.pop();
                }
                JourneyField::Url => {
                    self.entry_url.pop();
                }
                JourneyField::Note => {
                    self.entry_note.pop();
                }
                JourneyField::Day => {
                    self.entry_day.pop();
                }
            }
            cx.notify();
            return;
        }
        if let Some(ch) = &ev.keystroke.key_char {
            if ev.keystroke.modifiers.control || ev.keystroke.modifiers.platform {
                return;
            }
            if let Some(ch) = ch.chars().next() {
                match field {
                    JourneyField::Title => self.entry_title.push(ch),
                    JourneyField::Url => self.entry_url.push(ch),
                    JourneyField::Note => self.entry_note.push(ch),
                    JourneyField::Day => self.entry_day.push(ch),
                }
                cx.notify();
            }
        }
    }

    pub(crate) fn submit_entry(&mut self, cx: &mut Context<Self>) {
        let Some(account) = self.account.as_ref().map(|a| a.id) else {
            return;
        };
        let Some(journey) = self.journey else {
            self.flash("Start or choose a journey first", cx);
            return;
        };
        let title = self.entry_title.trim().to_string();
        if title.is_empty() {
            self.flash("Name the moment first", cx);
            return;
        }
        if NaiveDate::parse_from_str(self.entry_day.trim(), "%Y-%m-%d").is_err() {
            self.flash("Use a date like 2026-12-13", cx);
            return;
        }
        let _ = self.db.add_journey_entry(
            account,
            journey,
            &title,
            self.entry_note.trim(),
            self.entry_url.trim(),
            self.entry_day.trim(),
        );
        self.reload_journeys();
        self.entry_open = false;
        self.flash("Added to the journey", cx);
        cx.notify();
    }

    pub(crate) fn remove_entry(&mut self, id: i64, cx: &mut Context<Self>) {
        let _ = self.db.delete_journey_entry(id);
        self.reload_journeys();
        cx.notify();
    }

    // -------------------------------------------------------------------- pins

    pub(crate) fn toggle_task_pin(&mut self, id: i64, cx: &mut Context<Self>) {
        if let Some(task) = self.tasks.iter().find(|task| task.id == id) {
            let pinned = !task.pinned;
            let _ = self.db.set_task_pinned(id, pinned);
            self.reload();
            self.flash(if pinned { "Pinned" } else { "Unpinned" }, cx);
        }
        cx.notify();
    }

    pub(crate) fn set_pinned_first(&mut self, value: bool, cx: &mut Context<Self>) {
        self.pinned_first = value;
        self.db
            .set_setting("pinned_first", if value { "1" } else { "0" });
        self.reload();
        cx.notify();
    }

    pub(crate) fn set_accent(&mut self, key: &str, cx: &mut Context<Self>) {
        self.accent_key = key.to_string();
        if let Some(account) = self.account.as_ref().map(|account| account.id) {
            self.db
                .set_setting(&format!("accent_{account}"), self.accent_key.as_str());
        }
        cx.notify();
    }

    /// Open the photo picker off the UI thread so the window keeps painting
    /// and responding while the native file dialog is open.
    pub(crate) fn pick_account_avatar(&mut self, window: &Window, cx: &mut Context<Self>) {
        if self.avatar_pick_rx.is_some() {
            self.flash("Choose a photo in the open file dialog", cx);
            cx.notify();
            return;
        }
        #[cfg(windows)]
        let owner = {
            use raw_window_handle::{HasWindowHandle, RawWindowHandle};
            match HasWindowHandle::window_handle(window) {
                Ok(handle) => match handle.as_raw() {
                    RawWindowHandle::Win32(win32) => win32.hwnd.get(),
                    _ => 0,
                },
                Err(_) => 0,
            }
        };
        #[cfg(not(windows))]
        let owner = {
            let _ = window;
            0isize
        };
        let (tx, rx) = std::sync::mpsc::channel();
        self.avatar_pick_rx = Some(rx);
        self.flash("Opening photo picker…", cx);
        cx.notify();
        std::thread::spawn(move || {
            let picked = crate::files::pick_file_owned(owner);
            let _ = tx.send(picked);
        });
        self._avatar_pick_task = Some(cx.spawn(async move |this, cx| loop {
            cx.background_executor()
                .timer(std::time::Duration::from_millis(150))
                .await;
            let done = this
                .update(cx, |state, cx| state.poll_avatar_pick(cx))
                .unwrap_or(true);
            if done {
                break;
            }
        }));
    }

    /// Returns true once the background picker thread has answered.
    fn poll_avatar_pick(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(rx) = self.avatar_pick_rx.as_ref() else {
            return true;
        };
        match rx.try_recv() {
            Ok(result) => {
                self.avatar_pick_rx = None;
                self.finish_avatar_pick(result, cx);
                true
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => false,
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                self.avatar_pick_rx = None;
                self.flash("Photo picker closed", cx);
                cx.notify();
                true
            }
        }
    }

    fn finish_avatar_pick(&mut self, picked: Option<std::path::PathBuf>, cx: &mut Context<Self>) {
        let Some(source) = picked else {
            cx.notify();
            return;
        };
        let dims = image::ImageReader::open(&source)
            .ok()
            .and_then(|reader| reader.with_guessed_format().ok())
            .and_then(|reader| reader.into_dimensions().ok())
            .or_else(|| image::image_dimensions(&source).ok());
        let Some((width, height)) = dims.filter(|(w, h)| *w > 0 && *h > 0) else {
            self.flash("That file is not a readable image", cx);
            cx.notify();
            return;
        };
        let preview = 280.0;
        let scale = (preview / width as f32).max(preview / height as f32);
        let scaled_w = width as f32 * scale;
        let scaled_h = height as f32 * scale;
        self.avatar_crop = Some(AvatarCrop {
            source,
            width,
            height,
            zoom: 1.0,
            offset_x: (preview - scaled_w) / 2.0,
            offset_y: (preview - scaled_h) / 2.0,
            shape: self.avatar_shape.clone(),
        });
        cx.notify();
    }

    pub(crate) fn nudge_avatar(&mut self, dx: f32, dy: f32, cx: &mut Context<Self>) {
        let Some(crop) = self.avatar_crop.as_mut() else {
            return;
        };
        let preview = 280.0;
        let scale = (preview / crop.width as f32).max(preview / crop.height as f32) * crop.zoom;
        let scaled_w = crop.width as f32 * scale;
        let scaled_h = crop.height as f32 * scale;
        crop.offset_x = (crop.offset_x + dx).clamp(preview - scaled_w, 0.0);
        crop.offset_y = (crop.offset_y + dy).clamp(preview - scaled_h, 0.0);
        cx.notify();
    }

    pub(crate) fn zoom_avatar(&mut self, delta: f32, cx: &mut Context<Self>) {
        let Some(crop) = self.avatar_crop.as_mut() else {
            return;
        };
        let preview = 280.0;
        let old_scale = (preview / crop.width as f32).max(preview / crop.height as f32) * crop.zoom;
        let old_w = crop.width as f32 * old_scale;
        let old_h = crop.height as f32 * old_scale;
        let zoom = (crop.zoom + delta).clamp(1.0, 3.0);
        let new_scale = (preview / crop.width as f32).max(preview / crop.height as f32) * zoom;
        let new_w = crop.width as f32 * new_scale;
        let new_h = crop.height as f32 * new_scale;
        crop.offset_x = (crop.offset_x - (new_w - old_w) / 2.0).clamp(preview - new_w, 0.0);
        crop.offset_y = (crop.offset_y - (new_h - old_h) / 2.0).clamp(preview - new_h, 0.0);
        crop.zoom = zoom;
        cx.notify();
    }

    pub(crate) fn set_avatar_shape(&mut self, shape: &str, cx: &mut Context<Self>) {
        self.avatar_shape = shape.to_string();
        if let Some(crop) = self.avatar_crop.as_mut() {
            crop.shape = shape.to_string();
        }
        if let Some(account) = self.account.as_ref().map(|account| account.id) {
            self.db
                .set_setting(&format!("avatar_shape_{account}"), shape);
        }
        cx.notify();
    }

    pub(crate) fn cancel_avatar_crop(&mut self, cx: &mut Context<Self>) {
        self.avatar_crop = None;
        cx.notify();
    }

    pub(crate) fn apply_avatar_crop(&mut self, cx: &mut Context<Self>) {
        let Some(crop) = self.avatar_crop.clone() else {
            return;
        };
        let Some(account) = self.account.as_ref().map(|account| account.id) else {
            return;
        };
        let preview = 280.0;
        let scale = (preview / crop.width as f32).max(preview / crop.height as f32) * crop.zoom;
        let side = (preview / scale).clamp(1.0, crop.width.min(crop.height) as f32);
        let x = ((-crop.offset_x) / scale).clamp(0.0, crop.width as f32 - side);
        let y = ((-crop.offset_y) / scale).clamp(0.0, crop.height as f32 - side);
        let result = (|| -> Result<std::path::PathBuf, String> {
            let image = image::open(&crop.source).map_err(|e| e.to_string())?.to_rgba8();
            let square = image::imageops::crop_imm(
                &image,
                x.round() as u32,
                y.round() as u32,
                side.round() as u32,
                side.round() as u32,
            )
            .to_image();
            let resized = image::imageops::resize(
                &square,
                512,
                512,
                image::imageops::FilterType::Lanczos3,
            );
            let stamp = Local::now().timestamp_nanos_opt().unwrap_or(0);
            let temp = std::env::temp_dir().join(format!("lattice-avatar-{stamp}.png"));
            resized.save(&temp).map_err(|e| e.to_string())?;
            let path = self
                .db
                .set_account_avatar(account, &temp)
                .map_err(|e| e.to_string())?;
            let _ = std::fs::remove_file(temp);
            Ok(path)
        })();
        match result {
            Ok(path) => {
                self.account_avatar = Some(path);
                self.avatar_shape = crop.shape.clone();
                self.db
                    .set_setting(&format!("avatar_shape_{account}"), &crop.shape);
                self.avatar_crop = None;
                self.flash("Profile photo updated", cx);
            }
            Err(err) => self.flash(format!("Could not crop that image: {err}"), cx),
        }
        cx.notify();
    }

    pub(crate) fn remove_account_avatar(&mut self, cx: &mut Context<Self>) {
        if let Some(account) = self.account.as_ref().map(|account| account.id) {
            self.db.remove_account_avatar(account);
            self.account_avatar = None;
            self.flash("Profile photo removed", cx);
            cx.notify();
        }
    }

    // ------------------------------------------------------------- categories

    pub(crate) fn open_category_form(
        &mut self,
        existing: Option<Category>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.category_form = Some(match existing {
            Some(category) => CategoryForm {
                id: Some(category.id),
                name: category.name,
                icon: category.icon,
                color: category.color,
                delete_confirm: false,
                icon_search: String::new(),
                icon_group: String::new(),
            },
            None => CategoryForm {
                id: None,
                name: String::new(),
                icon: "dots".into(),
                color: "clay".into(),
                delete_confirm: false,
                icon_search: String::new(),
                icon_group: String::new(),
            },
        });
        self.category_name_focus.clone().focus(window, cx);
        cx.notify();
    }

    pub(crate) fn category_icon_key(&mut self, ev: &KeyDownEvent, cx: &mut Context<Self>) {
        if ev.keystroke.key == "escape" {
            self.category_form = None;
            cx.notify();
            return;
        }
        let Some(form) = self.category_form.as_mut() else {
            return;
        };
        match ev.keystroke.key.as_str() {
            "enter" => {
                let hits = crate::icons::search_icons(&form.icon_search, &form.icon_group);
                if let Some(first) = hits.first() {
                    form.icon = (*first).to_string();
                }
            }
            "backspace" => {
                form.icon_search.pop();
            }
            _ => {
                if let Some(ch) = &ev.keystroke.key_char {
                    if !ev.keystroke.modifiers.control && !ev.keystroke.modifiers.platform {
                        form.icon_search.push_str(ch);
                    }
                }
            }
        }
        cx.notify();
    }

    pub(crate) fn set_category_icon_group(&mut self, group: &str, cx: &mut Context<Self>) {
        if let Some(form) = self.category_form.as_mut() {
            form.icon_group = group.to_string();
        }
        cx.notify();
    }

    pub(crate) fn clear_category_icon_search(&mut self, cx: &mut Context<Self>) {
        if let Some(form) = self.category_form.as_mut() {
            form.icon_search.clear();
        }
        cx.notify();
    }

    pub(crate) fn ask_delete_category(&mut self, cx: &mut Context<Self>) {
        if let Some(form) = self.category_form.as_mut() {
            form.delete_confirm = true;
        }
        cx.notify();
    }

    pub(crate) fn cancel_delete_category(&mut self, cx: &mut Context<Self>) {
        if let Some(form) = self.category_form.as_mut() {
            form.delete_confirm = false;
        }
        cx.notify();
    }

    /// Look up a category by its id.
    pub(crate) fn category(&self, id: Option<i64>) -> Option<&Category> {
        id.and_then(|id| self.categories.iter().find(|category| category.id == id))
    }

    pub(crate) fn reminders_for(&self, kind: &str, owner_id: i64) -> Vec<Reminder> {
        self.reminders
            .iter()
            .filter(|r| r.kind == kind && r.owner_id == owner_id)
            .cloned()
            .collect()
    }

    pub(crate) fn close_category_form(&mut self, cx: &mut Context<Self>) {
        self.category_form = None;
        cx.notify();
    }

    pub(crate) fn category_name_key(&mut self, ev: &KeyDownEvent, cx: &mut Context<Self>) {
        let Some(form) = self.category_form.as_mut() else {
            return;
        };
        match ev.keystroke.key.as_str() {
            "escape" => self.category_form = None,
            "enter" => {
                if !form.delete_confirm {
                    self.save_category_form(cx);
                }
            }
            "backspace" => {
                form.name.pop();
            }
            _ => {
                if let Some(ch) = &ev.keystroke.key_char {
                    if !ev.keystroke.modifiers.control && !ev.keystroke.modifiers.platform {
                        form.name.push_str(ch);
                    }
                }
            }
        }
        cx.notify();
    }

    pub(crate) fn set_category_form_icon(&mut self, icon: &str, cx: &mut Context<Self>) {
        if let Some(form) = self.category_form.as_mut() {
            form.icon = icon.to_string();
        }
        cx.notify();
    }

    pub(crate) fn set_category_form_color(&mut self, color: &str, cx: &mut Context<Self>) {
        if let Some(form) = self.category_form.as_mut() {
            form.color = color.to_string();
        }
        cx.notify();
    }

    pub(crate) fn save_category_form(&mut self, cx: &mut Context<Self>) {
        let Some(form) = self.category_form.clone() else {
            return;
        };
        let name = form.name.trim().to_string();
        if name.is_empty() {
            self.flash("A category needs a name", cx);
            return;
        }
        let Some(account) = self.account.as_ref().map(|account| account.id) else {
            return;
        };
        let result = match form.id {
            Some(id) => self.db.update_category(id, &name, &form.icon, &form.color),
            None => self
                .db
                .create_category(account, &name, &form.icon, &form.color)
                .map(|_| ()),
        };
        match result {
            Ok(()) => {
                self.category_form = None;
                self.categories = self.db.categories(account).unwrap_or_default();
                self.flash("Category saved", cx);
            }
            Err(err) => self.flash(format!("Could not save category: {err}"), cx),
        }
        cx.notify();
    }

    pub(crate) fn delete_category_now(&mut self, id: i64, cx: &mut Context<Self>) {
        let Some(account) = self.account.as_ref().map(|account| account.id) else {
            return;
        };
        let _ = self.db.delete_category(id);
        self.categories = self.db.categories(account).unwrap_or_default();
        self.category_form = None;
        self.reload();
        self.flash("Category deleted", cx);
        cx.notify();
    }

    // ------------------------------------------------------------- attachments

    pub(crate) fn add_attachment_picked(
        &mut self,
        kind: String,
        owner: i64,
        day: String,
        cx: &mut Context<Self>,
    ) {
        let Some(account) = self.account.as_ref().map(|a| a.id) else {
            return;
        };
        let Some(source) = crate::files::pick_file() else {
            return;
        };
        match self.db.add_attachment(account, &kind, owner, &day, &source) {
            Ok(_) => self.flash("Attachment added", cx),
            Err(err) => self.flash(format!("Could not attach: {err}"), cx),
        }
        cx.notify();
    }

    pub(crate) fn remove_attachment_now(&mut self, id: i64, cx: &mut Context<Self>) {
        let _ = self.db.delete_attachment(id);
        self.flash("Attachment removed", cx);
        cx.notify();
    }

    // ------------------------------------------------------------------ bridge

    pub(crate) fn ensure_bridge(&mut self) {
        if self.bridge_rx.is_some() {
            return;
        }
        let token = self.db.bridge_token();
        self.bridge_token = token.clone();
        let (tx, rx) = std::sync::mpsc::channel();
        match bridge::start(tx, token) {
            Some(port) => {
                self.bridge_port = Some(port);
                self.bridge_note = Some(format!("EXTENSION BRIDGE · 127.0.0.1:{port}"));
                self.bridge_rx = Some(rx);
            }
            None => {
                self.bridge_note =
                    Some("EXTENSION BRIDGE UNAVAILABLE · PORT 47822 IS BUSY".into());
            }
        }
    }

    fn poll_bridge(&mut self, cx: &mut Context<Self>) {
        let mut requests = Vec::new();
        if let Some(rx) = &self.bridge_rx {
            while let Ok(request) = rx.try_recv() {
                requests.push(request);
                if requests.len() >= 16 {
                    break;
                }
            }
        }
        if requests.is_empty() {
            return;
        }
        for request in requests {
            let answer = self.handle_bridge(request.op);
            let _ = request.reply.send(answer);
        }
        cx.notify();
    }

    fn handle_bridge(&mut self, op: BridgeOp) -> String {
        let Some(account) = self.account.as_ref().map(|a| a.id) else {
            return serde_json::json!({"ok": false, "error": "Sign in to Lattice first"}).to_string();
        };
        match op {
            BridgeOp::State => {
                let lists: Vec<_> = self
                    .db
                    .reading_lists(account)
                    .unwrap_or_default()
                    .into_iter()
                    .map(|list| serde_json::json!({"id": list.id, "name": list.name}))
                    .collect();
                let journeys: Vec<_> = self
                    .db
                    .journeys(account)
                    .unwrap_or_default()
                    .into_iter()
                    .map(|journey| serde_json::json!({"id": journey.id, "name": journey.name}))
                    .collect();
                serde_json::json!({
                    "ok": true,
                    "version": update::VERSION,
                    "lists": lists,
                    "journeys": journeys
                })
                .to_string()
            }
            BridgeOp::CreateList(name) => {
                let name = name.trim();
                if name.is_empty() {
                    return serde_json::json!({"ok": false, "error": "A list needs a name"}).to_string();
                }
                match self.db.create_reading_list(account, name) {
                    Ok(id) => {
                        self.reload_reading();
                        serde_json::json!({"ok": true, "id": id, "name": name}).to_string()
                    }
                    Err(err) => serde_json::json!({"ok": false, "error": err.to_string()}).to_string(),
                }
            }
            BridgeOp::CreateJourney(name) => {
                let name = name.trim();
                if name.is_empty() {
                    return serde_json::json!({"ok": false, "error": "A journey needs a name"}).to_string();
                }
                match self.db.create_journey(account, name, "") {
                    Ok(id) => {
                        self.reload_journeys();
                        serde_json::json!({"ok": true, "id": id, "name": name}).to_string()
                    }
                    Err(err) => serde_json::json!({"ok": false, "error": err.to_string()}).to_string(),
                }
            }
            BridgeOp::Save {
                kind,
                title,
                url,
                note,
                day,
                list_id,
                list_name,
                journey_id,
                journey_name,
            } => {
                let title = title.trim();
                if title.is_empty() {
                    return serde_json::json!({"ok": false, "error": "A title is required"}).to_string();
                }
                if kind == "journey" {
                    let journey = journey_id
                        .or_else(|| {
                            self.db
                                .journeys(account)
                                .unwrap_or_default()
                                .into_iter()
                                .find(|journey| journey.name.eq_ignore_ascii_case(journey_name.trim()))
                                .map(|journey| journey.id)
                        })
                        .or_else(|| {
                            if journey_name.trim().is_empty() {
                                None
                            } else {
                                self.db
                                    .create_journey(account, journey_name.trim(), "")
                                    .ok()
                            }
                        })
                        .or_else(|| self.journey)
                        .or_else(|| self.journeys.first().map(|journey| journey.id));
                    let Some(journey) = journey else {
                        return serde_json::json!({"ok": false, "error": "Create a journey first"}).to_string();
                    };
                    let day = if day.trim().is_empty() {
                        Local::now().format("%Y-%m-%d").to_string()
                    } else {
                        day.trim().to_string()
                    };
                    if NaiveDate::parse_from_str(&day, "%Y-%m-%d").is_err() {
                        return serde_json::json!({"ok": false, "error": "Day should look like 2026-12-13"}).to_string();
                    }
                    return match self.db.add_journey_entry(
                        account, journey, title, note.trim(), url.trim(), &day,
                    ) {
                        Ok(id) => {
                            self.journey = Some(journey);
                            self.reload_journeys();
                            serde_json::json!({"ok": true, "id": id, "journey_id": journey}).to_string()
                        }
                        Err(err) => {
                            serde_json::json!({"ok": false, "error": err.to_string()}).to_string()
                        }
                    };
                }
                let list = list_id
                    .or_else(|| {
                        self.db
                            .reading_lists(account)
                            .unwrap_or_default()
                            .into_iter()
                            .find(|list| list.name.eq_ignore_ascii_case(list_name.trim()))
                            .map(|list| list.id)
                    })
                    .or_else(|| {
                        if list_name.trim().is_empty() {
                            None
                        } else {
                            self.db
                                .create_reading_list(account, list_name.trim())
                                .ok()
                        }
                    })
                    .or(self.reading_list)
                    .or_else(|| self.db.ensure_reading_list(account).ok());
                let list = match list {
                    Some(list) => list,
                    None => {
                        return serde_json::json!({"ok": false, "error": "Create a reading list first"}).to_string();
                    }
                };
                match self.db.add_reading_item(
                    account,
                    Some(list),
                    title,
                    url.trim(),
                    note.trim(),
                ) {
                    Ok(id) => {
                        self.reading_list = Some(list);
                        self.reload_reading();
                        serde_json::json!({"ok": true, "id": id, "list_id": list}).to_string()
                    }
                    Err(err) => serde_json::json!({"ok": false, "error": err.to_string()}).to_string(),
                }
            }
        }
    }

    // ------------------------------------------------------------------ updates

    fn ensure_update_ticker(&mut self, cx: &mut Context<Self>) {
        if self._update_task.is_some() {
            return;
        }
        self._update_task = Some(cx.spawn(async move |this, cx| loop {
            cx.background_executor()
                .timer(std::time::Duration::from_millis(350))
                .await;
            let _ = this.update(cx, |state, cx| {
                state.poll_update(cx);
                state.poll_bridge(cx);
            });
        }));
    }

    pub(crate) fn check_for_updates(&mut self, cx: &mut Context<Self>) {
        if self.update_busy {
            return;
        }
        self.update_busy = true;
        self.update_note = Some("Checking GitHub releases…".into());
        let slot = self.update_result.clone();
        std::thread::spawn(move || {
            let result = update::check();
            if let Ok(mut slot) = slot.lock() {
                *slot = Some(result);
            }
        });
        self.ensure_update_ticker(cx);
        cx.notify();
    }

    fn poll_update(&mut self, cx: &mut Context<Self>) {
        let result = self
            .update_result
            .lock()
            .ok()
            .and_then(|mut slot| slot.take());
        let Some(result) = result else { return };
        self.update_busy = false;
        match result {
            Ok(Some(update)) => {
                self.update_note = Some(format!("v{} is ready to install", update.version));
                self.available_update = Some(update);
            }
            Ok(None) => {
                self.available_update = None;
                self.update_note = Some(format!("Lattice v{} is up to date", update::VERSION));
            }
            Err(err) => {
                self.update_note = Some(format!("Update check failed · {err}"));
            }
        }
        cx.notify();
    }

    pub(crate) fn install_update(&mut self, cx: &mut Context<Self>) {
        let Some(update) = self.available_update.clone() else {
            return;
        };
        if self.update_busy {
            return;
        }
        self.update_busy = true;
        self.update_note = Some(format!("Downloading v{}…", update.version));
        let slot = self.update_result.clone();
        std::thread::spawn(move || match update::install(&update) {
            Ok(()) => {
                std::thread::sleep(std::time::Duration::from_millis(350));
                std::process::exit(0);
            }
            Err(err) => {
                if let Ok(mut slot) = slot.lock() {
                    *slot = Some(Err(format!("Install failed · {err}")));
                }
            }
        });
        self.ensure_update_ticker(cx);
        cx.notify();
    }

    // -------------------------------------------------------------------- sync

    fn gather_sync(&self) -> SyncConfig {
        SyncConfig {
            provider: self.sync.provider.clone(),
            folder: self.sync_folder.clone(),
            dav_url: self.sync_url.clone(),
            dav_user: self.sync_user.clone(),
            dav_pass: self.sync_pass.clone(),
            remote_name: self.sync.remote_name.clone(),
        }
    }

    pub(crate) fn save_sync_config(&mut self, cx: &mut Context<Self>) {
        let config = self.gather_sync();
        if let Ok(json) = serde_json::to_string(&config) {
            self.db.set_setting("sync", &json);
            self.sync = config;
            self.flash("Sync settings saved", cx);
        }
        cx.notify();
    }

    pub(crate) fn set_sync_provider(&mut self, provider: &str, cx: &mut Context<Self>) {
        self.sync.provider = provider.to_string();
        if provider != "WebDAV" && self.sync_folder.trim().is_empty() {
            self.sync_folder = self.sync.default_folder().unwrap_or_default();
        }
        let config = self.gather_sync();
        if let Ok(json) = serde_json::to_string(&config) {
            self.db.set_setting("sync", &json);
            self.sync = config;
        }
        cx.notify();
    }

    pub(crate) fn sync_backup_now(&mut self, cx: &mut Context<Self>) {
        let snapshot = match self.db.create_snapshot() {
            Ok(s) => s,
            Err(err) => {
                self.flash(format!("Could not snapshot: {err}"), cx);
                return;
            }
        };
        self.refresh_snapshots();
        let config = self.gather_sync();
        let result = if config.provider == "WebDAV" {
            self.webdav_upload(&config, &snapshot)
        } else {
            self.folder_copy(&config, &snapshot)
        };
        match result {
            Ok(_) => {
                self.sync.remote_name = snapshot.name.clone();
                self.sync.folder = self.sync_folder.clone();
                self.sync.dav_url = self.sync_url.clone();
                self.sync.dav_user = self.sync_user.clone();
                self.sync.dav_pass = self.sync_pass.clone();
                if let Ok(json) = serde_json::to_string(&self.sync) {
                    self.db.set_setting("sync", &json);
                }
                self.sync_note = Some(format!(
                    "Synced {} to {}",
                    snapshot.name, self.sync.provider
                ));
                self.flash("Snapshot synced", cx);
            }
            Err(err) => self.sync_note = Some(format!("Sync failed · {err}")),
        }
        cx.notify();
    }

    pub(crate) fn sync_restore_latest(&mut self, cx: &mut Context<Self>) {
        let config = self.gather_sync();
        let downloaded = if config.provider == "WebDAV" {
            self.webdav_download_latest(&config)
        } else {
            self.folder_latest(&config)
        };
        match downloaded {
            Ok(path) => {
                self.sync_note = Some(format!("Restoring from {}", path));
                self.restore_snapshot(path, cx);
            }
            Err(err) => {
                self.sync_note = Some(format!("Restore failed · {err}"));
                cx.notify();
            }
        }
    }

    fn folder_copy(&self, config: &SyncConfig, snapshot: &Snapshot) -> Result<(), String> {
        let dir = Path::new(config.folder.trim());
        if config.folder.trim().is_empty() {
            return Err("Choose a sync folder first".into());
        }
        std::fs::create_dir_all(dir).map_err(|e| format!("{e}"))?;
        let target = dir.join(&snapshot.name);
        std::fs::copy(&snapshot.path, &target).map_err(|e| format!("{e}"))?;
        Ok(())
    }

    fn folder_latest(&self, config: &SyncConfig) -> Result<String, String> {
        let dir = Path::new(config.folder.trim());
        let mut names: Vec<String> = std::fs::read_dir(dir)
            .map_err(|e| format!("{e}"))?
            .flatten()
            .filter_map(|entry| {
                let path = entry.path();
                (path.extension().and_then(|e| e.to_str()) == Some("db"))
                    .then(|| path.to_string_lossy().to_string())
            })
            .collect();
        names.sort();
        names.pop().ok_or_else(|| "No snapshot in that folder".into())
    }

    fn webdav_upload(&self, config: &SyncConfig, snapshot: &Snapshot) -> Result<(), String> {
        let url = format!(
            "{}/{}",
            config.dav_url.trim_end_matches('/'),
            snapshot.name
        );
        let settings = format!(
            "url = \"{}\"\nrequest = \"PUT\"\nuser = \"{}:{}\"\nheader = \"Content-Type: application/octet-stream\"\nupload-file = \"{}\"\n",
            curl_escape(&url),
            curl_escape(&config.dav_user),
            curl_escape(&config.dav_pass),
            curl_escape(&snapshot.path)
        );
        run_curl(&settings).map(|_| ())
    }

    fn webdav_download_latest(&self, config: &SyncConfig) -> Result<String, String> {
        if config.remote_name.trim().is_empty() {
            return Err("Sync a snapshot first".into());
        }
        let url = format!(
            "{}/{}",
            config.dav_url.trim_end_matches('/'),
            config.remote_name
        );
        let target = self
            .db
            .backup_dir()
            .join(format!("lattice-sync-{}.db", Local::now().format("%Y%m%d-%H%M%S")));
        std::fs::create_dir_all(self.db.backup_dir()).map_err(|e| format!("{e}"))?;
        let settings = format!(
            "url = \"{}\"\nuser = \"{}:{}\"\noutput = \"{}\"\n",
            curl_escape(&url),
            curl_escape(&config.dav_user),
            curl_escape(&config.dav_pass),
            curl_escape(&target.to_string_lossy())
        );
        run_curl(&settings)?;
        Ok(target.to_string_lossy().to_string())
    }

    // ------------------------------------------------------------ formatting

    pub(crate) fn greeting(&self) -> &'static str {
        match Local::now().hour() {
            0..=4 => "Still awake",
            5..=11 => "Good morning",
            12..=16 => "Good afternoon",
            17..=21 => "Good evening",
            _ => "Late, gently",
        }
    }

    pub(crate) fn first_name(&self) -> String {
        self.account
            .as_ref()
            .and_then(|a| a.name.split_whitespace().next().map(|s| s.to_string()))
            .unwrap_or_else(|| "you".to_string())
    }

    pub(crate) fn date_line(&self) -> String {
        let now = Local::now();
        format!("{}, {} {}", now.format("%A"), now.day(), now.format("%B"))
    }

    pub(crate) fn today_clock(&self) -> String {
        Local::now().format("%H:%M").to_string()
    }
}

pub(crate) fn day_of(offset: i64) -> String {
    (Local::now() - Duration::days(offset))
        .format("%Y-%m-%d")
        .to_string()
}

pub(crate) fn trim_num(v: f64) -> String {
    if (v - v.round()).abs() < 0.001 {
        format!("{}", v.round() as i64)
    } else {
        format!("{:.1}", v)
    }
}

pub(crate) fn roman(mut n: i32) -> String {
    const VALS: [(i32, &str); 13] = [
        (1000, "M"),
        (900, "CM"),
        (500, "D"),
        (400, "CD"),
        (100, "C"),
        (90, "XC"),
        (50, "L"),
        (40, "XL"),
        (10, "X"),
        (9, "IX"),
        (5, "V"),
        (4, "IV"),
        (1, "I"),
    ];
    let mut out = String::new();
    for (value, glyph) in VALS {
        while n >= value {
            out.push_str(glyph);
            n -= value;
        }
    }
    out
}

pub(crate) fn priority_color(pal: &crate::theme::Palette, priority: TaskPriority) -> Hsla {
    match priority {
        TaskPriority::Critical => crate::theme::c(pal.accent),
        TaskPriority::High => crate::theme::c(pal.rose),
        TaskPriority::Medium => crate::theme::c(pal.blue),
        TaskPriority::Low => crate::theme::c(pal.olive),
        TaskPriority::Someday => crate::theme::c(pal.plum),
        TaskPriority::Unset => crate::theme::c(pal.text_3),
    }
}

pub(crate) fn area_color(pal: &crate::theme::Palette, area: &str) -> Hsla {
    match area {
        "Work" => crate::theme::c(pal.plum),
        "Health" => crate::theme::c(pal.olive),
        "Home" => crate::theme::c(pal.accent),
        "Learning" => crate::theme::c(pal.blue),
        "Reading" => crate::theme::c(pal.olive),
        "Travel" => crate::theme::c(pal.blue),
        "Product" | "Design" => crate::theme::c(pal.accent),
        "Business" => crate::theme::c(pal.plum),
        _ => crate::theme::c(pal.text_3),
    }
}

/// Badge colors for a status inside a given skin.
pub(crate) fn status_tone(pal: &crate::theme::Palette, status: Status) -> (Hsla, Hsla) {
    let accent = crate::theme::c(pal.accent);
    let olive = crate::theme::c(pal.olive);
    let blue = crate::theme::c(pal.blue);
    let plum = crate::theme::c(pal.plum);
    let teal = crate::theme::c(pal.teal);
    match status {
        Status::Done | Status::Win | Status::Pros => (olive, crate::theme::a(pal.olive, 0.16)),
        Status::Incomplete | Status::Scheduling => (blue, crate::theme::a(pal.blue, 0.16)),
        Status::Canceled => (crate::theme::c(pal.text_3), crate::theme::a(pal.text_3, 0.10)),
        Status::Forwarded | Status::Savings => (crate::theme::c(pal.olive), crate::theme::a(pal.olive, 0.12)),
        Status::Question | Status::Information => (blue, crate::theme::a(pal.blue, 0.12)),
        Status::Important | Status::Fire => (accent, crate::theme::a(pal.accent, 0.16)),
        Status::Star | Status::Idea | Status::Key => (accent, crate::theme::a(pal.accent, 0.14)),
        Status::Quote | Status::Cons | Status::Down => (plum, crate::theme::a(pal.plum, 0.14)),
        Status::Location | Status::Bookmark => (blue, crate::theme::a(pal.blue, 0.12)),
        Status::Up => (teal, crate::theme::a(pal.teal, 0.14)),
        Status::Todo => (crate::theme::c(pal.text_3), crate::theme::a(pal.text_3, 0.08)),
        Status::Custom(id) => {
            let tone_key = custom_status_def(id)
                .map(|d| d.tone)
                .unwrap_or_else(|| "accent".into());
            match tone_key.as_str() {
                "olive" => (olive, crate::theme::a(pal.olive, 0.16)),
                "blue" => (blue, crate::theme::a(pal.blue, 0.14)),
                "plum" => (plum, crate::theme::a(pal.plum, 0.14)),
                "teal" => (teal, crate::theme::a(pal.teal, 0.14)),
                "rose" => (crate::theme::c(pal.rose), crate::theme::a(pal.rose, 0.14)),
                _ => (accent, crate::theme::a(pal.accent, 0.14)),
            }
        }
    }
}

// ------------------------------------------------------------- small utils

fn curl_escape(value: &str) -> String {
    value.replace('\\', "\\\\").replace('"', "\\\"")
}

fn run_curl(config: &str) -> Result<String, String> {
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let path = std::env::temp_dir().join(format!("lattice-curl-{stamp}.cfg"));
    std::fs::write(&path, config).map_err(|e| format!("{e}"))?;
    let output = crate::files::quiet(Command::new("curl"))
        .args([
            "--silent",
            "--show-error",
            "--fail",
            "--config",
            &path.to_string_lossy(),
        ])
        .output();
    let _ = std::fs::remove_file(&path);
    match output {
        Ok(out) if out.status.success() => Ok(String::from_utf8_lossy(&out.stdout).to_string()),
        Ok(out) => Err(String::from_utf8_lossy(&out.stderr).trim().to_string()),
        Err(_) => Err("curl is not available on this machine".into()),
    }
}

/// Composer grammar shared by every task input: words make the title,
/// `#tag` adds tags, `!p0`..`!p5` sets priority.
pub(crate) fn parse_task_grammar(raw: &str) -> (String, Vec<String>, Option<TaskPriority>) {
    let mut words: Vec<&str> = Vec::new();
    let mut tags: Vec<String> = Vec::new();
    let mut priority: Option<TaskPriority> = None;
    for word in raw.split_whitespace() {
        if let Some(tag) = word.strip_prefix('#') {
            if !tag.is_empty() {
                tags.push(tag.to_lowercase());
            }
        } else if let Some(code) = word.strip_prefix('!') {
            match code.to_lowercase().as_str() {
                "p0" => priority = Some(TaskPriority::Critical),
                "p1" => priority = Some(TaskPriority::High),
                "p2" => priority = Some(TaskPriority::Medium),
                "p3" => priority = Some(TaskPriority::Low),
                "p4" => priority = Some(TaskPriority::Someday),
                "p5" => priority = Some(TaskPriority::Unset),
                _ => words.push(word),
            }
        } else {
            words.push(word);
        }
    }
    (words.join(" "), tags, priority)
}

/// "07:30" → minutes since midnight.
pub(crate) fn parse_hhmm(raw: &str) -> Option<i64> {
    let (h, m) = raw.trim().split_once(':')?;
    let h: i64 = h.parse().ok()?;
    let m: i64 = m.parse().ok()?;
    if (0..24).contains(&h) && (0..60).contains(&m) {
        Some(h * 60 + m)
    } else {
        None
    }
}

/// "25" minutes, "1.5h" hours, "90m", or "1:30".
pub(crate) fn parse_duration(raw: &str) -> Option<i64> {
    let text = raw.trim().to_lowercase();
    if text.is_empty() {
        return None;
    }
    if let Some((h, m)) = text.split_once(':') {
        let hours: f64 = h.parse().ok()?;
        let minutes: f64 = m.parse().ok()?;
        return Some(((hours * 3600.0) + (minutes * 60.0)).round() as i64);
    }
    if let Some(h) = text.strip_suffix('h') {
        return Some((h.trim().parse::<f64>().ok()? * 3600.0).round() as i64);
    }
    if let Some(m) = text.strip_suffix('m') {
        return Some((m.trim().parse::<f64>().ok()? * 60.0).round() as i64);
    }
    Some((text.parse::<f64>().ok()? * 60.0).round() as i64)
}

/// 0 -> "0m", 45 -> "45s", 600 -> "10m", 3900 -> "1h 05m".
pub(crate) fn fmt_duration(seconds: i64) -> String {
    let s = seconds.max(0);
    if s == 0 {
        return "0m".to_string();
    }
    if s < 60 {
        return format!("{s}s");
    }
    let minutes = s / 60;
    let hours = minutes / 60;
    let rest = minutes % 60;
    if hours > 0 {
        format!("{hours}h {rest:02}m")
    } else {
        format!("{rest}m")
    }
}

pub(crate) fn parse_task_reminder(at: &str) -> Option<chrono::NaiveDateTime> {
    let clean = at.trim();
    chrono::NaiveDateTime::parse_from_str(clean, "%Y-%m-%d %H:%M")
        .or_else(|_| chrono::NaiveDateTime::parse_from_str(clean, "%Y-%m-%d %H:%M:%S"))
        .ok()
}

// ------------------------------------------------------------ recurrence helpers

pub(crate) fn weekday_mask_label(mask: u8) -> String {
    ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"]
        .iter()
        .enumerate()
        .filter(|(bit, _)| mask & (1 << bit) != 0)
        .map(|(_, label)| *label)
        .collect::<Vec<_>>()
        .join(" · ")
}

pub(crate) fn repeat_unit_noun(unit: &str, interval: i64) -> String {
    match unit {
        "day" => if interval == 1 { "day".into() } else { "days".into() },
        "week" => if interval == 1 { "week".into() } else { "weeks".into() },
        "month" => if interval == 1 { "month".into() } else { "months".into() },
        "year" => if interval == 1 { "year".into() } else { "years".into() },
        _ => "day".into(),
    }
}

pub(crate) fn repeat_label(unit: &str, interval: i64, days: u8) -> String {
    let n = interval.max(1);
    match unit {
        "day" => {
            if n == 1 {
                "Every day".into()
            } else {
                format!("Every {n} days")
            }
        }
        "week" => {
            if days != 0 {
                let mask = weekday_mask_label(days);
                if n == 1 {
                    format!("Every week · {mask}")
                } else {
                    format!("Every {n} weeks · {mask}")
                }
            } else if n == 1 {
                "Every week".into()
            } else {
                format!("Every {n} weeks")
            }
        }
        "month" => {
            if n == 1 {
                "Every month".into()
            } else {
                format!("Every {n} months")
            }
        }
        "year" => {
            if n == 1 {
                "Every year".into()
            } else {
                format!("Every {n} years")
            }
        }
        _ => String::new(),
    }
}

pub(crate) fn repeat_short(unit: &str, interval: i64, days: u8) -> String {
    let n = interval.max(1);
    match unit {
        "day" => if n == 1 { "DAILY".into() } else { format!("EVERY {n} DAYS") },
        "week" => {
            if days != 0 {
                let mask = ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"]
                    .iter()
                    .enumerate()
                    .filter(|(bit, _)| days & (1 << bit) != 0)
                    .map(|(_, label)| *label)
                    .collect::<Vec<_>>()
                    .join("/");
                if n == 1 {
                    format!("WEEKLY · {mask}")
                } else {
                    format!("EVERY {n} WEEKS · {mask}")
                }
            } else if n == 1 {
                "WEEKLY".into()
            } else {
                format!("EVERY {n} WEEKS")
            }
        }
        "month" => if n == 1 { "MONTHLY".into() } else { format!("EVERY {n} MONTHS") },
        "year" => if n == 1 { "YEARLY".into() } else { format!("EVERY {n} YEARS") },
        _ => String::new(),
    }
}

pub(crate) fn add_months_clamped(date: NaiveDate, months: i64) -> NaiveDate {
    let total = date.year() as i64 * 12 + (date.month0() as i64) + months;
    let year = total.div_euclid(12) as i32;
    let month0 = total.rem_euclid(12) as u32;
    let month = month0 + 1;
    let mut day = date.day();
    loop {
        if let Some(candidate) = NaiveDate::from_ymd_opt(year, month, day) {
            return candidate;
        }
        day = day.saturating_sub(1).max(1);
    }
}

pub(crate) fn next_repeat_date(
    unit: &str,
    interval: i64,
    days: u8,
    anchor: NaiveDate,
    after: NaiveDate,
) -> NaiveDate {
    let n = interval.max(1);
    let base = if anchor > after { anchor } else { after };
    match unit {
        "day" => base + Duration::days(n),
        "week" => {
            if days != 0 {
                let anchor_monday =
                    anchor - Duration::days(anchor.weekday().num_days_from_monday() as i64);
                for offset in 1..=3660i64 {
                    let date = after + Duration::days(offset);
                    let bit = 1u8 << date.weekday().num_days_from_monday();
                    if days & bit == 0 {
                        continue;
                    }
                    let week_index = (date - anchor_monday).num_days().div_euclid(7);
                    if week_index.rem_euclid(n) == 0 {
                        return date;
                    }
                }
                after + Duration::days(7)
            } else {
                base + Duration::days(7 * n)
            }
        }
        "month" => add_months_clamped(base, n),
        "year" => add_months_clamped(base, 12 * n),
        _ => after,
    }
}

