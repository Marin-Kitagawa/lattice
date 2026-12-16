//! Command palette: Ctrl+K (or the top-bar command button) jumps to pages,
//! runs create/actions, and finds tasks, habits, lists and more.

use crate::icons;
use crate::model::*;
use crate::state::*;
use crate::text_input::{TextCallbacks, TextField};
use crate::theme::{a, c};
use crate::views::markdown::strip_markdown_inline;
use gpui_kit::prelude::*;
use gpui_kit::*;

#[derive(Clone, PartialEq)]
pub(crate) enum PaletteAction {
    Page(Page),
    NewTask,
    NewHabit,
    NewMood,
    NewLink,
    NewJourney,
    NewStatus,
    NewCategory,
    ToggleSkin,
    Notifications,
    QuickCapture,
    Shortcuts,
    ExportInsights,
    NewFromTemplate(String),
    ApplyView(i64),
    SkipHabit(i64),
    PauseHabits,
    ResumeHabits,
    ExportMoodCsv,
    OpenReview,
    ToggleOverviewWidgets,
    ExportInsightsPng,
    OpenAutomations,
    Mention { kind: &'static str, id: i64 },
}

#[derive(Clone)]
pub(crate) struct PaletteItem {
    pub label: String,
    pub hint: String,
    pub group: &'static str,
    pub icon: &'static str,
    pub action: PaletteAction,
}

/// Fuzzy subsequence score used by the palette. Empty query matches anything.
/// Multi-word queries must match every word (in any order) within the haystack.
pub(crate) fn fuzzy_score(query: &str, haystack: &str) -> Option<i32> {
    let hay = haystack.to_lowercase();
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return Some(0);
    }
    let hay_chars: Vec<char> = hay.chars().collect();
    let mut total = 0i32;
    for word in q.split_whitespace() {
        let needle: Vec<char> = word.chars().collect();
        let mut ci = 0usize;
        let mut score = 0i32;
        let mut last: Option<usize> = None;
        for (idx, ch) in hay_chars.iter().enumerate() {
            if ci < needle.len() && *ch == needle[ci] {
                let mut pts = 10;
                if let Some(prev) = last {
                    if idx == prev + 1 {
                        pts += 14;
                    }
                }
                if idx == 0
                    || matches!(hay_chars[idx - 1], ' ' | '-' | '_' | '/' | '·' | '[' | '(')
                {
                    pts += 12;
                }
                score += pts;
                last = Some(idx);
                ci += 1;
            }
        }
        if ci < needle.len() {
            return None;
        }
        if hay.contains(word) {
            score += 36;
        }
        total += score;
    }
    Some(total)
}

const PALETTE_LIMIT: usize = 60;

/// `>` restricts a palette query to commands only; everything after it is trimmed.
fn palette_parse_query(raw: &str) -> (bool, &str) {
    let raw = raw.trim();
    match raw.strip_prefix('>') {
        Some(rest) => (true, rest.trim()),
        None => (false, raw),
    }
}

/// Empty queries show the command list. Otherwise commands (and optionally
/// live entities) are fuzzy-filtered, ranked by score, then original order,
/// and capped so the overlay stays snappy on large ledgers.
fn rank_palette_items(
    commands: Vec<PaletteItem>,
    entities: Vec<PaletteItem>,
    raw: &str,
) -> Vec<PaletteItem> {
    let (commands_only, needle) = palette_parse_query(raw);
    if needle.is_empty() {
        return commands;
    }
    let mut pool = commands;
    if !commands_only {
        pool.extend(entities);
    }
    let mut scored: Vec<(i32, usize, PaletteItem)> = pool
        .into_iter()
        .enumerate()
        .filter_map(|(index, item)| {
            let haystack = format!("{} {} {}", item.label, item.hint, item.group);
            fuzzy_score(needle, &haystack).map(|score| {
                let bonus = if item.label.eq_ignore_ascii_case(needle) {
                    80
                } else {
                    0
                };
                (score + bonus, index, item)
            })
        })
        .collect();
    scored.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    scored
        .into_iter()
        .take(PALETTE_LIMIT)
        .map(|(_, _, item)| item)
        .collect()
}

