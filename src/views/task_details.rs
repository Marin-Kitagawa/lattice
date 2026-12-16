//! Inline task details expanded from the chevron on a task or subtask row:
//! the complete facts for the task plus its rendered Markdown notes.

use crate::icons;
use crate::model::*;
use crate::state::*;
use crate::theme::{a, c};
use gpui_kit::prelude::*;
use gpui_kit::*;

impl Lattice {
    pub(crate) fn task_details_panel(
        &mut self,
        task: &TaskItem,
        depth: usize,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        let id = task.id;
        let children = self.child_count(id);
        let tracked = self.time_for_task(id);
        let reminders = self.reminders_for("task", id);
        let category = self.category(task.category_id).cloned();
        let label_size = if brass { 6.4 } else { 7.4 };
        let label_color = c(pal.text_3);

        let open_button = div()
            .flex()
            .items_center()
            .gap(px(5.))
            .px(px(8.))
            .py(px(4.))
            .rounded(px(if brass { 1. } else { 6. }))
            .border_1()
            .border_color(a(pal.accent, 0.35))
            .cursor_pointer()
            .hover(move |s| s.bg(a(pal.accent, 0.10)))
            .child(icons::icon("pencil", 9.0, c(pal.accent)))
            .child(self.mono(
                "OPEN IN EDITOR",
                if brass { 6.4 } else { 7.2 },
                c(pal.accent),
            ))
            .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, window, cx| {
                cx.stop_propagation();
                this.open_editor(id, window, cx)
            }));

        let head = div()
            .flex()
            .items_center()
            .gap(px(8.))
            .w_full()
            .child(self.mono(
                format!("TASK DETAILS · #{id}"),
                if brass { 6.6 } else { 7.6 },
                label_color,
            ))
            .child(self.mention_copy_button("task", id, cx))
            .child(div().flex_1())
            .child(open_button);

        let mut body = div().flex().flex_col().gap(px(12.)).w_full().min_w(px(0.));

        if !task.description.trim().is_empty() {
            body = body.child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(4.))
                    .w_full()
                    .child(self.mono("DESCRIPTION", label_size, label_color))
                    .child(
                        self.t(
                            task.description.clone(),
                            if brass { 12. } else { 12.5 },
                            c(pal.text_2),
                        )
                        .line_height(px(19.)),
                    ),
            );
        }

        // facts wrap into as many rows as the window needs
        let mut facts = div()
            .flex()
            .flex_wrap()
            .gap(px(14.))
            .w_full()
            .min_w(px(0.));

        facts = facts.child(self.td_cell(
            "STATUS",
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .child(self.status_badge(task.status, 20.))
                .child(self.mono(
                    task.status.code(),
                    if brass { 8. } else { 9. },
                    c(pal.text_3),
                ))
                .when(task.status.custom_id().is_some(), |d| {
                    d.child(self.t(
                        task.status.label().to_string(),
                        if brass { 11. } else { 11.5 },
                        c(pal.text),
                    ))
                })
                .into_any_element(),
        ));

        let pc = priority_color(&pal, task.priority);
        let pc_text = if task.priority == TaskPriority::Unset {
            c(pal.text_3)
        } else {
            pc
        };
        facts = facts.child(self.td_cell(
            "PRIORITY",
            div()
                .flex()
                .items_center()
                .gap(px(5.))
                .child(self.mono(
                    task.priority.code(),
                    if brass { 8.5 } else { 9.5 },
                    pc_text,
                ))
                .child(self.t(
                    task.priority.label().to_string(),
                    if brass { 11. } else { 11.5 },
                    if task.priority == TaskPriority::Unset {
                        c(pal.text_3)
                    } else {
                        c(pal.text_2)
                    },
                ))
                .into_any_element(),
        ));

        let category_value = if let Some(cat) = &category {
            self.category_badge(cat)
        } else {
            self.t("None", if brass { 11. } else { 11.5 }, c(pal.text_3))
                .into_any_element()
        };
        facts = facts.child(self.td_cell("CATEGORY", category_value));

        let project_value = if task.project.trim().is_empty() {
            self.t("None", if brass { 11. } else { 11.5 }, c(pal.text_3))
                .into_any_element()
        } else {
            self.t(
                task.project.clone(),
                if brass { 11. } else { 11.5 },
                c(pal.text),
            )
            .into_any_element()
        };
        facts = facts.child(self.td_cell("PROJECTS", project_value));

        let mut tag_row = div().flex().items_center().flex_wrap().gap(px(5.));
        let visible_tags: Vec<&String> = task
            .tags
            .iter()
            .filter(|t| t.as_str() != "shipped")
            .collect();
        if visible_tags.is_empty() {
            tag_row = tag_row.child(self.t(
                "None",
                if brass { 11. } else { 11.5 },
                c(pal.text_3),
            ));
        } else {
            for tag in visible_tags {
                let mut chip = div()
                    .flex()
                    .items_center()
                    .px(px(6.))
                    .py(px(2.))
                    .rounded(px(if brass { 1. } else { 999. }))
                    .bg(a(pal.blue, if brass { 0.10 } else { 0.09 }));
                chip = chip.child(self.mono(
                    format!("#{tag}"),
                    if brass { 7.4 } else { 8.2 },
                    c(pal.blue),
                ));
                tag_row = tag_row.child(chip);
            }
        }
        facts = facts.child(self.td_cell("TAGS", tag_row.into_any_element()));

        let repeat_value = if task.repeat == "none" {
            self.t("Never", if brass { 11. } else { 11.5 }, c(pal.text_3))
                .into_any_element()
        } else {
            div()
                .flex()
                .items_center()
                .gap(px(4.))
                .child(icons::icon("sync", 9.0, c(pal.teal)))
                .child(self.mono(
                    repeat_short(&task.repeat, task.repeat_interval, task.repeat_days),
                    if brass { 7.6 } else { 8.4 },
                    c(pal.teal),
                ))
                .into_any_element()
        };
        facts = facts.child(self.td_cell("REPEAT", repeat_value));

        let tracked_value = self.mono(
            if tracked > 0 {
                fmt_duration(tracked)
            } else {
                "None yet".to_string()
            },
            if brass { 9. } else { 10. },
            if tracked > 0 {
                c(pal.text)
            } else {
                c(pal.text_3)
            },
        );
        facts = facts.child(self.td_cell("TIME TRACKED", tracked_value.into_any_element()));

        if !task.time_label.trim().is_empty() {
            facts = facts.child(self.td_cell(
                "WHEN",
                self.mono(
                    task.time_label.clone(),
                    if brass { 9. } else { 10. },
                    c(pal.text),
                )
                .into_any_element(),
            ));
        }

        let nested_value = if children > 0 {
            self.t(
                format!("{children} nested {}", if children == 1 { "task" } else { "tasks" }),
                if brass { 11. } else { 11.5 },
                c(pal.text),
            )
            .into_any_element()
        } else {
            self.t("None", if brass { 11. } else { 11.5 }, c(pal.text_3))
                .into_any_element()
        };
        facts = facts.child(self.td_cell("SUBTASKS", nested_value));

        facts = facts.child(self.td_cell(
            "CREATED",
            self.mono(
                pretty_stamp(&task.created_at),
                if brass { 8. } else { 9. },
                c(pal.text_2),
            )
            .into_any_element(),
        ));
        facts = facts.child(self.td_cell(
            "UPDATED",
            self.mono(
                pretty_stamp(&task.updated_at),
                if brass { 8. } else { 9. },
                c(pal.text_2),
            )
            .into_any_element(),
        ));
        if let Some(done) = task.done_at.as_ref().filter(|s| !s.trim().is_empty()) {
            facts = facts.child(self.td_cell(
                "COMPLETED",
                self.mono(
                    pretty_stamp(done),
                    if brass { 8. } else { 9. },
                    c(pal.text_2),
                )
                .into_any_element(),
            ));
        }
        body = body.child(facts);

        if !reminders.is_empty() {
            let mut rem_col = div().flex().flex_col().gap(px(5.)).w_full();
            for reminder in &reminders {
                let mut line = div()
                    .flex()
                    .items_center()
                    .gap(px(7.))
                    .child(icons::icon("bell", 9.0, c(pal.accent)))
                    .child(self.mono(
                        reminder.at.clone(),
                        if brass { 8.4 } else { 9.4 },
                        c(pal.text),
                    ));
                if !reminder.note.trim().is_empty() {
                    line = line.child(self.t(
                        reminder.note.clone(),
                        if brass { 11. } else { 11.5 },
                        c(pal.text_2),
                    ));
                }
                rem_col = rem_col.child(line);
            }
            body = body.child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(5.))
                    .w_full()
                    .child(self.mono(
                        format!(
                            "REMINDERS · {}",
                            if reminders.len() == 1 {
                                "1".to_string()
                            } else {
                                reminders.len().to_string()
                            }
                        ),
                        label_size,
                        label_color,
                    ))
                    .child(rem_col),
            );
        }

        let notes_empty = task.note.trim().is_empty();
        let notes_block = div()
            .flex()
            .flex_col()
            .gap(px(7.))
            .w_full()
            .min_w(px(0.))
            .pt(px(2.))
            .border_t_1()
            .border_color(a(pal.line, 0.65))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .pt(px(6.))
                    .child(self.mono("NOTES · MARKDOWN", label_size, label_color))
                    .child(div().flex_1())
                    .child(self.mono(
                        if notes_empty {
                            "EMPTY"
                        } else {
                            "RENDERED PREVIEW"
                        },
                        if brass { 6.2 } else { 7.0 },
                        a(pal.text_3, 0.8),
                    )),
            )
            .child(if notes_empty {
                self.t(
                    "No notes on this task yet.",
                    if brass { 11. } else { 11.5 },
                    c(pal.text_3),
                )
                .into_any_element()
            } else {
                self.markdown_preview(&task.note, window, cx)
            });
        body = body.child(notes_block);

        let panel = div()
            .flex()
            .flex_col()
            .gap(px(12.))
            .w_full()
            .min_w(px(0.))
            .flex_shrink_0()
            .p(px(if brass { 14. } else { 16. }))
            .rounded(px(if brass { 1. } else { 12. }))
            .border_1()
            .border_color(a(pal.line, 0.9))
            .bg(if brass {
                a(0xFFFFFF, 0.02)
            } else {
                c(pal.bg_soft)
            })
            .child(head)
            .child(body);

        div()
            .flex()
            .w_full()
            .min_w(px(0.))
            .flex_shrink_0()
            .pl(px(10. + depth as f32 * 20.))
            .pr(px(8.))
            .pt(px(if brass { 6. } else { 8. }))
            .pb(px(9.))
            .child(panel)
            .into_any_element()
    }

    fn td_cell(&self, label: &'static str, value: AnyElement) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        div()
            .flex()
            .flex_col()
            .gap(px(3.))
            .min_w(px(64.))
            .child(self.mono(
                label,
                if brass { 6.2 } else { 7.0 },
                c(pal.text_3),
            ))
            .child(value)
            .into_any_element()
    }
}

fn pretty_stamp(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return "—".to_string();
    }
    let cleaned = trimmed.replace('T', " ");
    let cleaned = cleaned.split('.').next().unwrap_or(&cleaned);
    let mut parts = cleaned.split_whitespace();
    let date = parts.next().unwrap_or("");
    let time = parts.next().unwrap_or("");
    if !date.is_empty() && !time.is_empty() {
        let short: String = time.chars().take(5).collect();
        format!("{date} · {short}")
    } else if !date.is_empty() {
        date.to_string()
    } else {
        cleaned.to_string()
    }
}
