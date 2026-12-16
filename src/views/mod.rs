//! Everything that draws inside the main column.

pub(crate) mod automations;
pub(crate) mod auth;
pub(crate) mod avatar_crop;
pub(crate) mod about;
pub(crate) mod board;
pub(crate) mod categories;
pub(crate) mod column;
pub(crate) mod editor;
pub(crate) mod export;
pub(crate) mod habit_date_picker;
pub(crate) mod habit_edit;
pub(crate) mod habits;
pub(crate) mod heatmap;
pub(crate) mod insights;
pub(crate) mod journeys;
pub(crate) mod markdown;
pub(crate) mod mentions;
pub(crate) mod mood;
pub(crate) mod mood_edit;
pub(crate) mod notifications;
pub(crate) mod overview;
pub(crate) mod palette;
pub(crate) mod png_export;
pub(crate) mod planning;
pub(crate) mod quick_capture;
pub(crate) mod profile;
pub(crate) mod reading;
pub(crate) mod review;
pub(crate) mod structure;
pub(crate) mod sync;
pub(crate) mod settings;
pub(crate) mod shortcuts;
pub(crate) mod syntax;
pub(crate) mod status_modal;
pub(crate) mod statuses;
pub(crate) mod task_details;
pub(crate) mod tasks;
pub(crate) mod today;
pub(crate) mod trash;
pub(crate) mod wellbeing;

use gpui_kit::prelude::*;
use crate::app::group_color;
use crate::icons;
use crate::model::*;
use crate::state::*;
use crate::text_input::{TextCallbacks, TextField};
use crate::theme::{a, c};
use gpui_kit::*;

impl Lattice {
    // ------------------------------------------------------------- TaskItem rows