impl Lattice {
    fn palette_command_items(&self) -> Vec<PaletteItem> {
        let pal = self.pal();
        let mut items = Vec::new();
        for page in Page::ALL {
            items.push(PaletteItem {
                label: format!("Go to {}", page.label()),
                hint: format!("Open the {} page", page.label()),
                group: "Navigate",
                icon: page.icon(),
                action: PaletteAction::Page(page),
            });
        }
        items.push(PaletteItem {
            label: "Automations".to_string(),
            hint: "Choose built-in rules that run when a task editor saves".to_string(),
            group: "Actions",
            icon: "settings",
            action: PaletteAction::OpenAutomations,
        });
        items.push(PaletteItem {
            label: "Open weekly review".to_string(),
            hint: "Summarise the week and write a reflection".to_string(),
            group: "Actions",
            icon: "book",
            action: PaletteAction::OpenReview,
        });
        items.push(PaletteItem {
            label: "Export insights PNG".to_string(),
            hint: "Render a shareable Insights infographic to exports/".to_string(),
            group: "Actions",
            icon: "book",
            action: PaletteAction::ExportInsightsPng,
        });
        items.push(PaletteItem {
            label: "Toggle Overview widgets".to_string(),
            hint: format!(
                "Currently {} — this-week widget strip on Overview",
                if self.overview_widgets { "shown" } else { "hidden" }
            ),
            group: "Actions",
            icon: "layers",
            action: PaletteAction::ToggleOverviewWidgets,
        });
        let today_key = chrono::Local::now().format("%Y-%m-%d").to_string();
        for habit in self.root_habits() {
            let skipped = self.habit_skips.contains(&(habit.id, today_key.clone()));
            let paused = self.habit_exempt(habit.id, &today_key);
            items.push(PaletteItem {
                label: format!(
                    "{} today · {}",
                    if skipped {
                        "Unskip"
                    } else if paused {
                        "Paused"
                    } else {
                        "Skip"
                    },
                    habit.name
                ),
                hint: "Exempt this habit day from streaks, averages and heatmaps".to_string(),
                group: "Wellbeing",
                icon: "heart",
                action: PaletteAction::SkipHabit(habit.id),
            });
        }
        items.push(PaletteItem {
            label: "Pause habit tracking · 7 days".to_string(),
            hint: "Account-wide pause; exempt days count as kept".to_string(),
            group: "Wellbeing",
            icon: "heart",
            action: PaletteAction::PauseHabits,
        });
        if !self.pauses.is_empty() {
            items.push(PaletteItem {
                label: "Resume habit tracking".to_string(),
                hint: format!("Clear {} active pause range(s)", self.pauses.len()),
                group: "Wellbeing",
                icon: "heart",
                action: PaletteAction::ResumeHabits,
            });
        }
        items.push(PaletteItem {
            label: "Export mood journal CSV".to_string(),
            hint: "All moods with #tags, scores and notes to exports/ and clipboard".to_string(),
            group: "Wellbeing",
            icon: "smile",
            action: PaletteAction::ExportMoodCsv,
        });
        for view in &self.saved_views {
            items.push(PaletteItem {
                label: format!("Open smart list · {}", view.name),
                hint: "Apply a saved Tasks search and filter combination".to_string(),
                group: "Smart lists",
                icon: "layers",
                action: PaletteAction::ApplyView(view.id),
            });
        }
        for template in &self.templates {
            items.push(PaletteItem {
                label: format!("New from template · {}", template.name),
                hint: "Start a new task from this saved template".to_string(),
                group: "Templates",
                icon: "book",
                action: PaletteAction::NewFromTemplate(template.name.clone()),
            });
        }
        for (label, hint, icon, action) in [
            (
                "New task",
                "Open the task editor",
                "plus",
                PaletteAction::NewTask,
            ),
            (
                "New habit",
                "Open the habit editor",
                "chart",
                PaletteAction::NewHabit,
            ),
            (
                "New mood",
                "Log a feeling with an optional note and mark",
                "smile",
                PaletteAction::NewMood,
            ),
            (
                "New link",
                "Save a page to the reading list",
                "book",
                PaletteAction::NewLink,
            ),
            (
                "New journey",
                "Start a journey of moments",
                "route",
                PaletteAction::NewJourney,
            ),
            (
                "New status",
                "Create a custom status and its board column",
                "flag",
                PaletteAction::NewStatus,
            ),
            (
                "New category",
                "Group tasks and habits with an icon and colour",
                "shapes",
                PaletteAction::NewCategory,
            ),
        ] {
            items.push(PaletteItem {
                label: label.to_string(),
                hint: hint.to_string(),
                group: "Create",
                icon,
                action,
            });
        }
        items.push(PaletteItem {
            label: "Toggle skin".to_string(),
            hint: format!(
                "Currently {} — switch Organico / Midnight Brass",
                if pal.diamond {
                    "Midnight Brass"
                } else {
                    "Organico"
                }
            ),
            group: "Actions",
            icon: "moon",
            action: PaletteAction::ToggleSkin,
        });
        let unread = self.unread_notifications();
        items.push(PaletteItem {
            label: "Quick capture".to_string(),
            hint: "Capture a task from anywhere · Ctrl+Shift+Space".to_string(),
            group: "Actions",
            icon: "pencil",
            action: PaletteAction::QuickCapture,
        });
        items.push(PaletteItem {
            label: "Keyboard shortcuts".to_string(),
            hint: "Show every shortcut in one place · F1 / Ctrl+/".to_string(),
            group: "Actions",
            icon: "command",
            action: PaletteAction::Shortcuts,
        });
        items.push(PaletteItem {
            label: "Export insights CSV".to_string(),
            hint: "Save a timestamped CSV to exports/ and copy it to the clipboard".to_string(),
            group: "Actions",
            icon: "book",
            action: PaletteAction::ExportInsights,
        });
        items.push(PaletteItem {
            label: "Open notifications".to_string(),
            hint: if unread > 0 {
                format!("{unread} unread · notification center")
            } else {
                "Notification center · reminders and toast log".to_string()
            },
            group: "Actions",
            icon: "bell",
            action: PaletteAction::Notifications,
        });
        items
    }

