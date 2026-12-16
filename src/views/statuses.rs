//! Statuses page: manage every built-in and custom status, and whether each
//! one has a column on the board.

use crate::app::group_color;
use crate::icons;
use crate::model::*;
use crate::state::*;
use crate::theme::{a, c};
use gpui_kit::prelude::*;
use gpui_kit::*;

impl Lattice {
    pub(crate) fn view_statuses(
        &mut self,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        let all = Status::all_with_custom();
        let mut col = div().flex().flex_col().gap(px(16.));
        col = col.child(self.section_title(
            "statuses",
            "Every status, a room.",
            format!(
                "{} statuses · {} custom · {} on the board · every custom status gets its own column",
                all.len(),
                self.custom_statuses.len(),
                self.board_columns.len()
            ),
        ));

        let mut grid = div().flex().flex_wrap().items_start().gap(px(14.)).w_full();
        for group in StatusGroup::ALL {
            let statuses: Vec<Status> = all
                .iter()
                .copied()
                .filter(|s| s.group() == group)
                .collect();
            let tone = group_color(&pal, group);
            let mut rows = div().flex().flex_col().gap(px(2.)).w_full();
            for status in &statuses {
                let status = *status;
                let used = self.tasks.iter().filter(|t| t.status == status).count();
                let on_board = self.board_columns.contains(&status);
                let custom_id = status.custom_id();
                let is_custom = custom_id.is_some();
                let mut row = div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .w_full()
                    .min_w(px(0.))
                    .px(px(8.))
                    .py(px(7.))
                    .rounded(px(if brass { 1. } else { 9. }))
                    .border_1()
                    .border_color(a(pal.line, 0.75))
                    .bg(if is_custom {
                        a(pal.accent, if brass { 0.045 } else { 0.03 })
                    } else if brass {
                        a(0xFFFFFF, 0.012)
                    } else {
                        c(pal.surface)
                    })
                    .child(self.status_badge(status, if brass { 17. } else { 18. }))
                    .child(self.mono(
                        status.code(),
                        if brass { 8. } else { 9. },
                        c(pal.text_3),
                    ))
                    .child(
                        self.t(
                            status.label(),
                            if brass { 12. } else { 12.8 },
                            c(pal.text),
                        )
                        .font_weight(if brass {
                            FontWeight::NORMAL
                        } else {
                            FontWeight::MEDIUM
                        }),
                    );
                if is_custom {
                    row = row.child(
                        div()
                            .flex()
                            .items_center()
                            .px(px(5.))
                            .py(px(1.))
                            .rounded(px(if brass { 0. } else { 999. }))
                            .border_1()
                            .border_color(a(pal.accent, 0.32))
                            .bg(a(pal.accent, 0.08))
                            .child(self.mono(
                                "CUSTOM",
                                if brass { 5.6 } else { 6.4 },
                                c(pal.accent),
                            )),
                    );
                }
                if status.settled() {
                    row = row.child(self.mono(
                        "SETTLED",
                        if brass { 5.8 } else { 6.6 },
                        c(pal.olive),
                    ));
                }
                if !on_board {
                    row = row.child(self.mono(
                        "OFF BOARD",
                        if brass { 5.8 } else { 6.6 },
                        c(pal.text_3),
                    ));
                }
                row = row
                    .child(div().flex_1())
                    .child(self.mono(
                        format!("{used} {}", if used == 1 { "task" } else { "tasks" }),
                        if brass { 6.4 } else { 7.2 },
                        c(pal.text_3),
                    ));

                let (col_label, col_icon) = if on_board {
                    ("REMOVE COLUMN", "x")
                } else {
                    ("ADD COLUMN", "plus")
                };
                row = row.child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(4.))
                        .px(px(6.))
                        .py(px(3.))
                        .rounded(px(if brass { 0. } else { 6. }))
                        .border_1()
                        .border_color(a(pal.line, 0.9))
                        .cursor_pointer()
                        .hover(move |s| s.bg(a(pal.accent, 0.08)).border_color(a(pal.accent, 0.45)))
                        .child(icons::icon(
                            col_icon,
                            8.0,
                            if on_board {
                                c(pal.text_3)
                            } else {
                                c(pal.accent)
                            },
                        ))
                        .child(self.mono(
                            col_label,
                            if brass { 5.8 } else { 6.5 },
                            if on_board {
                                c(pal.text_3)
                            } else {
                                c(pal.text_2)
                            },
                        ))
                        .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                            cx.stop_propagation();
                            if on_board {
                                this.remove_board_column(status, cx);
                            } else {
                                this.add_board_column(status, cx);
                            }
                        })),
                );

                if let Some(cid) = custom_id {
                    row = row
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_center()
                                .w(px(22.))
                                .h(px(22.))
                                .rounded(px(if brass { 0. } else { 6. }))
                                .cursor_pointer()
                                .hover(move |s| s.bg(a(pal.accent, 0.12)))
                                .child(icons::icon("pencil", 10.0, c(pal.text_3)))
                                .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, window, cx| {
                                    cx.stop_propagation();
                                    this.open_status_edit_form(cid, window, cx);
                                })),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_center()
                                .w(px(22.))
                                .h(px(22.))
                                .rounded(px(if brass { 0. } else { 6. }))
                                .cursor_pointer()
                                .hover(move |s| s.bg(a(pal.plum, 0.14)))
                                .child(icons::icon("trash", 10.0, c(pal.text_3)))
                                .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                                    cx.stop_propagation();
                                    this.delete_custom_status(cid, cx);
                                })),
                        );
                }
                rows = rows.child(row);
            }

            let card = self
                .card()
                .flex_1()
                .min_w(px(380.))
                .p(px(if brass { 14. } else { 16. }))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .mb(px(8.))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(7.))
                                .child(div().w(px(7.)).h(px(7.)).rounded(px(3.5)).bg(tone))
                                .child(self.mono(
                                    group.name().to_uppercase(),
                                    if brass { 7. } else { 8. },
                                    tone,
                                )),
                        )
                        .child(self.mono(
                            format!("{} STATUSES", statuses.len()),
                            if brass { 6.2 } else { 7.0 },
                            c(pal.text_3),
                        )),
                )
                .child(rows);
            grid = grid.child(card);
        }
        col = col.child(grid);

        col = col.child(
            div()
                .flex()
                .items_center()
                .gap(px(8.))
                .child(icons::icon("info", 11.0, c(pal.text_3)))
                .child(self.mono(
                    "REMOVING A CUSTOM STATUS MOVES ITS TASKS TO TO-DO · REMOVING A COLUMN KEEPS THE STATUS AVAILABLE UNDER + COLUMN ON THE BOARD",
                    if brass { 6.2 } else { 7.2 },
                    c(pal.text_3),
                )),
        );
        col.into_any_element()
    }
}
