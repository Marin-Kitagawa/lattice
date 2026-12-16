//! Quick Capture (`Ctrl+Shift+Space`): one box that turns a typed line into a
//! task, with inline `#tag`, `!pN` and `@project` grammar.

use crate::icons;
use crate::model::*;
use crate::state::*;
use crate::text_input::{TextCallbacks, TextField};
use crate::theme::{a, c};
use gpui_kit::prelude::*;
use gpui_kit::*;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct QuickCapture {
    pub title: String,
    pub tags: Vec<String>,
    pub priority: TaskPriority,
    pub project_ids: Vec<i64>,
    pub due_date: String,
    pub start_date: String,
}

/// Parse one capture line. Every token is optional except a non-empty title.
///
/// - `#tag` adds a lower-cased tag (duplicates collapse).
/// - `!p0` … `!p5` sets the task priority; unknown `!codes` stay in the title.
/// - `@project` files the task under a project whose name matches the handle
///   (`@deep-work`, `@deep_work` and `@Deep Work` all match "Deep Work").
///   An `@word` that matches no project stays in the title.
pub(crate) fn parse_quick_capture(raw: &str, projects: &[Project]) -> Option<QuickCapture> {
    let mut words: Vec<&str> = Vec::new();
    let mut tags: Vec<String> = Vec::new();
    let mut project_ids: Vec<i64> = Vec::new();
    let mut priority = TaskPriority::Unset;
    let mut due_date = String::new();
    let mut start_date = String::new();
    let today = chrono::Local::now().date_naive();
    for word in raw.split_whitespace() {
        if let Some(value) = word.strip_prefix("due:") {
            if let Some(date) = crate::views::planning::resolve_date_token(value, today) {
                due_date = date;
            } else {
                words.push(word);
            }
        } else if let Some(value) = word.strip_prefix("start:") {
            if let Some(date) = crate::views::planning::resolve_date_token(value, today) {
                start_date = date;
            } else {
                words.push(word);
            }
        } else if let Some(tag) = word.strip_prefix('#') {
            let tag = tag.trim().to_lowercase();
            if !tag.is_empty() && !tags.contains(&tag) {
                tags.push(tag);
            }
        } else if let Some(code) = word.strip_prefix('!') {
            match code.to_lowercase().as_str() {
                "p0" => priority = TaskPriority::Critical,
                "p1" => priority = TaskPriority::High,
                "p2" => priority = TaskPriority::Medium,
                "p3" => priority = TaskPriority::Low,
                "p4" => priority = TaskPriority::Someday,
                "p5" => priority = TaskPriority::Unset,
                _ => words.push(word),
            }
        } else if let Some(handle) = word.strip_prefix('@') {
            let wanted = handle.replace(['_', '-'], " ").to_lowercase();
            let compact_wanted = wanted.replace(' ', "");
            let matched = projects.iter().find(|project| {
                let name = project.name.to_lowercase();
                name == wanted || name.replace(' ', "") == compact_wanted
            });
            if let Some(project) = matched {
                if !project_ids.contains(&project.id) {
                    project_ids.push(project.id);
                }
            } else {
                words.push(word);
            }
        } else {
            words.push(word);
        }
    }
    let title = words.join(" ").trim().to_string();
    if title.is_empty() {
        return None;
    }
    Some(QuickCapture {
        title,
        tags,
        priority,
        project_ids,
        due_date,
        start_date,
    })
}