    fn palette_entity_items(&self) -> Vec<PaletteItem> {
        let mut items = Vec::new();
        for task in &self.tasks {
            let label = strip_markdown_inline(&task.title).trim().to_string();
            if label.is_empty() {
                continue;
            }
            let project = if task.project.trim().is_empty() {
                "Inbox"
            } else {
                task.project.as_str()
            };
            items.push(PaletteItem {
                label,
                hint: format!("Task · {} · {}", task.status.label(), project),
                group: "Tasks",
                icon: "check",
                action: PaletteAction::Mention {
                    kind: "task",
                    id: task.id,
                },
            });
        }
        for habit in &self.habits {
            items.push(PaletteItem {
                label: habit.name.clone(),
                hint: format!(
                    "Habit · {} · {}",
                    habit.mode,
                    if habit.note.trim().is_empty() {
                        "no note"
                    } else {
                        "with note"
                    }
                ),
                group: "Habits",
                icon: "trend",
                action: PaletteAction::Mention {
                    kind: "habit",
                    id: habit.id,
                },
            });
        }
        for list in &self.reading_lists {
            items.push(PaletteItem {
                label: list.name.clone(),
                hint: "Reading list".to_string(),
                group: "Reading",
                icon: "book",
                action: PaletteAction::Mention {
                    kind: "reading",
                    id: list.id,
                },
            });
        }
        for item in &self.reading_items {
            items.push(PaletteItem {
                label: item.title.clone(),
                hint: format!(
                    "Reading item · {}",
                    if item.read { "read" } else { "queued" }
                ),
                group: "Reading",
                icon: "book",
                action: PaletteAction::Mention {
                    kind: "reading-item",
                    id: item.id,
                },
            });
        }
        for journey in &self.journeys {
            items.push(PaletteItem {
                label: journey.name.clone(),
                hint: "Journey".to_string(),
                group: "Journeys",
                icon: "route",
                action: PaletteAction::Mention {
                    kind: "journey",
                    id: journey.id,
                },
            });
        }
        for entry in &self.journey_entries {
            items.push(PaletteItem {
                label: entry.title.clone(),
                hint: format!("Journey moment · {}", entry.happened_on),
                group: "Journeys",
                icon: "flag",
                action: PaletteAction::Mention {
                    kind: "journey-entry",
                    id: entry.id,
                },
            });
        }
        for mood in &self.moods {
            let def = mood_def(&mood.key);
            let label = if mood.note.trim().is_empty() {
                format!("{} · {}", mood.emoji, def.label)
            } else {
                format!("{} · {}", mood.emoji, mood.note.trim())
            };
            items.push(PaletteItem {
                label,
                hint: format!("Mood · {}", mood.day),
                group: "Moods",
                icon: "smile",
                action: PaletteAction::Mention {
                    kind: "mood",
                    id: mood.id,
                },
            });
        }
        for category in &self.categories {
            items.push(PaletteItem {
                label: category.name.clone(),
                hint: "Category".to_string(),
                group: "Categories",
                icon: "shapes",
                action: PaletteAction::Mention {
                    kind: "category",
                    id: category.id,
                },
            });
        }
        for project in &self.projects {
            items.push(PaletteItem {
                label: project.name.clone(),
                hint: "Project".to_string(),
                group: "Structure",
                icon: "folder",
                action: PaletteAction::Mention {
                    kind: "project",
                    id: project.id,
                },
            });
        }
        for profile in &self.profiles {
            items.push(PaletteItem {
                label: profile.name.clone(),
                hint: "Profile".to_string(),
                group: "Structure",
                icon: "user",
                action: PaletteAction::Mention {
                    kind: "profile",
                    id: profile.id,
                },
            });
        }
        for workspace in &self.workspaces {
            items.push(PaletteItem {
                label: workspace.name.clone(),
                hint: "Workspace".to_string(),
                group: "Structure",
                icon: "layers",
                action: PaletteAction::Mention {
                    kind: "workspace",
                    id: workspace.id,
                },
            });
        }
        items
    }

