//! Kanban: one column per status, drag to move, write straight into a column.

use crate::icons;
use crate::model::*;
use crate::state::*;
use crate::theme::{a, c};
use gpui_kit::prelude::*;
use gpui_kit::*;

impl Lattice {
    pub(crate) fn view_board(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        let total = self.board_total();
        let off = self.board_off_count();
        let columns = self.board_columns.clone();
        let dragging = self.drag_task.is_some();

        let mut col = div().flex().flex_col().gap(px(if brass { 14. } else { 16. }));

        // header
        let mut head = div()
            .flex()
            .items_end()
            .justify_between()
            .w_full()
            .child(self.section_title(
                "the board",
                "Every status, a room.",
                format!(
                    "{} cards · {} columns{}",
                    total,
                    columns.len(),
                    if off > 0 {
                        format!(" · {off} off-board")
                    } else {
                        String::new()
                    }
                ),
            ));

        let mut actions = div().flex().items_center().gap(px(8.));
        if off > 0 {
            actions = actions.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(5.))
                    .px(px(9.))
                    .py(px(5.))
                    .rounded(px(if brass { 0. } else { 999. }))
                    .border_1()
                    .border_color(a(pal.accent, 0.4))
                    .cursor_pointer()
                    .hover(move |s| s.bg(a(pal.accent, 0.08)))
                    .child(self.mono(
                        format!("{off} OFF-BOARD"),
                        if brass { 7. } else { 8. },
                        c(pal.accent),
                    ))
                    .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                        this.board_add_open = true;
                        cx.notify();
                    })),
            );
        }
        let add_label = if self.board_add_open {
            "CLOSE"
        } else {
            "+ COLUMN"
        };
        if !self.available_columns().is_empty() {
            actions = actions.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .px(px(11.))
                    .py(px(5.))
                    .rounded(px(if brass { 0. } else { 999. }))
                    .border_1()
                    .border_color(if self.board_add_open {
                        c(pal.accent)
                    } else {
                        c(pal.line_2)
                    })
                    .cursor_pointer()
                    .hover(move |s| s.bg(a(pal.accent, 0.07)))
                    .child(self.mono(add_label, if brass { 7.5 } else { 8.5 }, c(pal.text_2)))
                    .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                        this.board_add_open = !this.board_add_open;
                        cx.notify();
                    })),
            );
        }
        head = head.child(actions);
        col = col.child(head);

        if self.board_add_open {
            let available = self.available_columns();
            let mut picker = div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(6.))
                .p(px(10.))
                .rounded(px(if brass { 0. } else { 14. }))
                .border_1()
                .border_color(c(pal.line))
                .bg(if brass { a(0xFFFFFF, 0.012) } else { c(pal.surface) });
            picker = picker.child(self.mono(
                "ADD A COLUMN · PICK A STATUS",
                if brass { 7. } else { 8. },
                c(pal.text_3),
            ));
            for status in available {
                picker = picker.child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .px(px(8.))
                        .py(px(4.))
                        .rounded(px(if brass { 0. } else { 999. }))
                        .border_1()
                        .border_color(a(pal.line, 0.9))
                        .cursor_pointer()
                        .hover(move |s| s.bg(a(pal.accent, 0.08)))
                        .child(self.status_badge(status, if brass { 14. } else { 15. }))
                        .child(self.mono(
                            status.label(),
                            if brass { 7.5 } else { 8.5 },
                            c(pal.text_2),
                        ))
                        .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                            this.add_board_column(status, cx)
                        })),
                );
            }
            col = col.child(picker);
        }

        // columns
        let mut scroller = div()
            .flex()
            .flex_wrap()
            .items_start()
            .gap(px(if brass { 10. } else { 12. }))
            .w_full()
            .pb(px(10.));
        for status in columns {
            scroller = scroller.child(self.board_column(status, window, cx));
        }
        col = col.child(scroller);

        if dragging {
            col = col.child(self.mono(
                "RELEASE OVER A COLUMN TO MOVE THE TASK",
                if brass { 7. } else { 8. },
                c(pal.accent),
            ));
        }
        col.into_any_element()
    }

    fn board_column(
        &mut self,
        status: Status,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        let tasks = self.board_tasks(status);
        let count = tasks.len();
        let total_time: i64 = tasks.iter().map(|t| self.time_for_task(t.id)).sum();
        let dragging = self.drag_task.is_some();

        let mut cards = div().flex().flex_col().gap(px(6.));
        for task in &tasks {
            cards = cards.child(self.board_card(task, window, cx));
            if let Some(target) = self.time_edit {
                if target.task == Some(task.id) {
                    cards = cards.child(self.time_drawer(target, window, cx));
                }
            }
        }
        if tasks.is_empty() {
            cards = cards.child(
                div()
                    .py(px(18.))
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(3.))
                    .child(self.mono(
                        if dragging { "DROP HERE" } else { "EMPTY" },
                        if brass { 7. } else { 8. },
                        if dragging { c(pal.accent) } else { c(pal.text_3) },
                    )),
            );
        }

        // add-task area
        let adding = self.kanban_add == Some(status);
        let mut add_area = div().flex().flex_col();
        if adding {
            let focused = self.kanban_focus.is_focused(window);
            let empty = self.kanban_composer.is_empty();
            let mut field = div()
                .flex()
                .items_center()
                .gap(px(6.))
                .px(px(9.))
                .py(px(6.))
                .rounded(px(if brass { 1. } else { 10. }))
                .border_1()
                .border_color(if focused { c(pal.accent) } else { c(pal.line_2) })
                .bg(if brass { a(0xFFFFFF, 0.02) } else { c(pal.surface) })
                .track_focus(&self.kanban_focus)
                .cursor_text()
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .text_size(px(if brass { 10.5 } else { 11.5 }))
                        .text_color(if empty { c(pal.text_3) } else { c(pal.text) })
                        .child(if empty {
                            "Write a task…".into()
                        } else {
                            self.kanban_composer.clone()
                        }),
                )
                .child(
                    div()
                        .cursor_pointer()
                        .child(self.mono("ADD", if brass { 7. } else { 8. }, c(pal.accent)))
                        .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                            this.submit_kanban(cx)
                        })),
                )
                .on_key_down(cx.listener(|this, ev: &KeyDownEvent, _, cx| match ev
                    .keystroke
                    .key
                    .as_str()
                {
                    "enter" => this.submit_kanban(cx),
                    "escape" => this.cancel_kanban_add(cx),
                    "backspace" => {
                        this.kanban_composer.pop();
                        cx.notify();
                    }
                    _ => {
                        if let Some(ch) = &ev.keystroke.key_char {
                            if !ev.keystroke.modifiers.control
                                && !ev.keystroke.modifiers.platform
                            {
                                this.kanban_composer.push_str(ch);
                                cx.notify();
                            }
                        }
                    }
                }))
                .on_mouse_down(MouseButton::Left, cx.listener(|this, _, window, cx| {
                    this.kanban_focus.focus(window, cx);
                    cx.notify();
                }));
            field = field.on_mouse_down(MouseButton::Left, cx.listener(|_, _, _, cx| {
                cx.stop_propagation();
            }));
            add_area = add_area.child(field);
        } else {
            add_area = add_area.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(5.))
                    .px(px(4.))
                    .py(px(5.))
                    .rounded(px(if brass { 0. } else { 8. }))
                    .cursor_pointer()
                    .hover(move |s| s.bg(a(pal.accent, 0.06)))
                    .child(icons::icon("plus", 10.0, c(pal.text_3)))
                    .child(self.mono(
                        "ADD TASK",
                        if brass { 7. } else { 8. },
                        c(pal.text_3),
                    ))
                    .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, window, cx| {
                        this.begin_kanban_add(status, window, cx)
                    })),
            );
        }

        let drop_bg = if dragging {
            a(pal.accent, if brass { 0.05 } else { 0.04 })
        } else if brass {
            a(0xFFFFFF, 0.01)
        } else {
            a(pal.surface, 0.55)
        };

        div()
            .flex()
            .flex_col()
            .gap(px(8.))
            .w(px(if brass { 184. } else { 190. }))
            .flex_shrink_0()
            .p(px(if brass { 9. } else { 10. }))
            .rounded(px(if brass { 1. } else { 16. }))
            .border_1()
            .border_color(if dragging {
                a(pal.accent, 0.35)
            } else {
                c(pal.line)
            })
            .bg(drop_bg)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(7.))
                    .child(self.status_badge(status, if brass { 17. } else { 18. }))
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .cursor_pointer()
                            .child(self.t(
                                status.label(),
                                if brass { 11.5 } else { 12. },
                                c(pal.text),
                            ))
                            .on_mouse_down(MouseButton::Left, cx.listener(
                                move |this, _, window, cx| {
                                    this.open_column_editor(status, window, cx)
                                },
                            )),
                    )
                    .child(self.mono(
                        format!("{count}"),
                        if brass { 8. } else { 9. },
                        c(pal.text_3),
                    ))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(4.))
                            .child(self.mono(
                                fmt_duration(total_time),
                                if brass { 7. } else { 8. },
                                c(pal.teal),
                            )),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_center()
                            .w(px(18.))
                            .h(px(18.))
                            .rounded(px(if brass { 0. } else { 5. }))
                            .cursor_pointer()
                            .hover(move |s| s.bg(a(pal.accent, 0.12)))
                            .child(icons::icon("pencil", 9.0, c(pal.text_3)))
                            .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, window, cx| {
                                this.open_column_editor(status, window, cx)
                            })),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_center()
                            .w(px(18.))
                            .h(px(18.))
                            .rounded(px(if brass { 0. } else { 5. }))
                            .cursor_pointer()
                            .hover(move |s| s.bg(a(pal.plum, 0.12)))
                            .child(icons::icon("x", 9.0, c(pal.text_3)))
                            .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                                this.remove_board_column(status, cx)
                            })),
                    ),
            )
            .child(cards)
            .child(add_area)
            .on_mouse_up(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                if let Some(task) = this.drag_task.take() {
                    this.drop_on_column(task, status, cx);
                }
            }))
            .into_any_element()
    }

    fn board_card(
        &mut self,
        task: &TaskItem,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        let id = task.id;
        let seconds = self.time_for_task(id);
        let running = self
            .running_entry()
            .map(|e| e.task_id == Some(id))
            .unwrap_or(false);
        let dragging_source = self.drag_task == Some(id);
        let pc = priority_color(&pal, task.priority);

        let mut tags = div().flex().items_center().gap(px(4.));
        for tag in task.tags.iter().take(2) {
            tags = tags.child(self.mono(
                format!("#{tag}"),
                if brass { 6.5 } else { 7.5 },
                c(pal.blue),
            ));
        }

        let mut meta = div().flex().items_center().gap(px(6.));
        if !task.project.trim().is_empty() {
            meta = meta.child(self.mono(
                task.project.to_uppercase(),
                if brass { 6.5 } else { 7.5 },
                c(pal.text_3),
            ));
        }
        meta = meta.child(tags);
        let children = self.child_count(id);
        if children > 0 {
            meta = meta.child(self.mono(
                format!("{children} nested"),
                if brass { 6.5 } else { 7.5 },
                c(pal.text_3),
            ));
        }

        let time_chip = div()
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
                9.0,
                if running { c(pal.accent) } else { c(pal.text_3) },
            ))
            .child(self.mono(
                if running {
                    fmt_duration(self.running_entry().map(|e| e.elapsed()).unwrap_or(0))
                } else {
                    fmt_duration(seconds)
                },
                if brass { 6.5 } else { 7.5 },
                if running { c(pal.accent) } else { c(pal.text_3) },
            ))
            .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, window, cx| {
                cx.stop_propagation();
                this.open_time(Some(id), None, window, cx);
            }));

        let play = div()
            .flex()
            .items_center()
            .justify_center()
            .w(px(18.))
            .h(px(18.))
            .rounded(px(if brass { 0. } else { 5. }))
            .cursor_pointer()
            .hover(move |s| s.bg(a(pal.accent, 0.10)))
            .child(icons::icon(
                if running { "pause" } else { "play" },
                9.0,
                if running { c(pal.accent) } else { c(pal.text_3) },
            ))
            .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                cx.stop_propagation();
                this.toggle_timer(Some(id), None, cx);
            }));

        let edit = div()
            .flex()
            .items_center()
            .justify_center()
            .w(px(18.))
            .h(px(18.))
            .rounded(px(if brass { 0. } else { 5. }))
            .cursor_pointer()
            .hover(move |s| s.bg(a(pal.accent, 0.10)))
            .child(icons::icon("pencil", 9.0, c(pal.text_3)))
            .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, window, cx| {
                cx.stop_propagation();
                this.open_editor(id, window, cx);
            }));

        div()
            .flex()
            .flex_col()
            .gap(px(6.))
            .p(px(9.))
            .rounded(px(if brass { 1. } else { 11. }))
            .border_1()
            .border_color(if dragging_source {
                c(pal.accent)
            } else {
                a(pal.line, 0.95)
            })
            .bg(if dragging_source {
                if brass {
                    a(pal.accent, 0.06)
                } else {
                    c(pal.accent_bg)
                }
            } else if brass {
                a(0xFFFFFF, 0.02)
            } else {
                c(pal.surface)
            })
            .cursor_pointer()
            .hover(move |s| {
                s.border_color(a(pal.line_2, 1.0)).bg(if brass {
                    a(0xFFFFFF, 0.035)
                } else {
                    c(pal.surface_2)
                })
            })
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(5.))
                            .child(
                                div()
                                    .px(px(4.))
                                    .py(px(1.))
                                    .rounded(px(if brass { 0. } else { 4. }))
                                    .bg(if task.priority == TaskPriority::Unset {
                                        a(pal.text_3, 0.07)
                                    } else if brass {
                                        pc.opacity(0.14)
                                    } else {
                                        pc.opacity(0.16)
                                    })
                                    .child(self.mono(
                                        task.priority.code(),
                                        if brass { 6. } else { 6.5 },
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
                                    )),
                            )
                            .child(self.status_badge(task.status, if brass { 13. } else { 14. })),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(1.))
                            .child(time_chip)
                            .child(play)
                            .child(edit),
                    ),
            )
            .child(
                div()
                    .text_size(px(if brass { 11. } else { 11.5 }))
                    .line_height(px(if brass { 15. } else { 16. }))
                    .text_color(if task.status.settled() {
                        c(pal.text_3)
                    } else {
                        c(pal.text)
                    })
                    .child(task.title.clone()),
            )
            .child(meta)
            .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                this.drag_task = Some(id);
                cx.notify();
            }))
            .on_mouse_up(MouseButton::Left, cx.listener(move |this, _, window, cx| {
                if this.drag_task == Some(id) {
                    this.drag_task = None;
                    this.open_editor(id, window, cx);
                }
            }))
            .into_any_element()
    }
}