    pub(crate) fn attachment_section(
        &mut self,
        kind: &str,
        owner: i64,
        day: Option<&str>,
        _window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        let Some(account) = self.account.as_ref().map(|a| a.id) else {
            return div().into_any_element();
        };
        let day_key = day.unwrap_or("").to_string();
        let rows = self
            .db
            .attachments(account, kind, owner, day.map(|_| day_key.as_str()))
            .unwrap_or_default();
        let count = rows.len();
        let mut list = div().flex().flex_col().gap(px(4.));
        for attachment in rows {
            let path = self.db.attachment_path(&attachment);
            let open = path.clone();
            let id = attachment.id;
            list = list.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(7.))
                    .px(px(8.))
                    .py(px(5.))
                    .rounded(px(if brass { 0. } else { 7. }))
                    .border_1()
                    .border_color(a(pal.line, 0.75))
                    .child(icons::icon("paperclip", 10.0, c(pal.text_3)))
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .overflow_hidden()
                            .text_size(px(10.5))
                            .text_color(c(pal.text))
                            .child(attachment.name.clone()),
                    )
                    .child(self.mono(
                        crate::files::fmt_size(attachment.size),
                        if brass { 6. } else { 7. },
                        c(pal.text_3),
                    ))
                    .child(
                        div()
                            .cursor_pointer()
                            .child(self.mono("OPEN", if brass { 6. } else { 7. }, c(pal.teal)))
                            .on_mouse_down(MouseButton::Left, cx.listener(move |_, _, _, _| {
                                crate::files::open_path(&open)
                            })),
                    )
                    .child(
                        div()
                            .cursor_pointer()
                            .p(px(2.))
                            .child(icons::icon("x", 8.0, c(pal.text_3)))
                            .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                                this.remove_attachment_now(id, cx)
                            })),
                    ),
            );
        }
        if count == 0 {
            list = list.child(self.mono(
                "NO FILES ATTACHED · OPTIONAL",
                if brass { 6. } else { 7. },
                c(pal.text_3),
            ));
        }
        let kind_key = kind.to_string();
        list = list.child(
            div()
                .flex()
                .items_center()
                .gap(px(5.))
                .px(px(6.))
                .py(px(4.))
                .rounded(px(if brass { 0. } else { 6. }))
                .cursor_pointer()
                .hover(move |s| s.bg(a(pal.accent, 0.06)))
                .child(icons::icon("plus", 8.0, c(pal.accent)))
                .child(self.mono(
                    "ADD FILE",
                    if brass { 6.5 } else { 7.5 },
                    c(pal.accent),
                ))
                .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                    this.add_attachment_picked(kind_key.clone(), owner, day_key.clone(), cx)
                })),
        );
        div()
            .flex()
            .flex_col()
            .gap(px(5.))
            .child(self.mono(
                "ATTACHMENTS · OPTIONAL",
                if brass { 6.5 } else { 7.5 },
                c(pal.text_3),
            ))
            .child(list)
            .into_any_element()
    }

    pub(crate) fn task_row(
        &mut self,
        task: &TaskItem,
        depth: usize,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        let id = task.id;
        let done = task.status == Status::Done;
        let canceled = task.status == Status::Canceled;
        let settled = task.status.settled();
        let children = self.child_count(id);
        let open_picker = self.picker == Some(id);
        let expanded = self.expanded_tasks.contains(&id);
        let chevron = div()
            .id(("details", id as usize))
            .flex()
            .items_center()
            .justify_center()
            .w(px(18.))
            .h(px(20.))
            .flex_shrink_0()
            .rounded(px(if brass { 1. } else { 6. }))
            .cursor_pointer()
            .child(icons::icon(
                if expanded { "chevron-down" } else { "chevron-right" },
                11.0,
                if expanded {
                    c(pal.accent)
                } else {
                    c(pal.text_3)
                },
            ))
            .hover(move |s| s.bg(a(pal.accent, 0.10)))
            .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                cx.stop_propagation();
                if !this.expanded_tasks.remove(&id) {
                    this.expanded_tasks.insert(id);
                }
                cx.notify();
            }));

        let title_size = if brass { 12.5 } else { 13.5 };
        let title_color = if settled { c(pal.text_3) } else { c(pal.text) };
        let title_weight = if brass {
            FontWeight::NORMAL
        } else {
            FontWeight::MEDIUM
        };
        let strike_title = done || canceled;
        let has_mentions = self.text_has_mentions(&task.title);
        let rendered_title = if strike_title && has_mentions {
            self.markdown_title_struck(
                &task.title,
                title_size,
                title_color,
                title_weight,
                window,
                cx,
            )
        } else {
            self.markdown_title(
                &task.title,
                title_size,
                title_color,
                title_weight,
                window,
                cx,
            )
        };
        let mut title = div()
            .flex()
            .items_center()
            .max_w(px(if brass { 430. } else { 400. }))
            .min_w(px(0.))
            .cursor_pointer()
            .child(rendered_title)
            .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, window, cx| {
                this.open_editor(id, window, cx)
            }));
        if strike_title && !has_mentions {
            title = title.line_through();
        }

        let mut meta = div().flex().items_center().gap(px(7.));
        if let Some(category) = self.category(task.category_id).cloned() {
            meta = meta.child(self.category_badge(&category));
        }
        if task.repeat != "none" {
            meta = meta.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(3.))
                    .child(icons::icon("sync", 8.5, c(pal.teal)))
                    .child(self.mono(
                        repeat_short(&task.repeat, task.repeat_interval, task.repeat_days),
                        if brass { 6.2 } else { 7.2 },
                        c(pal.teal),
                    )),
            );
        }
        if !task.project.trim().is_empty() {
            meta = meta.child(self.mono(
                task.project.to_uppercase(),
                if brass { 7. } else { 8. },
                c(pal.text_3),
            ));
        }
        for tag in task.tags.iter().filter(|t| t.as_str() != "shipped").take(2) {
            meta = meta.child(
                self.mono(format!("#{tag}"), if brass { 7. } else { 8. }, c(pal.blue))
                    .when(!brass, |d| {
                        d.px(px(6.)).py(px(1.)).bg(a(pal.blue, 0.07)).rounded(px(5.))
                    }),
            );
        }
        if children > 0 {
            meta = meta.child(self.mono(
                format!("{children}"),
                if brass { 7.5 } else { 8.5 },
                c(pal.text_3),
            ));
        }
        if !task.time_label.trim().is_empty() {
            meta = meta.child(self.mono(
                task.time_label.clone(),
                if brass { 8. } else { 9. },
                c(pal.text_3),
            ));
        }
        if let Some((label, tone)) = crate::views::planning::due_badge(
            &task.due_date,
            chrono::Local::now().date_naive(),
        ) {
            use crate::views::planning::DueTone;
            let (fg, bg) = match tone {
                DueTone::Overdue => (c(pal.accent), a(pal.accent, 0.12)),
                DueTone::Today => (c(pal.plum), a(pal.plum, 0.13)),
                DueTone::Soon => (c(pal.teal), a(pal.teal, 0.10)),
                DueTone::Later => (c(pal.text_3), a(pal.text_3, 0.08)),
            };
            let due_chip = div()
                .flex()
                .items_center()
                .gap(px(3.))
                .px(px(if brass { 4. } else { 6. }))
                .py(px(1.))
                .rounded(px(if brass { 0. } else { 5. }))
                .bg(bg)
                .child(icons::icon("calendar", 8.5, fg))
                .child(self.mono(
                    label.to_uppercase(),
                    if brass { 6.4 } else { 7.2 },
                    fg,
                ));
            meta = meta.child(due_chip);
        }
        let open_blockers = self.open_blocker_count(task);
        if open_blockers > 0 {
            meta = meta.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(3.))
                    .child(icons::icon("ban", 8.0, c(pal.plum)))
                    .child(self.mono(
                        format!(
                            "BLOCKED · {open_blockers}"
                        ),
                        if brass { 6.4 } else { 7.2 },
                        c(pal.plum),
                    )),
            );
        }
        if crate::views::planning::is_snoozed(
            &task.snooze_until,
            chrono::Local::now().date_naive(),
        ) {
            meta = meta.child(self.mono(
                "SNOOZED",
                if brass { 6.4 } else { 7.2 },
                c(pal.text_3),
            ));
        }

        let pc = priority_color(&pal, task.priority);
        let priority_chip = div()
            .id(("prio", id as usize))
            .flex()
            .items_center()
            .justify_center()
            .w(px(24.))
            .h(px(18.))
            .rounded(px(if brass { 1. } else { 6. }))
            .border_1()
            .border_color(if task.priority == TaskPriority::Unset {
                a(pal.line, 0.9)
            } else {
                a(pal.text, 0.0)
            })
            .bg(if task.priority == TaskPriority::Unset {
                a(pal.text_3, 0.06)
            } else if brass {
                pc.opacity(0.14)
            } else {
                pc.opacity(0.16)
            })
            .cursor_pointer()
            .child(self.mono(
                task.priority.code(),
                if brass { 7. } else { 7.5 },
                if task.priority == TaskPriority::Unset {
                    c(pal.text_3)
                } else if brass {
                    pc
                } else {
                    Hsla {
                        l: (pc.l * 0.74).clamp(0.0, 1.0),
                        ..pc
                    }
                },
            ));

        let controls = div()
            .flex()
            .items_center()
            .gap(px(4.))
            .child(
                div()
                    .id(("pin", id as usize))
                    .flex()
                    .items_center()
                    .justify_center()
                    .w(px(22.))
                    .h(px(22.))
                    .rounded(px(if brass { 1. } else { 8. }))
                    .cursor_pointer()
                    .child(icons::icon(
                        "pin",
                        10.0,
                        if task.pinned {
                            c(pal.accent)
                        } else {
                            c(pal.text_3)
                        },
                    ))
                    .hover(move |s| s.bg(a(pal.accent, 0.08)))
                    .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                        this.toggle_task_pin(id, cx)
                    })),
            )
            .child(self.task_time_chip(id, cx))
            .child(priority_chip.on_mouse_down(MouseButton::Left, cx.listener(
                move |this, _, _, cx| this.cycle_priority(id, cx),
            )))
            .child(
                div()
                    .id(("edit", id as usize))
                    .flex()
                    .items_center()
                    .justify_center()
                    .w(px(22.))
                    .h(px(22.))
                    .rounded(px(if brass { 1. } else { 8. }))
                    .cursor_pointer()
                    .child(icons::icon("pencil", 11.0, c(pal.text_3)))
                    .hover(move |s| s.bg(a(pal.accent, 0.08)))
                    .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, window, cx| {
                        this.open_editor(id, window, cx)
                    })),
            )
            .child(
                div()
                    .id(("nest", id as usize))
                    .flex()
                    .items_center()
                    .justify_center()
                    .w(px(22.))
                    .h(px(22.))
                    .rounded(px(if brass { 1. } else { 8. }))
                    .cursor_pointer()
                    .child(icons::icon("plus", 11.0, c(pal.text_3)))
                    .hover(move |s| s.bg(a(pal.accent, 0.08)))
                    .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, window, cx| {
                        this.begin_nest(id, window, cx)
                    })),
            )
            .child(
                div()
                    .id(("del", id as usize))
                    .flex()
                    .items_center()
                    .justify_center()
                    .w(px(22.))
                    .h(px(22.))
                    .rounded(px(if brass { 1. } else { 8. }))
                    .cursor_pointer()
                    .child(icons::icon("trash", 11.0, c(pal.text_3)))
                    .hover(move |s| s.bg(a(pal.plum, 0.10)))
                    .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| this.remove_task(id, cx))),
            );

        let badge = div()
            .id(("badge", id as usize))
            .flex_shrink_0()
            .cursor_pointer()
            .child(self.status_badge(task.status, if brass { 20. } else { 21. }))
            .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                this.picker = if this.picker == Some(id) { None } else { Some(id) };
                cx.notify();
            }));

        let mut row = div()
            .id(("task", id as usize))
            .flex()
            .items_center()
            .gap(px(if brass { 11. } else { 10. }))
            .py(px(if brass { 8. } else { 8. }))
            .px(px(if brass { 8. } else { 10. }))
            .pl(px(8. + depth as f32 * 20.))
            .rounded(px(if brass { 1. } else { 12. }))
            .child(chevron);
        if self.bulk_mode {
            let picked = self.bulk_selected.contains(&id);
            row = row.child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .w(px(18.))
                    .h(px(18.))
                    .flex_shrink_0()
                    .rounded(px(if brass { 0. } else { 5. }))
                    .border_1()
                    .border_color(if picked { c(pal.accent) } else { c(pal.line_2) })
                    .bg(if picked { c(pal.accent) } else { a(0x000000, 0.0) })
                    .cursor_pointer()
                    .child(if picked {
                        icons::icon("check", 10.0, c(pal.on_accent))
                    } else {
                        icons::icon("check", 9.0, a(pal.text_3, 0.0))
                    })
                    .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                        cx.stop_propagation();
                        this.toggle_bulk_selected(id, cx)
                    })),
            );
        }
        row = row.child(badge).child(title);

        row = row.child(meta).child(div().flex_1()).child(controls);

        if open_picker {
            row = row.bg(if brass {
                a(pal.accent, 0.06)
            } else {
                c(pal.accent_bg)
            });
        } else {
            row = row.hover(move |s| {
                s.bg(if brass {
                    a(0xFFFFFF, 0.018)
                } else {
                    a(0xFFFFFF, 0.5)
                })
            });
        }

        let mut stack = div().flex().flex_col();
        stack = stack.child(row);
        if expanded {
            stack = stack.child(self.task_details_panel(task, depth, window, cx));
        }
        if let Some(target) = self.time_edit {
            if target.task == Some(id) {
                stack = stack.child(
                    div()
                        .pl(px(8. + depth as f32 * 20.))
                        .pr(px(8.))
                        .pb(px(5.))
                        .child(self.time_drawer(target, window, cx)),
                );
            }
        }
        stack.into_any_element()
    }

    pub(crate) fn task_tree(
        &mut self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let rows = self.tree_rows();
        let pal = self.pal();
        if rows.is_empty() {
            let narrowed = !self.tag_filter.is_empty()
                || self.priority_filter.is_some()
                || self.project_filter.is_some()
                || !self.search.trim().is_empty();
            return div()
                .py(px(26.))
                .flex()
                .flex_col()
                .items_center()
                .gap(px(5.))
                .child(self.t(
                    if narrowed {
                        "No tasks match these facets."
                    } else {
                        "Nothing here yet."
                    },
                    13.0,
                    c(pal.text_2),
                ))
                .child(self.mono(
                    if narrowed {
                        "clear a facet to widen the view"
                    } else {
                        "add a task below · nesting is endless"
                    },
                    8.0,
                    c(pal.text_3),
                ))
                .into_any_element();
        }
        let mut list = div().flex().flex_col();
        for (task, depth) in rows {
            let id = task.id;
            list = list.child(self.task_row(&task, depth, window, cx));
            if self.picker == Some(id) {
                list = list.child(self.status_chooser(id, depth, cx));
            }
        }
        list.into_any_element()
    }

    /// The inline 22-status chooser that opens under a row.
    fn status_chooser(&mut self, id: i64, depth: usize, cx: &mut Context<Self>) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        let current = self
            .tasks
            .iter()
            .find(|t| t.id == id)
            .map(|t| t.status)
            .unwrap_or(Status::Todo);

        let cell_w = if brass { 108. } else { 112. };
        let mut grid = div()
            .flex()
            .flex_wrap()
            .gap(px(if brass { 3. } else { 4. }))
            .w_full()
            .min_w(px(0.));
        for status in Status::all_with_custom() {
            let active = status == current;
            let mut cell = div()
                .id(format!("choose-{}-{}", id, status.key()))
                .flex()
                .items_center()
                .gap(px(6.))
                .w(px(cell_w))
                .h(px(if brass { 22. } else { 24. }))
                .flex_shrink_0()
                .px(px(4.))
                .rounded(px(if brass { 0. } else { 7. }))
                .cursor_pointer()
                .child(self.status_badge(status, if brass { 14. } else { 15. }))
                .child(self.mono(
                    status.code(),
                    if brass { 7. } else { 8. },
                    if active { c(pal.text) } else { c(pal.text_3) },
                ))
                .child(
                    div().flex_1().min_w(px(0.)).child(
                        self.t(
                            status.label(),
                            if brass { 9. } else { 9.5 },
                            if active { c(pal.text) } else { c(pal.text_2) },
                        )
                        .text_ellipsis(),
                    ),
                );
            if active {
                cell = cell.bg(if brass {
                    a(pal.accent, 0.10)
                } else {
                    c(pal.accent_bg)
                });
            } else {
                cell = cell.hover(move |s| {
                    s.bg(if brass {
                        a(pal.accent, 0.05)
                    } else {
                        a(0xFFFFFF, 0.7)
                    })
                });
            }
            grid = grid.child(cell.on_mouse_down(MouseButton::Left, cx.listener(
                move |this, _, _, cx| {
                    this.set_status(id, status, cx);
                },
            )));
        }

        div()
            .flex()
            .flex_col()
            .min_w(px(0.))
            .mx(px(8. + depth as f32 * 20.))
            .mt(px(if brass { 6. } else { 8. }))
            .mb(px(6.))
            .p(px(if brass { 8. } else { 10. }))
            .rounded(px(if brass { 1. } else { 14. }))
            .border_1()
            .border_color(if brass {
                c(pal.accent_dim)
            } else {
                c(pal.line_2)
            })
            .bg(if brass {
                a(pal.surface, 0.55)
            } else {
                c(pal.surface_2)
            })
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .mb(px(6.))
                    .child(self.mono(
                        format!("SET STATUS · {}", current.label().to_uppercase()),
                        if brass { 7. } else { 8. },
                        c(pal.text_3),
                    ))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .p(px(2.))
                            .rounded(px(if brass { 1. } else { 5. }))
                            .cursor_pointer()
                            .child(icons::icon("x", 11.0, c(pal.text_3)))
                            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                                this.picker = None;
                                cx.notify();
                            })),
                    ),
            )
            .child(grid)
            .into_any_element()
    }

    // --------------------------------------------------------------- composer

    pub(crate) fn composer(&mut self, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        let focused = self.composer_focus.is_focused(window);
        let accent = c(pal.accent);
        let nest = self
            .composer_parent
            .map(|id| self.title_of(id))
            .unwrap_or_default();
        let input = TextField::new(
            "tasks.composer",
            self.composer.clone(),
            "Write the next thing.",
            self.composer_focus.clone(),
            focused,
            self.sans(),
            if brass { 12. } else { 13. },
            c(pal.text),
            c(pal.text_3),
            accent,
            a(pal.accent, 0.22),
        );
        let mut field = div()
            .id("composer")
            .flex()
            .items_center()
            .gap(px(10.))
            .h(px(if brass { 40. } else { 44. }))
            .px(px(if brass { 12. } else { 14. }))
            .rounded(px(if brass { 1. } else { 14. }))
            .border_1()
            .border_color(if focused { accent } else { c(pal.line_2) })
            .bg(if brass {
                a(0xFFFFFF, 0.015)
            } else {
                c(pal.surface)
            })
            .cursor_text()
            .child(icons::icon(
                if focused { "pencil" } else { "plus" },
                14.0,
                if focused { accent } else { c(pal.text_3) },
            ))
            .child(
                div().flex_1().min_w(px(0.)).child(self.text_input(
                    input,
                    TextCallbacks::change(|this, text| {
                        this.composer = text;
                    })
                    .on_enter(|this, _, cx| this.submit_composer(cx))
                    .on_escape(|this, _, cx| this.cancel_nest(cx)),
                    cx,
                )),
            );

        if !nest.is_empty() {
            field = field.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .px(px(8.))
                    .py(px(3.))
                    .rounded(px(if brass { 0. } else { 999. }))
                    .bg(if brass {
                        a(pal.accent, 0.08)
                    } else {
                        c(pal.accent_bg)
                    })
                    .child(self.mono(
                        format!("↳ {}", short(&nest, 22)),
                        if brass { 7.5 } else { 8.5 },
                        c(pal.accent),
                    ))
                    .child(
                        div()
                            .cursor_pointer()
                            .child(icons::icon("x", 9.0, c(pal.accent)))
                            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| this.cancel_nest(cx))),
                    ),
            );
        }

        field = field.child(
            div()
                .flex()
                .items_center()
                .justify_center()
                .h(px(26.))
                .px(px(if brass { 10. } else { 12. }))
                .rounded(px(if brass { 1. } else { 999. }))
                .bg(if brass {
                    a(0x000000, 0.0)
                } else {
                    c(pal.text)
                })
                .border_1()
                .border_color(if brass { c(pal.accent_dim) } else { c(pal.text) })
                .cursor_pointer()
                .child(
                    self.t(
                        "Add",
                        if brass { 9.5 } else { 10.5 },
                        if brass { c(pal.accent_2) } else { c(pal.bg) },
                    )
                    .font_weight(FontWeight::MEDIUM),
                )
                .hover(move |s| {
                    if brass {
                        s.bg(c(pal.accent)).text_color(c(0x0A0D12))
                    } else {
                        s.bg(c(pal.accent))
                    }
                })
                .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| this.submit_composer(cx))),
        );

        field.into_any_element()
    }

    // ------------------------------------------------------------- time drawer

    /// The little clock + total shown on every task row and board card.
    pub(crate) fn task_time_chip(&mut self, id: i64, cx: &mut Context<Self>) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        let total = self.time_for_task(id);
        let running = self
            .running_entry()
            .map(|e| e.task_id == Some(id))
            .unwrap_or(false);
        let shown = if running {
            fmt_duration(self.running_entry().map(|e| e.elapsed()).unwrap_or(0))
        } else {
            fmt_duration(total)
        };
        div()
            .flex()
            .items_center()
            .gap(px(4.))
            .px(px(5.))
            .py(px(2.))
            .rounded(px(if brass { 0. } else { 999. }))
            .cursor_pointer()
            .hover(move |s| s.bg(a(pal.teal, 0.10)))
            .child(icons::icon(
                "clock",
                9.5,
                if running { c(pal.accent) } else { c(pal.text_3) },
            ))
            .child(self.mono(
                shown,
                if brass { 6.5 } else { 7.5 },
                if running { c(pal.accent) } else { c(pal.text_3) },
            ))
            .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, window, cx| {
                this.open_time(Some(id), None, window, cx);
            }))
            .into_any_element()
    }

    /// Play/pause for a task or a project.
    pub(crate) fn timer_button(
        &mut self,
        task: Option<i64>,
        project: Option<i64>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        let running = self
            .running_entry()
            .map(|e| (e.task_id, e.project_id) == (task, project))
            .unwrap_or(false);
        div()
            .flex()
            .items_center()
            .justify_center()
            .w(px(20.))
            .h(px(20.))
            .rounded(px(if brass { 0. } else { 6. }))
            .cursor_pointer()
            .hover(move |s| s.bg(a(pal.accent, 0.10)))
            .child(icons::icon(
                if running { "pause" } else { "play" },
                9.5,
                if running { c(pal.accent) } else { c(pal.text_3) },
            ))
            .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                this.toggle_timer(task, project, cx)
            }))
            .into_any_element()
    }

    /// The in-place time entry strip, opened from a row, card or project.
    pub(crate) fn time_drawer(
        &mut self,
        target: TimeTarget,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        let focused = self.time_focus.is_focused(window);
        let total = match (target.task, target.project) {
            (Some(task), _) => self.time_for_task(task),
            (None, Some(project)) => self.time_for_project(project),
            _ => 0,
        };
        let running = self
            .running_entry()
            .map(|e| (e.task_id, e.project_id) == (target.task, target.project))
            .unwrap_or(false);

        let time_input = TextField::new(
            "tasks.time_minutes",
            self.time_minutes.clone(),
            "15",
            self.time_focus.clone(),
            focused,
            self.sans(),
            if brass { 10. } else { 11. },
            c(pal.text),
            c(pal.text_3),
            c(pal.accent),
            a(pal.accent, 0.22),
        )
        .filter(|ch| ch.is_ascii_digit() || ch == '.' || ch == ':' || ch == 'h' || ch == 'm')
        .max_chars(16);
        let field = div()
            .flex()
            .items_center()
            .w(px(84.))
            .px(px(8.))
            .py(px(4.))
            .rounded(px(if brass { 0. } else { 7. }))
            .border_1()
            .border_color(if focused { c(pal.accent) } else { c(pal.line_2) })
            .bg(if brass { a(0xFFFFFF, 0.02) } else { c(pal.bg_soft) })
            .cursor_text()
            .child(self.text_input(
                time_input,
                TextCallbacks::change(|this, text| {
                    this.time_minutes = text;
                })
                .on_enter(|this, _, cx| this.add_time_from_drawer(cx))
                .on_escape(|this, _, cx| this.close_time(cx)),
                cx,
            ));

        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(7.))
            .p(px(if brass { 8. } else { 9. }))
            .rounded(px(if brass { 1. } else { 12. }))
            .border_1()
            .border_color(if brass {
                c(pal.accent_dim)
            } else {
                c(pal.line_2)
            })
            .bg(if brass {
                a(pal.surface, 0.6)
            } else {
                c(pal.surface_2)
            })
            .child(self.mono(
                "TIME",
                if brass { 6.5 } else { 7.5 },
                c(pal.text_3),
            ))
            .child(self.mono(
                fmt_duration(total),
                if brass { 9. } else { 10. },
                c(pal.text),
            ))
            .child(field)
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .h(px(22.))
                    .px(px(9.))
                    .rounded(px(if brass { 0. } else { 999. }))
                    .bg(c(pal.accent))
                    .cursor_pointer()
                    .child(self.mono("LOG", if brass { 6.5 } else { 7.5 }, c(pal.on_accent)))
                    .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                        this.add_time_from_drawer(cx)
                    })),
            )
            .child(self.timer_button(target.task, target.project, cx))
            .child(self.mono(
                if running { "RUNNING" } else { "MIN · 1.5H OK" },
                if brass { 6. } else { 7. },
                if running { c(pal.accent) } else { c(pal.text_3) },
            ))
            .child(
                div()
                    .cursor_pointer()
                    .child(icons::icon("x", 10.0, c(pal.text_3)))
                    .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                        this.close_time(cx)
                    })),
            )
            .into_any_element()
    }

    // -------------------------------------------------------- status palette

    pub(crate) fn status_panel(
        &mut self,
        target: Option<i64>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        let count = self.tasks.len();

        let mut groups_row = div().flex().gap(px(if brass { 18. } else { 12. })).mt(px(14.));
        for group in StatusGroup::ALL {
            let mut col = div()
                .flex()
                .flex_col()
                .gap(px(2.))
                .flex_1()
                .child(
                    self.mono(
                        group.name().to_uppercase(),
                        if brass { 7. } else { 8.5 },
                        group_color(&pal, group),
                    )
                    .mb(px(if brass { 5. } else { 6. })),
                );
            for status in Status::all_with_custom().into_iter().filter(|s| s.group() == group) {
                let active = target
                    .and_then(|id| self.tasks.iter().find(|t| t.id == id))
                    .map(|t| t.status == status)
                    .unwrap_or(false);
                let used = self.tasks.iter().filter(|t| t.status == status).count();
                let mut cell = div()
                    .id(format!("palette-{}", status.key()))
                    .flex()
                    .items_center()
                    .gap(px(7.))
                    .px(px(if brass { 4. } else { 5. }))
                    .py(px(if brass { 5. } else { 5. }))
                    .rounded(px(if brass { 0. } else { 8. }))
                    .cursor_pointer()
                    .child(self.status_badge(status, if brass { 15. } else { 17. }))
                    .child(self.mono(
                        status.code(),
                        if brass { 7.5 } else { 8.5 },
                        c(pal.text_3),
                    ))
                    .child(self.t(
                        status.label(),
                        if brass { 9.5 } else { 10.5 },
                        if active {
                            c(pal.accent_2)
                        } else {
                            c(pal.text_2)
                        },
                    ))
                    .child(div().flex_1())
                    .child(self.mono(
                        if used > 0 { used.to_string() } else { String::new() },
                        if brass { 7.5 } else { 8.5 },
                        c(pal.text_3),
                    ));
                if active {
                    cell = cell.bg(if brass {
                        a(pal.accent, 0.08)
                    } else {
                        c(pal.accent_bg)
                    });
                } else {
                    cell = cell.hover(move |s| {
                        s.bg(if brass {
                            a(pal.accent, 0.05)
                        } else {
                            a(0xFFFFFF, 0.6)
                        })
                    });
                }
                if target.is_some() {
                    cell = cell.on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                        if let Some(id) = this.picker {
                            this.set_status(id, status, cx);
                        }
                    }));
                }
                col = col.child(cell);
            }
            groups_row = groups_row.child(col);
        }

        let header = div()
            .flex()
            .items_center()
            .justify_between()
            .child(
                div()
                    .flex()
                    .items_baseline()
                    .gap(px(9.))
                    .child(
                        self.t(
                            if target.is_some() {
                                "Change status".to_string()
                            } else {
                                format!("The {} marks", Status::all_with_custom().len())
                            },
                            if brass { 15. } else { 16. },
                            c(pal.text),
                        )
                        .font_family(if brass { self.serif() } else { self.sans() })
                        .font_weight(if brass {
                            FontWeight::NORMAL
                        } else {
                            FontWeight::SEMIBOLD
                        }),
                    )
                    .child(self.mono(
                        format!("{count} tasks in the lattice"),
                        if brass { 7.5 } else { 8.5 },
                        c(pal.text_3),
                    )),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .when(target.is_some(), |d| {
                        d.child(
                            div()
                                .cursor_pointer()
                                .child(icons::icon("x", 13.0, c(pal.text_3)))
                                .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                                    this.picker = None;
                                    cx.notify();
                                })),
                        )
                    }),
            );

        self.card()
            .p(px(if brass { 16. } else { 18. }))
            .child(header)
            .child(groups_row)
            .into_any_element()
    }

    // ---------------------------------------------------------------- pieces

    pub(crate) fn section_title(
        &self,
        eyebrow: &str,
        title: &str,
        aside: String,
    ) -> Div {
        let pal = self.pal();
        let brass = pal.diamond;
        div()
            .flex()
            .flex_col()
            .w_full()
            .gap(px(4.))
            .child(
                self.mono(
                    eyebrow.to_uppercase(),
                    if brass { 7.5 } else { 9.0 },
                    if brass {
                        c(pal.accent_dim)
                    } else {
                        c(pal.text_3)
                    },
                ),
            )
            .child(
                div()
                    .flex()
                    .w_full()
                    .items_baseline()
                    .justify_between()
                    .child(
                        self.t(title, if brass { 21. } else { 19. }, c(pal.text))
                            .font_family(if brass { self.serif() } else { self.sans() })
                            .font_weight(if brass {
                                FontWeight::NORMAL
                            } else {
                                FontWeight::SEMIBOLD
                            }),
                    )
                    .child(self.mono(aside, if brass { 7.5 } else { 8.5 }, c(pal.text_3))),
            )
    }

    /// A small selectable pill used for priority and tag facets.
    pub(crate) fn facet_chip(
        &self,
        label: impl Into<SharedString>,
        active: bool,
        tone: Hsla,
    ) -> Div {
        let pal = self.pal();
        let brass = pal.diamond;
        let mut chip = div()
            .flex()
            .items_center()
            .px(px(if brass { 8. } else { 10. }))
            .py(px(if brass { 4. } else { 4.5 }))
            .rounded(px(if brass { 0. } else { 999. }))
            .border_1()
            .border_color(if active {
                tone
            } else {
                a(pal.line, 0.95)
            })
            .bg(if active {
                if brass {
                    tone.opacity(0.12)
                } else {
                    tone
                }
            } else {
                a(0x000000, 0.0)
            })
            .text_size(px(if brass { 8.5 } else { 10. }))
            .font_family(if brass {
                self.mono_font()
            } else {
                self.sans()
            })
            .text_color(if active {
                if brass {
                    tone
                } else {
                    c(pal.bg)
                }
            } else {
                c(pal.text_2)
            })
            .cursor_pointer()
            .child(label.into());
        if !active {
            chip = chip.hover(move |s| s.border_color(c(pal.line_2)));
        }
        chip
    }
}

pub(crate) fn short(s: &str, max: usize) -> String {
    let chars: Vec<char> = s.chars().collect();
    if chars.len() <= max {
        s.to_string()
    } else {
        let mut out: String = chars.into_iter().take(max).collect();
        out.push('…');
        out
    }
}