    fn palette_fts_items(&self) -> Vec<PaletteItem> {
        let (commands_only, needle) = palette_parse_query(&self.palette_query);
        if commands_only || needle.is_empty() {
            return Vec::new();
        }
        let Some(account) = self.account.as_ref().map(|account| account.id) else {
            return Vec::new();
        };
        self.db
            .search_fts(account, needle, 14)
            .into_iter()
            .filter_map(|(kind, id, title, snippet)| {
                let clean_title = strip_markdown_inline(&title).trim().to_string();
                if clean_title.is_empty() {
                    return None;
                }
                let (kind_static, icon, label) = match kind.as_str() {
                    "task" => ("task", "check", "Task"),
                    "habit" => ("habit", "trend", "Habit"),
                    "reading-item" => ("reading-item", "book", "Reading"),
                    "journey" => ("journey", "route", "Journey"),
                    "journey-entry" => ("journey-entry", "flag", "Moment"),
                    "mood" => ("mood", "smile", "Mood"),
                    "category" => ("category", "shapes", "Category"),
                    "project" => ("project", "folder", "Project"),
                    _ => return None,
                };
                let clean_snippet = snippet.replace(['«', '»'], "").replace('…', " · ");
                let clean_snippet = clean_snippet.trim().trim_matches('·').trim();
                let hint = if clean_snippet.is_empty() {
                    label.to_string()
                } else {
                    format!("{label} · {clean_snippet}")
                };
                Some(PaletteItem {
                    label: clean_title,
                    hint,
                    group: "Full text",
                    icon,
                    action: PaletteAction::Mention {
                        kind: kind_static,
                        id,
                    },
                })
            })
            .collect()
    }

