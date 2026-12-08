//! One column, in full: edit, move or remove the tasks it holds.

use crate::icons;
use crate::model::*;
use crate::state::*;
use crate::theme::{a, c};
use gpui_kit::prelude::*;
use gpui_kit::*;

impl Lattice {
    pub(crate) fn column_editor(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        let Some(status) = self.column_edit else {
            return div().into_any_element();
        };
        let tasks = self.board_tasks(status);
        let count = tasks.len();
        let total: i64 = tasks.iter().map(|t| self.time_for_task(t.id)).sum();

        let mut rows = div().flex().flex_col().gap(px(6.));
        for task in &tasks {
            let id = task.id;
            let moving = self.column_move == Some(id);
            let seconds = self.time_for_task(id);

            let mut meta = div().flex().items_center().gap(px(7.));
            if !task.project.trim().is_empty() {
                meta = meta.child(self.mono(
                    task.project.to_uppercase(),
                    if brass { 6.5 } else { 7.5 },
                    c(pal.text_3),
                ));
            }
            for tag in task.tags.iter().take(3) {
                meta = meta.child(self.mono(
                    format!("#{tag}"),
                    if brass { 6.5 } else { 7.5 },
                    c(pal.blue),
                ));
            }
            meta = meta.child(self.mono(
                fmt_duration(seconds),
                if brass { 6.5 } else { 7.5 },
                c(pal.teal),
            ));

            let edit_btn = self.col_action("EDIT", move |this, window, cx| {
                this.open_editor(id, window, cx)
            }, cx);
            let move_btn = self.col_action("MOVE", move |this, _, cx| {
                this.column_move = if this.column_move == Some(id) {
                    None
                } else {
                    Some(id)
                };
                cx.notify();
            }, cx);
            let remove_btn = self.col_action("REMOVE", move |this, _, cx| {
                this.remove_task(id, cx)
            }, cx);

            let mut block = div()
                .flex()
                .flex_col()
                .gap(px(6.))
                .p(px(if brass { 9. } else { 10. }))
                .rounded(px(if brass { 1. } else { 11. }))
                .border_1()
                .border_color(if moving {
                    a(pal.accent, 0.45)
                } else {
                    c(pal.line)
                })
                .bg(if brass {
                    a(0xFFFFFF, 0.015)
                } else {
                    c(pal.surface)
                })
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .child(self.status_badge(task.status, if brass { 16. } else { 17. }))
                        .child(
                            div()
                                .flex_1()
                                .min_w(px(0.))
                                .flex()
                                .flex_col()
                                .child(
                                    div()
                                        .cursor_pointer()
                                        .child(self.t(
                                            task.title.clone(),
                                            if brass { 11.5 } else { 12. },
                                            c(pal.text),
                                        ))
                                        .on_mouse_down(MouseButton::Left, cx.listener(
                                            move |this, _, window, cx| {
                                                this.open_editor(id, window, cx)
                                            },
                                        )),
                                )
                                .child(meta),
                        )
                        .child(edit_btn)
                        .child(move_btn)
                        .child(remove_btn),
                );

            if moving {
                let grid = div()
                    .flex()
                    .flex_col()
                    .gap(px(8.))
                    .p(px(9.))
                    .rounded(px(if brass { 1. } else { 9. }))
                    .border_1()
                    .border_color(c(pal.line_2))
                    .bg(if brass {
                        a(0xFFFFFF, 0.02)
                    } else {
                        c(pal.surface_2)
                    })
                    .child(self.mono(
                        "MOVE TO",
                        if brass { 6.5 } else { 7.5 },
                        c(pal.text_3),
                    ));
                let mut chips = div().flex().flex_wrap().gap(px(5.));
                for target in Status::ALL {
                    if target == status {
                        continue;
                    }
                    chips = chips.child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(5.))
                            .px(px(7.))
                            .py(px(3.))
                            .rounded(px(if brass { 0. } else { 999. }))
                            .border_1()
                            .border_color(a(pal.line, 0.9))
                            .cursor_pointer()
                            .hover(move |s| s.bg(a(pal.accent, 0.08)))
                            .child(self.status_badge(target, if brass { 13. } else { 14. }))
                            .child(self.mono(
                                target.label(),
                                if brass { 7. } else { 8. },
                                c(pal.text_2),
                            ))
                            .on_mouse_down(MouseButton::Left, cx.listener(
                                move |this, _, _, cx| this.move_task_to(id, target, cx),
                            )),
                    );
                }
                block = block.child(grid.child(chips));
            }
            rows = rows.child(block);
        }

        if tasks.is_empty() {
            rows = rows.child(
                div()
                    .py(px(26.))
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(4.))
                    .child(self.t("This column is empty.", 12.5, c(pal.text_2)))
                    .child(self.mono(
                        "DROP A TASK HERE OR WRITE ONE BELOW",
                        if brass { 7. } else { 8. },
                        c(pal.text_3),
                    )),
            );
        }

        let add = div()
            .flex()
            .items_center()
            .gap(px(6.))
            .px(px(11.))
            .py(px(6.))
            .rounded(px(if brass { 1. } else { 999. }))
            .border_1()
            .border_color(c(pal.accent))
            .cursor_pointer()
            .hover(move |s| s.bg(a(pal.accent, 0.08)))
            .child(icons::icon("plus", 10.0, c(pal.accent)))
            .child(self.mono(
                "ADD TASK TO THIS COLUMN",
                if brass { 7. } else { 8. },
                c(pal.accent),
            ))
            .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, window, cx| {
                this.close_column_editor(cx);
                this.begin_kanban_add(status, window, cx);
            }));

        let card = div()
            .flex()
            .flex_col()
            .gap(px(12.))
            .w(px(700.))
            .max_h(px(720.))
            .p(px(if brass { 20. } else { 22. }))
            .rounded(px(if brass { 2. } else { 20. }))
            .border_1()
            .border_color(c(pal.line_2))
            .bg(c(pal.surface))
            .shadow(vec![crate::app::bs(px(0.), px(24.), px(60.), px(-26.), a(pal.shadow, 0.45))])
            .track_focus(&self.column_focus)
            .on_key_down(cx.listener(|this, ev: &KeyDownEvent, _, cx| {
                if ev.keystroke.key == "escape" {
                    this.close_column_editor(cx);
                }
            }))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .child(self.status_badge(status, if brass { 22. } else { 24. }))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .child(self.t(
                                format!("{} column", status.label()),
                                if brass { 17. } else { 16. },
                                c(pal.text),
                            ))
                            .child(self.mono(
                                format!(
                                    "{count} {} · {} TRACKED · {}",
                                    if count == 1 { "task" } else { "tasks" },
                                    fmt_duration(total),
                                    status.code()
                                ),
                                if brass { 6.5 } else { 7.5 },
                                c(pal.text_3),
                            )),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_center()
                            .w(px(26.))
                            .h(px(26.))
                            .rounded(px(if brass { 1. } else { 7. }))
                            .cursor_pointer()
                            .hover(move |s| s.bg(a(pal.accent, 0.10)))
                            .child(icons::icon("x", 13.0, c(pal.text_2)))
                            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                                this.close_column_editor(cx)
                            })),
                    ),
            )
            .child(
                div()
                    .id("column-editor-scroll")
                    .max_h(px(520.))
                    .overflow_y_scroll()
                    .child(rows),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .pt(px(10.))
                    .border_t_1()
                    .border_color(a(pal.line, 0.8))
                    .child(add)
                    .child(self.mono(
                        "EDIT OR MOVE EACH TASK",
                        if brass { 6.5 } else { 7.5 },
                        c(pal.text_3),
                    )),
            );

        let _ = window;
        div()
            .absolute()
            .top(px(0.))
            .left(px(0.))
            .size_full()
            .occlude()
            .flex()
            .items_center()
            .justify_center()
            .bg(if brass {
                a(0x000000, 0.62)
            } else {
                a(0x372A22, 0.38)
            })
            .child(card)
            .into_any_element()
    }

    fn col_action(
        &mut self,
        label: &'static str,
        action: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        div()
            .flex()
            .items_center()
            .justify_center()
            .h(px(22.))
            .px(px(8.))
            .rounded(px(if brass { 0. } else { 999. }))
            .border_1()
            .border_color(a(pal.line, 0.9))
            .cursor_pointer()
            .hover(move |s| s.bg(a(pal.accent, 0.08)).border_color(c(pal.accent)))
            .child(self.mono(
                label,
                if brass { 6.5 } else { 7.5 },
                c(pal.text_2),
            ))
            .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, window, cx| {
                action(this, window, cx)
            }))
            .into_any_element()
    }
}
