//! Entity mentions: copyable `@kind-id` handles, inline pills in Markdown,
//! and navigation from a mention to the thing it names.

use crate::icons;
use crate::state::*;
use crate::theme::{a, c};
use gpui_kit::prelude::*;
use gpui_kit::*;

#[derive(Clone, Debug)]
pub(crate) struct MentionInfo {
    pub kind: &'static str,
    pub id: i64,
    pub handle: String,
    pub label: String,
    pub icon: &'static str,
}

fn truncate_chars(text: &str, max: usize) -> String {
    let cleaned: String = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut out = String::new();
    for (idx, ch) in cleaned.chars().enumerate() {
        if idx >= max {
            out.push('…');
            break;
        }
        out.push(ch);
    }
    out
}

impl Lattice {
    /// Resolve a token like `task-44` (without the leading `@`) into a live
    /// entity in the current account. Aliases such as `t-44` or `habit-3` work.
    pub(crate) fn resolve_mention_token(&self, token: &str) -> Option<MentionInfo> {
        let (kind_raw, id_raw) = token.rsplit_once('-')?;
        let id: i64 = id_raw.parse().ok()?;
        if id <= 0 {
            return None;
        }
        let kind = match kind_raw.to_ascii_lowercase().as_str() {
            "task" | "t" | "todo" => "task",
            "habit" | "h" => "habit",
            "journey" | "j" => "journey",
            "journey-entry" | "je" | "entry" => "journey-entry",
            "reading" | "reading-list" | "list" | "r" => "reading",
            "reading-item" | "ri" | "book" | "item" => "reading-item",
            "mood" | "m" => "mood",
            "category" | "cat" | "c" => "category",
            "project" | "proj" | "p" => "project",
            "profile" => "profile",
            "workspace" | "ws" | "w" => "workspace",
            _ => return None,
        };
        let raw_label = match kind {
            "task" => {
                let title = &self.tasks.iter().find(|t| t.id == id)?.title;
                crate::views::markdown::strip_markdown_inline(title)
            }
            "habit" => self.habits.iter().find(|h| h.id == id)?.name.clone(),
            "journey" => self.journeys.iter().find(|j| j.id == id)?.name.clone(),
            "journey-entry" => {
                self.journey_entries.iter().find(|e| e.id == id)?.title.clone()
            }
            "reading" => self.reading_lists.iter().find(|l| l.id == id)?.name.clone(),
            "reading-item" => self.reading_items.iter().find(|i| i.id == id)?.title.clone(),
            "mood" => {
                let mood = self.moods.iter().find(|m| m.id == id)?;
                if mood.note.trim().is_empty() {
                    format!("{} · {}", mood.emoji, mood.key)
                } else {
                    format!("{} · {}", mood.emoji, truncate_chars(&mood.note, 30))
                }
            }
            "category" => self.categories.iter().find(|c| c.id == id)?.name.clone(),
            "project" => self.projects.iter().find(|p| p.id == id)?.name.clone(),
            "profile" => self.profiles.iter().find(|p| p.id == id)?.name.clone(),
            "workspace" => self.workspaces.iter().find(|w| w.id == id)?.name.clone(),
            _ => return None,
        };
        let icon = match kind {
            "task" => "check",
            "habit" => "trend",
            "journey" => "compass",
            "journey-entry" => "flag",
            "reading" | "reading-item" => "book",
            "mood" => "smile",
            "category" => "flower",
            "project" => "folder",
            "profile" | "workspace" => "layers",
            _ => "at",
        };
        Some(MentionInfo {
            kind,
            id,
            handle: format!("@{kind}-{id}"),
            label: truncate_chars(&raw_label, 44),
            icon,
        })
    }

    pub(crate) fn resolve_mention(&self, handle: &str) -> Option<MentionInfo> {
        let token = handle.trim().trim_start_matches('@');
        self.resolve_mention_token(token)
    }

    pub(crate) fn copy_mention_handle(&mut self, handle: &str, cx: &mut Context<Self>) {
        cx.write_to_clipboard(ClipboardItem::new_string(handle.to_string()));
        self.flash(format!("Copied {handle}"), cx);
        cx.notify();
    }