    pub(crate) fn palette_results(&self) -> Vec<PaletteItem> {
        let (commands_only, needle) = palette_parse_query(&self.palette_query);
        if needle.is_empty() {
            return self.palette_command_items();
        }
        let commands = self.palette_command_items();
        let entities = if commands_only {
            Vec::new()
        } else {
            self.palette_entity_items()
        };
        let mut results = rank_palette_items(commands, entities, &self.palette_query);
        if !commands_only {
            for hit in self.palette_fts_items() {
                if results.len() >= PALETTE_LIMIT {
                    break;
                }
                if !results.iter().any(|item| item.action == hit.action) {
                    results.push(hit);
                }
            }
        }
        results
    }

    pub(crate) fn run_palette_action(
        &mut self,
        action: PaletteAction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match action {
            PaletteAction::Page(page) => self.go(page, cx),
            PaletteAction::NewTask => self.open_new_task(window, cx),
            PaletteAction::NewHabit => self.open_new_habit(window, cx),
            PaletteAction::NewMood => self.open_new_mood_editor(window, cx),
            PaletteAction::NewLink => self.open_reading_form(window, cx),
            PaletteAction::NewJourney => self.open_journey_form(window, cx),
            PaletteAction::NewStatus => self.open_status_form(window, cx),
            PaletteAction::NewCategory => self.open_category_form(None, window, cx),
            PaletteAction::ToggleSkin => self.toggle_skin(cx),
            PaletteAction::Notifications => self.open_notifications(cx),
            PaletteAction::QuickCapture => self.open_quick_capture(window, cx),
            PaletteAction::Shortcuts => self.open_shortcuts(window, cx),
            PaletteAction::ExportInsights => self.export_insights_csv(cx),
            PaletteAction::NewFromTemplate(name) => {
                self.open_template_editor(&name, window, cx)
            }
            PaletteAction::ApplyView(id) => self.apply_saved_view(id, cx),
            PaletteAction::SkipHabit(id) => self.toggle_habit_skip_today(id, cx),
            PaletteAction::PauseHabits => self.pause_habits(7, cx),
            PaletteAction::ResumeHabits => self.resume_habits(cx),
            PaletteAction::ExportMoodCsv => self.export_mood_journal_csv(cx),
            PaletteAction::OpenReview => self.open_review(window, cx),
            PaletteAction::ToggleOverviewWidgets => self.toggle_overview_widgets(cx),
            PaletteAction::ExportInsightsPng => self.export_insights_png(cx),
            PaletteAction::OpenAutomations => self.open_automations(window, cx),
            PaletteAction::Mention { kind, id } => self.open_mention(kind, id, window, cx),
        }
    }