impl Lattice {
    pub(crate) fn quick_capture_overlay(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        let draft = self.quick_capture_query.clone();
        let focus = self.quick_capture_focus.clone();
        let focused = focus.is_focused(window);
        let preview = parse_quick_capture(&draft, &self.projects);
        let preview_projects: Vec<String> = preview
            .as_ref()
            .map(|parsed| {
                parsed
                    .project_ids
                    .iter()
                    .filter_map(|id| self.projects.iter().find(|p| p.id == *id))
                    .map(|p| p.name.clone())
                    .collect()
            })
            .unwrap_or_default();

        let input = TextField::new(
            "quick-capture.field",
            draft.clone(),
            "Capture a task — #tag !p1 @project",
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
                this.quick_capture_query = text;
            })
            .on_enter(|this, _, cx| this.quick_capture_submit(cx))
            .on_escape(|this, _, cx| this.close_quick_capture(cx)),
            cx,
        );

        let input_box = div()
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
                "pencil",
                14.0,
                if focused {
                    c(pal.accent)
                } else {
                    c(pal.text_3)
                },
            ))
            .child(div().flex_1().min_w(px(0.)).child(field));

        let mut preview_row = div().flex().items_center().flex_wrap().gap(px(6.)).min_h(px(24.));
        if let Some(parsed) = &preview {
            let chip = |text: String,
                        fg: Hsla,
                        bg: Hsla,
                        border: Hsla,
                        this: &Self,
                        brass: bool| {
                div()
                    .flex()
                    .items_center()
                    .px(px(7.))
                    .py(px(2.))
                    .rounded(px(if brass { 1. } else { 5. }))
                    .border_1()
                    .border_color(border)
                    .bg(bg)
                    .font_family(this.mono_font())
                    .text_size(px(if brass { 8.4 } else { 9.0 }))
                    .text_color(fg)
                    .child(text)
            };
            preview_row = preview_row.child(chip(
                format!("TITLE · {}", parsed.title),
                c(pal.text),
                a(pal.line, 0.25),
                a(pal.line_2, 0.8),
                self,
                brass,
            ));
            for tag in &parsed.tags {
                preview_row = preview_row.child(chip(
                    format!("#{tag}"),
                    c(pal.accent),
                    a(pal.accent, 0.09),
                    a(pal.accent, 0.35),
                    self,
                    brass,
                ));
            }
            if parsed.priority != TaskPriority::Unset {
                preview_row = preview_row.child(chip(
                    parsed.priority.label().to_uppercase(),
                    c(pal.text_2),
                    a(pal.text, 0.04),
                    a(pal.line_2, 0.8),
                    self,
                    brass,
                ));
            }
            for name in &preview_projects {
                preview_row = preview_row.child(chip(
                    format!("@{name}"),
                    c(pal.blue),
                    a(pal.blue, 0.09),
                    a(pal.blue, 0.35),
                    self,
                    brass,
                ));
            }
            if !parsed.due_date.is_empty() {
                preview_row = preview_row.child(chip(
                    format!("DUE {}", parsed.due_date),
                    c(pal.plum),
                    a(pal.plum, 0.09),
                    a(pal.plum, 0.35),
                    self,
                    brass,
                ));
            }
            if !parsed.start_date.is_empty() {
                preview_row = preview_row.child(chip(
                    format!("START {}", parsed.start_date),
                    c(pal.teal),
                    a(pal.teal, 0.09),
                    a(pal.teal, 0.35),
                    self,
                    brass,
                ));
            }
            if parsed.tags.is_empty()
                && parsed.priority == TaskPriority::Unset
                && parsed.project_ids.is_empty()
                && parsed.due_date.is_empty()
                && parsed.start_date.is_empty()
            {
                preview_row = preview_row.child(self.mono(
                    "FILES TO INBOX",
                    if brass { 6.0 } else { 6.9 },
                    c(pal.text_3),
                ));
            }
        } else {
            preview_row = preview_row.child(self.mono(
                if draft.trim().is_empty() {
                    "TITLE · #TAG · !P0–!P5 · @PROJECT"
                } else {
                    "KEEP TYPING — A TITLE IS REQUIRED"
                },
                if brass { 6.1 } else { 7.0 },
                c(pal.text_3),
            ));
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
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(7.))
                            .child(icons::icon("pencil", 12.0, c(pal.accent)))
                            .child(self.mono(
                                "QUICK CAPTURE",
                                if brass { 6.6 } else { 7.4 },
                                c(pal.accent),
                            )),
                    )
                    .child(self.mono(
                        "TASK · INBOX BY DEFAULT",
                        if brass { 6.0 } else { 6.8 },
                        c(pal.text_3),
                    )),
            )
            .child(input_box)
            .child(preview_row)
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .pt(px(4.))
                    .border_t_1()
                    .border_color(a(pal.line, 0.7))
                    .child(self.mono(
                        "ENTER CAPTURE · ESC CLOSE · CLICK OUTSIDE TO DISMISS",
                        if brass { 5.8 } else { 6.5 },
                        c(pal.text_3),
                    ))
                    .child(self.mono(
                        "CTRL+SHIFT+SPACE",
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
            .pt(px(if brass { 96. } else { 104. }))
            .bg(if brass {
                a(0x000000, 0.55)
            } else {
                a(0x2A1F1A, 0.22)
            })
            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                this.close_quick_capture(cx);
            }))
            .child(card)
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::{parse_quick_capture, QuickCapture};
    use crate::model::{Project, TaskPriority};

    fn projects() -> Vec<Project> {
        vec![
            Project {
                id: 7,
                name: "Deep Work".to_string(),
                tone: "plum".to_string(),
                workspace_ids: vec![1],
                is_default: false,
            },
            Project {
                id: 9,
                name: "Inbox".to_string(),
                tone: "accent".to_string(),
                workspace_ids: vec![1],
                is_default: true,
            },
        ]
    }

    fn parsed(raw: &str) -> QuickCapture {
        parse_quick_capture(raw, &projects()).expect("capture should parse")
    }

    #[test]
    fn plain_line_becomes_a_title() {
        let got = parsed("  Buy  oat milk  ");
        assert_eq!(got.title, "Buy oat milk");
        assert!(got.tags.is_empty());
        assert_eq!(got.priority, TaskPriority::Unset);
        assert!(got.project_ids.is_empty());
    }

    #[test]
    fn tags_priorities_and_projects_are_stripped_from_the_title() {
        let got = parsed("Write chapter #essay #deep !p1 @deep-work");
        assert_eq!(got.title, "Write chapter");
        assert_eq!(got.tags, vec!["essay".to_string(), "deep".to_string()]);
        assert_eq!(got.priority, TaskPriority::High);
        assert_eq!(got.project_ids, vec![7]);
    }

    #[test]
    fn tags_are_lowercased_and_deduplicated() {
        let got = parsed("Sketch #Art #art #ART");
        assert_eq!(got.title, "Sketch");
        assert_eq!(got.tags, vec!["art".to_string()]);
    }

    #[test]
    fn every_priority_code_maps_to_its_priority() {
        for (code, expected) in [
            ("!p0", TaskPriority::Critical),
            ("!p1", TaskPriority::High),
            ("!p2", TaskPriority::Medium),
            ("!p3", TaskPriority::Low),
            ("!p4", TaskPriority::Someday),
            ("!p5", TaskPriority::Unset),
            ("!P2", TaskPriority::Medium),
        ] {
            let got = parsed(&format!("Plan {code}"));
            assert_eq!(got.priority, expected, "code {code}");
            assert_eq!(got.title, "Plan");
        }
    }

    #[test]
    fn later_priority_codes_win() {
        let got = parsed("Ship !p0 !p4");
        assert_eq!(got.priority, TaskPriority::Someday);
        assert_eq!(got.title, "Ship");
    }

    #[test]
    fn project_handles_accept_spaces_dashes_and_underscores() {
        for handle in ["@deep-work", "@deep_work", "@deepwork", "@DEEP-WORK"] {
            let got = parsed(&format!("Outline {handle}"));
            assert_eq!(got.project_ids, vec![7], "handle {handle}");
            assert_eq!(got.title, "Outline");
        }
        let inbox = parsed("File @inbox");
        assert_eq!(inbox.project_ids, vec![9]);
        assert_eq!(inbox.title, "File");
    }

    #[test]
    fn unknown_project_and_priority_tokens_stay_in_the_title() {
        let got = parsed("Ask @alex about !p9 and #tag");
        assert_eq!(got.title, "Ask @alex about !p9 and");
        assert_eq!(got.tags, vec!["tag".to_string()]);
        assert_eq!(got.priority, TaskPriority::Unset);
        assert!(got.project_ids.is_empty());
    }

    #[test]
    fn multiple_distinct_projects_are_kept_and_duplicates_collapse() {
        let got = parsed("File @deep-work @inbox @Deep_Work");
        assert_eq!(got.project_ids, vec![7, 9]);
        assert_eq!(got.title, "File");
    }

    #[test]
    fn a_line_with_only_tokens_has_no_title() {
        assert!(parse_quick_capture("   #tag !p1 @inbox   ", &projects()).is_none());
        assert!(parse_quick_capture("", &projects()).is_none());
        assert!(parse_quick_capture("!p0", &projects()).is_none());
    }

    #[test]
    fn due_and_start_tokens_are_parsed_and_removed_from_the_title() {
        let got = parsed("Submit report due:tomorrow start:today #work");
        assert_eq!(got.title, "Submit report");
        let today = chrono::Local::now().date_naive();
        assert_eq!(got.due_date, (today + chrono::Duration::days(1)).format("%Y-%m-%d").to_string());
        assert_eq!(got.start_date, today.format("%Y-%m-%d").to_string());
        assert_eq!(got.tags, vec!["work".to_string()]);
    }

    #[test]
    fn invalid_date_tokens_stay_in_the_title() {
        let got = parsed("Book flights due:someday start:2026-02-30");
        assert_eq!(got.title, "Book flights due:someday start:2026-02-30");
        assert!(got.due_date.is_empty());
        assert!(got.start_date.is_empty());
    }

    #[test]
    fn punctuation_and_markdown_survive_in_the_title() {
        let got = parsed("Reply to **Sam** — re: `draft` #work");
        assert_eq!(got.title, "Reply to **Sam** — re: `draft`");
        assert_eq!(got.tags, vec!["work".to_string()]);
    }
}
