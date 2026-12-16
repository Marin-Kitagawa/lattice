//! Today: the opening page of the ledger.

use gpui_kit::prelude::*;
use crate::charts;
use crate::icons;
use crate::state::*;
use crate::theme::c;
use gpui_kit::*;

impl Lattice {
    pub(crate) fn view_today(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        let open = self.open_count();
        let settled = self.settled_count();
        let habits_done = self.habits_done_today();
        let habit_total = self.root_habit_count();

        let hero = if brass {
            div()
                .flex()
                .flex_col()
                .gap(px(6.))
                .pt(px(2.))
                .child(self.mono(
                    format!("The ledger · {}", self.date_line().to_uppercase()),
                    8.0,
                    c(pal.accent_dim),
                ))
                .child(
                    self.t(
                        format!("A day in {} parts.", open + settled),
                        50.0,
                        c(pal.text),
                    )
                    .font_family(self.serif())
                    .font_weight(FontWeight::LIGHT)
                    .line_height(px(54.)),
                )
                .child(
                    div()
                        .flex()
                        .items_baseline()
                        .gap(px(8.))
                        .font_family(self.serif())
                        .text_size(px(23.))
                        .text_color(c(pal.text_3))
                        .child(format!(
                            "{settled} {} settled.",
                            if settled == 1 { "is" } else { "are" }
                        ))
                        .child(
                            self.t(
                                format!("{open} {}", if open == 1 { "remains" } else { "remain" }),
                                23.0,
                                c(pal.accent),
                            )
                            .italic(),
                        ),
                )
                .into_any_element()
        } else {
            div()
                .flex()
                .flex_col()
                .gap(px(7.))
                .pt(px(1.))
                .child(
                    div()
                        .flex()
                        .items_baseline()
                        .gap(px(10.))
                        .child(
                            self.t(
                                format!("{}, {}", self.greeting(), self.first_name()),
                                40.0,
                                c(pal.text),
                            )
                            .font_weight(FontWeight::BOLD)
                            .line_height(px(44.)),
                        )
                        .child(
                            self.t("— let's tend the day.", 32.0, c(pal.accent))
                                .font_family(self.serif())
                                .italic()
                                .line_height(px(40.)),
                        ),
                )
                .child(self.t(
                    format!(
                        "{settled} {} settled, {open} still growing. {habits_done} of {habit_total} habits kept.",
                        if settled == 1 { "thing" } else { "things" },
                    ),
                    12.5,
                    c(pal.text_2),
                ))
                .into_any_element()
        };

        // three small stats
        let stats = {
            let mut row = div().flex().gap(px(if brass { 10. } else { 12. })).mt(px(if brass { 2. } else { 4. }));
            let tiles = [
                ("Open", open.to_string(), c(pal.accent), "now"),
                ("Settled", settled.to_string(), c(pal.olive), "all time"),
                (
                    "Rhythm",
                    format!("{}%", (self.week_rhythm() * 100.0).round() as i64),
                    area_color(&pal, "Work"),
                    "this week",
                ),
            ];
            for (label, value, tone, foot) in tiles {
                let tile = div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .gap(px(2.))
                    .p(px(if brass { 13. } else { 14. }))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(6.))
                            .child(crate::app::dot(&pal, tone, if brass { 5. } else { 7. }))
                            .child(self.mono(
                                label.to_uppercase(),
                                if brass { 7. } else { 8.5 },
                                c(pal.text_3),
                            )),
                    )
                    .child(
                        div()
                            .flex()
                            .items_baseline()
                            .gap(px(6.))
                            .child(
                                self.t(value, if brass { 27. } else { 25. }, c(pal.text))
                                    .font_family(if brass {
                                        self.serif()
                                    } else {
                                        self.sans()
                                    })
                                    .font_weight(if brass {
                                        FontWeight::NORMAL
                                    } else {
                                        FontWeight::SEMIBOLD
                                    })
                                    .line_height(px(if brass { 28. } else { 27. })),
                            )
                            .child(self.mono(
                                foot.to_string(),
                                if brass { 7.5 } else { 8.5 },
                                c(pal.text_3),
                            )),
                    );
                let tile = if brass {
                    tile.border_1().border_color(c(pal.line)).bg(c(pal.surface))
                } else {
                    tile.bg(c(pal.surface))
                        .rounded(px(18.))
                        .border_1()
                        .border_color(c(pal.line))
                        .shadow(pal.soft_shadow())
                };
                row = row.child(tile);
            }
            row
        };

        // TaskItem card
        let mut list = div().flex().flex_col();
        let rows = self.scope_rows();
        let empty = rows.is_empty();
        let total_top = rows
            .iter()
            .filter(|(t, _)| t.parent_id.is_none())
            .count();
        let mut shown = 0;
        for (task, depth) in rows {
            if shown >= 6 && task.parent_id.is_none() {
                break;
            }
            if task.parent_id.is_none() {
                shown += 1;
            }
            let id = task.id;
            list = list.child(self.task_row(&task, depth, window, cx));
            if self.picker == Some(id) {
                list = list.child(self.status_chooser(id, depth, cx));
            }
        }
        if total_top > shown {
            let more = total_top - shown;
            list = list.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .pt(px(if brass { 8. } else { 9. }))
                    .pl(px(if brass { 26. } else { 30. }))
                    .cursor_pointer()
                    .child(self.mono(
                        format!("+{more} more in the lattice"),
                        if brass { 7.5 } else { 8.5 },
                        c(pal.text_3),
                    ))
                    .child(icons::icon("arrow", 10.0, c(pal.text_3)))
                    .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                        this.go(Page::Tasks, cx)
                    })),
            );
        }
        if empty {
            list = list.child(
                div()
                    .py(px(20.))
                    .flex()
                    .flex_col()
                    .items_center()
                    .child(self.t("A quiet page.", 13.0, c(pal.text_2)))
                    .child(self.mono("use + New task above to add the first one", 8.0, c(pal.text_3))),
            );
        }

        let header = self.section_title(
            if brass { "Today's entries" } else { "Today" },
            if brass { "What is kept" } else { "The day, in tasks" },
            format!("{open} open · {settled} settled"),
        );

        let card = self
            .panel()
            .p(px(if brass { 18. } else { 20. }))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(header)
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(6.))
                            .cursor_pointer()
                            .child(self.mono(
                                "View all",
                                if brass { 8. } else { 9. },
                                c(pal.accent),
                            ))
                            .child(icons::icon("arrow", 11.0, c(pal.accent)))
                            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| this.go(Page::Tasks, cx))),
                    ),
            )
            .child(div().mt(px(if brass { 12. } else { 14. })).child(list));

        // footnote strip
        let strip = self.card().p(px(if brass { 14. } else { 16. })).child(
            div()
                .flex()
                .items_center()
                .gap(px(12.))
                .child(
                    div()
                        .relative()
                        .w(px(40.))
                        .h(px(40.))
                        .flex_shrink_0()
                        .child(charts::ring(
                            40.0,
                            if brass { 3. } else { 5. },
                            self.mood_avg(7) / 6.0,
                            c(pal.surface_2),
                            c(pal.accent),
                        )),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .child(
                            self.t(
                                if brass { "The week, felt" } else { "Seven days of feeling" },
                                12.0,
                                c(pal.text),
                            )
                            .font_weight(FontWeight::MEDIUM),
                        )
                        .child(self.mono(
                            format!(
                                "avg mood {:.1} / 6 · {} day streak",
                                self.mood_avg(7),
                                self.mood_streak()
                            ),
                            if brass { 7.5 } else { 8.5 },
                            c(pal.text_3),
                        )),
                )
                .child(div().flex_1())
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(5.))
                        .cursor_pointer()
                        .child(self.mono(
                            "log today",
                            if brass { 8. } else { 9. },
                            c(pal.accent),
                        ))
                        .child(icons::icon("arrow", 11.0, c(pal.accent)))
                        .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| this.go(Page::Mood, cx))),
                ),
        );

        // agenda: dated open tasks due now or in the next week
        let agenda = self.agenda_tasks();
        let overdue_count = agenda
            .iter()
            .filter(|task| task.due_date.as_str() < chrono::Local::now().date_naive().format("%Y-%m-%d").to_string().as_str())
            .count();
        let mut agenda_list = div().flex().flex_col();
        for task in agenda.iter().take(8) {
            let id = task.id;
            agenda_list = agenda_list.child(self.task_row(task, 0, window, cx));
            if self.picker == Some(id) {
                agenda_list = agenda_list.child(self.status_chooser(id, 0, cx));
            }
        }
        if agenda.is_empty() {
            agenda_list = agenda_list.child(
                div()
                    .py(px(14.))
                    .flex()
                    .flex_col()
                    .items_center()
                    .child(self.t("Nothing dated in the next seven days.", 12.0, c(pal.text_2)))
                    .child(self.mono(
                        "ADD A DUE DATE IN THE TASK EDITOR OR TYPE due:tomorrow IN QUICK CAPTURE",
                        7.5,
                        c(pal.text_3),
                    )),
            );
        } else if agenda.len() > 8 {
            agenda_list = agenda_list.child(
                div()
                    .pt(px(8.))
                    .pl(px(26.))
                    .cursor_pointer()
                    .child(self.mono(
                        format!("+{} more dated — view all tasks", agenda.len() - 8),
                        if brass { 7.2 } else { 8.2 },
                        c(pal.accent),
                    ))
                    .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                        this.go(Page::Tasks, cx)
                    })),
            );
        }
        let agenda_card = self
            .panel()
            .p(px(if brass { 18. } else { 20. }))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(self.section_title(
                        if brass { "Agenda" } else { "Agenda" },
                        if brass { "What is coming" } else { "Due now and next" },
                        format!(
                            "{} overdue · {} due within 7 days",
                            overdue_count,
                            agenda.len()
                        ),
                    ))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(6.))
                            .cursor_pointer()
                            .child(self.mono(
                                "New dated task",
                                if brass { 8. } else { 9. },
                                c(pal.accent),
                            ))
                            .child(icons::icon("calendar", 11.0, c(pal.accent)))
                            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, window, cx| {
                                this.open_new_task(window, cx)
                            })),
                    ),
            )
            .child(div().mt(px(if brass { 10. } else { 12. })).child(agenda_list));

        div()
            .flex()
            .flex_col()
            .gap(px(if brass { 16. } else { 16. }))
            .child(hero)
            .child(stats)
            .child(card)
            .child(agenda_card)
            .child(strip)
            .into_any_element()
    }
}