    pub(crate) fn palette_button(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        let size = if brass { 32.0 } else { 36.0 };
        div()
            .flex()
            .flex_shrink_0()
            .items_center()
            .justify_center()
            .w(px(size))
            .h(px(size))
            .rounded(px(if brass { 1. } else { 999. }))
            .border_1()
            .border_color(c(pal.line))
            .bg(if brass {
                a(0x000000, 0.0)
            } else {
                c(pal.surface)
            })
            .child(icons::icon("command", 14.0, c(pal.text_2)))
            .cursor_pointer()
            .hover(move |s| s.border_color(c(pal.line_2)).bg(a(pal.accent, 0.07)))
            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, window, cx| {
                cx.stop_propagation();
                this.open_palette(window, cx);
            }))
            .into_any_element()
    }

    pub(crate) fn palette_overlay(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        let results = self.palette_results();
        let count = results.len();
        let selected = self.palette_index.min(count.saturating_sub(1));
        let focus = self.palette_focus.clone();
        let focused = focus.is_focused(window);
        let draft = self.palette_query.clone();
        let input = TextField::new(
            "palette.query",
            draft,
            "Jump to a page, open a task or habit, or run a command…",
            focus,
            focused,
            self.sans(),
            14.0,
            c(pal.text),
            c(pal.text_3),
            c(pal.accent),
            a(pal.accent, 0.22),
        );
        let field = self.text_input(
            input,
            TextCallbacks::change(|this, text| {
                this.palette_query = text;
                this.palette_index = 0;
            })
            .on_enter(|this, window, cx| this.palette_run(window, cx))
            .on_escape(|this, _, cx| this.close_palette(cx)),
            cx,
        );

        let search_box = div()
            .flex()
            .items_center()
            .gap(px(9.))
            .h(px(46.))
            .px(px(if brass { 11. } else { 13. }))
            .rounded(px(if brass { 1. } else { 10. }))
            .border_1()
            .border_color(if focused { c(pal.accent) } else { a(pal.line_2, 1.0) })
            .bg(if brass {
                c(pal.surface_2)
            } else {
                c(pal.bg_soft)
            })
            .cursor_text()
            .child(icons::icon(
                "command",
                15.0,
                if focused {
                    c(pal.accent)
                } else {
                    c(pal.text_3)
                },
            ))
            .child(div().flex_1().min_w(px(0.)).child(field));

        let mut list = div()
            .id("palette-results")
            .flex()
            .flex_col()
            .gap(px(3.))
            .max_h(px(420.))
            .overflow_y_scroll()
            .pr(px(4.));
        if count == 0 {
            list = list.child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(5.))
                    .py(px(28.))
                    .child(self.t(
                        "No matches.",
                        if brass { 12. } else { 12.5 },
                        c(pal.text_2),
                    ))
                    .child(self.mono(
                        "START WITH > TO SEARCH COMMANDS ONLY",
                        if brass { 6.2 } else { 7.0 },
                        c(pal.text_3),
                    )),
            );
        }
        for (index, item) in results.iter().enumerate() {
            let active = index == selected;
            let row = div()
                .flex()
                .items_center()
                .gap(px(10.))
                .w_full()
                .px(px(if brass { 8. } else { 10. }))
                .py(px(if brass { 7. } else { 8. }))
                .rounded(px(if brass { 1. } else { 9. }))
                .border_1()
                .border_color(if active {
                    a(pal.accent, 0.55)
                } else {
                    a(0x000000, 0.0)
                })
                .bg(if active {
                    a(pal.accent, if brass { 0.11 } else { 0.08 })
                } else if brass {
                    a(0xFFFFFF, 0.012)
                } else {
                    c(pal.surface)
                })
                .cursor_pointer()
                .hover(move |s| s.bg(a(pal.accent, 0.08)))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_center()
                        .w(px(28.))
                        .h(px(28.))
                        .flex_shrink_0()
                        .rounded(px(if brass { 1. } else { 8. }))
                        .bg(a(pal.accent, if active { 0.16 } else { 0.09 }))
                        .child(icons::icon(
                            item.icon,
                            13.0,
                            if active { c(pal.accent) } else { c(pal.text_2) },
                        )),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .flex_1()
                        .min_w(px(0.))
                        .gap(px(1.))
                        .child(
                            self.t(
                                item.label.clone(),
                                if brass { 12.2 } else { 12.8 },
                                c(pal.text),
                            )
                            .font_weight(if active {
                                FontWeight::SEMIBOLD
                            } else {
                                FontWeight::MEDIUM
                            })
                            .text_ellipsis(),
                        )
                        .child(
                            self.mono(
                                item.hint.clone(),
                                if brass { 6.3 } else { 7.1 },
                                c(pal.text_3),
                            )
                            .text_ellipsis(),
                        ),
                )
                .child(self.mono(
                    item.group.to_uppercase(),
                    if brass { 5.7 } else { 6.4 },
                    if active {
                        c(pal.accent)
                    } else {
                        a(pal.text_3, 0.85)
                    },
                ))
                .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, window, cx| {
                    cx.stop_propagation();
                    this.palette_index = index;
                    this.palette_run(window, cx);
                }));
            list = list.child(row);
        }

        let card = div()
            .flex()
            .flex_col()
            .gap(px(10.))
            .w(px(620.))
            .p(px(if brass { 14. } else { 16. }))
            .rounded(px(if brass { 2. } else { 16. }))
            .border_1()
            .border_color(if brass { c(pal.line) } else { c(pal.line_2) })
            .bg(c(pal.surface))
            .shadow(vec![crate::app::bs(
                px(0.),
                px(22.),
                px(54.),
                px(-24.),
                a(pal.shadow, 0.45),
            )])
            .on_mouse_down(MouseButton::Left, cx.listener(|_, _, _, cx| {
                cx.stop_propagation();
            }))
            .on_key_down(cx.listener(|this, ev: &KeyDownEvent, _, cx| {
                match ev.keystroke.key.as_str() {
                    "down" => {
                        cx.stop_propagation();
                        this.palette_move(1, cx);
                    }
                    "up" => {
                        cx.stop_propagation();
                        this.palette_move(-1, cx);
                    }
                    _ => {}
                }
            }))
            .child(search_box)
            .child(list)
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .pt(px(4.))
                    .border_t_1()
                    .border_color(a(pal.line, 0.7))
                    .child(self.mono(
                        if count == 0 {
                            "0 RESULTS".to_string()
                        } else {
                            format!("{} · {} RESULTS", selected + 1, count)
                        },
                        if brass { 6.2 } else { 7.0 },
                        c(pal.text_3),
                    ))
                    .child(self.mono(
                        "↑↓ MOVE · ENTER RUN · ESC CLOSE · CTRL+K",
                        if brass { 6.0 } else { 6.8 },
                        c(pal.text_3),
                    )),
            );

        div()
            .absolute()
            .top(px(0.))
            .left(px(0.))
            .size_full()
            .occlude()
            .flex()
            .justify_center()
            .items_start()
            .pt(px(if brass { 84. } else { 88. }))
            .bg(if brass {
                a(0x000000, 0.55)
            } else {
                a(0x2A1F1A, 0.22)
            })
            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                this.close_palette(cx);
            }))
            .child(card)
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::{fuzzy_score, palette_parse_query, rank_palette_items, PaletteAction, PaletteItem};

    fn item(label: &str, hint: &str, group: &'static str) -> PaletteItem {
        PaletteItem {
            label: label.to_string(),
            hint: hint.to_string(),
            group,
            icon: "check",
            action: PaletteAction::ToggleSkin,
        }
    }

    fn labels(items: &[PaletteItem]) -> Vec<&str> {
        items.iter().map(|item| item.label.as_str()).collect()
    }

    #[test]
    fn empty_query_matches_everything() {
        assert_eq!(fuzzy_score("", "anything"), Some(0));
        assert_eq!(fuzzy_score("   ", "anything"), Some(0));
    }

    #[test]
    fn fuzzy_matches_subsequences_and_word_boundaries() {
        assert!(fuzzy_score("nt", "New task").is_some());
        assert!(fuzzy_score("nwtsk", "New task").is_some());
        assert!(fuzzy_score("zzz", "New task").is_none());
        let word_start = fuzzy_score("task", "New task").unwrap();
        let middle = fuzzy_score("ew", "New task").unwrap();
        assert!(word_start >= middle);
    }

    #[test]
    fn multi_word_queries_require_every_word() {
        assert!(
            fuzzy_score("go board", "Go to Board Open the board page Navigate").is_some()
        );
        assert!(fuzzy_score("go board missing", "Go to Board").is_none());
    }

    #[test]
    fn fuzzy_search_is_case_insensitive() {
        assert_eq!(fuzzy_score("NEW", "new task"), fuzzy_score("new", "New Task"));
        assert!(fuzzy_score("WALK", "Walk Habit").is_some());
    }

    #[test]
    fn command_prefix_is_parsed_and_trimmed() {
        assert_eq!(palette_parse_query(""), (false, ""));
        assert_eq!(palette_parse_query("  board  "), (false, "board"));
        assert_eq!(palette_parse_query("> new task "), (true, "new task"));
        assert_eq!(palette_parse_query("  >   "), (true, ""));
        assert_eq!(palette_parse_query(">"), (true, ""));
    }

    #[test]
    fn empty_query_lists_commands_in_original_order() {
        let commands = vec![
            item("Go to Overview", "Open the Overview page", "Navigate"),
            item("New task", "Open the task editor", "Create"),
        ];
        let entities = vec![item("Walk", "Habit", "Habits")];
        let results = rank_palette_items(commands, entities, "   ");
        assert_eq!(labels(&results), vec!["Go to Overview", "New task"]);
    }

    #[test]
    fn entities_are_hidden_before_a_command_prefix() {
        let commands = vec![item("New task", "Open the task editor", "Create")];
        let entities = vec![
            item("Task titles must also support markdown", "Task", "Tasks"),
            item("Walk", "Habit", "Habits"),
        ];
        let all = rank_palette_items(commands.clone(), entities.clone(), "task");
        assert_eq!(labels(&all), vec!["New task", "Task titles must also support markdown"]);
        let commands_only = rank_palette_items(commands, entities, ">task");
        assert_eq!(labels(&commands_only), vec!["New task"]);
    }

    #[test]
    fn command_prefix_with_no_needle_shows_commands_only() {
        let commands = vec![item("Go to Board", "Open the Board page", "Navigate")];
        let entities = vec![item("Board game night", "Task", "Tasks")];
        let results = rank_palette_items(commands, entities, ">");
        assert_eq!(labels(&results), vec!["Go to Board"]);
    }

    #[test]
    fn label_matches_rank_above_hint_only_matches() {
        let commands = vec![item("Go to Tasks", "Open the Tasks page", "Navigate")];
        let entities = vec![
            item("Buy milk", "Task · To do · Inbox", "Tasks"),
            item("Tasks", "Project", "Structure"),
        ];
        let results = rank_palette_items(commands, entities, "tasks");
        assert_eq!(labels(&results)[0], "Tasks");
        assert!(labels(&results).contains(&"Go to Tasks"));
    }

    #[test]
    fn entity_hint_and_group_are_searchable() {
        let entities = vec![
            item("Evening wind-down", "Habit · quantity · no note", "Habits"),
            item("Untitled note", "Task · Inbox · urgent", "Tasks"),
        ];
        let by_hint = rank_palette_items(Vec::new(), entities.clone(), "quantity");
        assert_eq!(labels(&by_hint), vec!["Evening wind-down"]);
        let by_group = rank_palette_items(Vec::new(), entities, "habits");
        assert_eq!(labels(&by_group), vec!["Evening wind-down"]);
    }

    #[test]
    fn results_are_capped_to_sixty() {
        let entities: Vec<_> = (0..200)
            .map(|index| item(&format!("Task number {index}"), "Task", "Tasks"))
            .collect();
        let results = rank_palette_items(Vec::new(), entities, "task");
        assert_eq!(results.len(), 60);
    }

    #[test]
    fn unmatched_queries_return_nothing() {
        let commands = vec![item("New task", "Open the task editor", "Create")];
        let entities = vec![item("Walk", "Habit", "Habits")];
        assert!(rank_palette_items(commands, entities, "zzzzzz").is_empty());
    }
}