    /// Small copyable `@kind-id` chip placed next to an entity.
    pub(crate) fn mention_copy_button(
        &mut self,
        kind: &'static str,
        id: i64,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        let handle = format!("@{kind}-{id}");
        let handle_for_click = handle.clone();
        div()
            .id(SharedString::from(format!("mention-copy-{kind}-{id}")))
            .flex()
            .items_center()
            .gap(px(4.))
            .px(px(6.))
            .py(px(3.))
            .rounded(px(if brass { 1. } else { 999. }))
            .border_1()
            .border_color(a(pal.accent, 0.34))
            .bg(a(pal.accent, if brass { 0.10 } else { 0.07 }))
            .cursor_pointer()
            .hover(move |s| s.bg(a(pal.accent, 0.18)).border_color(a(pal.accent, 0.7)))
            .child(icons::icon("copy", 9.0, c(pal.accent)))
            .child(self.mono(
                handle,
                if brass { 7.2 } else { 8.0 },
                c(pal.accent),
            ))
            .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                cx.stop_propagation();
                this.copy_mention_handle(&handle_for_click, cx);
            }))
            .into_any_element()
    }

    /// Inline clickable mention pill rendered in Markdown.
    pub(crate) fn mention_pill(
        &mut self,
        info: &MentionInfo,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        let kind = info.kind;
        let id = info.id;
        let mut pill = div()
            .id(SharedString::from(format!("mention-pill-{kind}-{id}")))
            .flex()
            .items_center()
            .gap(px(4.))
            .min_w(px(0.))
            .max_w_full()
            .overflow_hidden()
            .px(px(6.))
            .py(px(2.))
            .rounded(px(if brass { 1. } else { 999. }))
            .border_1()
            .border_color(a(pal.accent, 0.42))
            .bg(a(pal.accent, if brass { 0.13 } else { 0.10 }))
            .cursor_pointer()
            .hover(move |s| s.bg(a(pal.accent, 0.20)).border_color(a(pal.accent, 0.8)))
            .child(
                div()
                    .flex()
                    .items_center()
                    .flex_shrink_0()
                    .child(icons::icon(info.icon, 9.0, c(pal.accent))),
            )
            .child(
                self.mono(
                    info.handle.clone(),
                    if brass { 7.2 } else { 8.0 },
                    c(pal.accent),
                )
                .flex_shrink_0(),
            );
        if !info.label.is_empty() {
            pill = pill.child(
                self.t(
                    info.label.clone(),
                    if brass { 10.6 } else { 11.2 },
                    c(pal.accent),
                )
                .min_w(px(0.))
                .max_w(px(190.))
                .overflow_hidden()
                .text_ellipsis(),
            );
        }
        let _ = window;
        pill.on_mouse_down(MouseButton::Left, cx.listener(move |this, _, window, cx| {
            cx.stop_propagation();
            this.open_mention(kind, id, window, cx);
        }))
        .into_any_element()
    }

    pub(crate) fn open_mention(
        &mut self,
        kind: &str,
        id: i64,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match kind {
            "task" => {
                if self.tasks.iter().any(|t| t.id == id) {
                    self.go(Page::Tasks, cx);
                    self.picker = None;
                    self.expanded_tasks.insert(id);
                    self.open_editor(id, window, cx);
                }
            }
            "habit" => {
                if self.habits.iter().any(|h| h.id == id) {
                    self.go(Page::Habits, cx);
                    self.open_habit_editor(id, window, cx);
                }
            }
            "journey" => {
                if self.journeys.iter().any(|j| j.id == id) {
                    self.go(Page::Journeys, cx);
                    self.select_journey(id, cx);
                }
            }
            "journey-entry" => {
                if let Some(entry) = self.journey_entries.iter().find(|e| e.id == id).cloned() {
                    self.go(Page::Journeys, cx);
                    self.select_journey(entry.journey_id, cx);
                }
            }
            "reading" => {
                if self.reading_lists.iter().any(|l| l.id == id) {
                    self.go(Page::Reading, cx);
                    self.select_reading_list(id, cx);
                }
            }
            "reading-item" => {
                if let Some(item) = self.reading_items.iter().find(|i| i.id == id).cloned() {
                    self.go(Page::Reading, cx);
                    if let Some(list) = item.list_id {
                        self.select_reading_list(list, cx);
                    }
                }
            }
            "mood" => {
                if let Some(mood) = self.moods.iter().find(|m| m.id == id).cloned() {
                    self.go(Page::Mood, cx);
                    self.open_mood_editor(Some(mood), window, cx);
                }
            }
            "category" => {
                if self.categories.iter().any(|c| c.id == id) {
                    self.go(Page::Categories, cx);
                }
            }
            "project" | "profile" | "workspace" => {
                self.go(Page::Structure, cx);
            }
            _ => {}
        }
        cx.notify();
    }
}
