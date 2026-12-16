//! Habits: custom units, gentle rings, weekly rhythm.

use gpui_kit::prelude::*;
use crate::app::habit_tone;
use crate::charts;
use crate::icons;
use crate::model::Habit;
use crate::state::*;
use crate::text_input::{TextCallbacks, TextField};
use crate::theme::{a, c};
use gpui_kit::*;

impl Lattice {
    pub(crate) fn view_habits(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        let active_day = self.habit_active_day();
        let is_today = self.habit_active_is_today();
        let done = self.habits_done_for_day(&active_day);
        let total = self.root_habit_count();
        let rhythm = self.week_rhythm_for_day(&active_day);
        let kicker = if is_today {
            "Habits · any unit you like".to_string()
        } else {
            format!(
                "Habits · logging for {}",
                self.habit_calendar_anchor_date()
                    .format("%A %-d %B %Y")
            )
        };
        let count_label = if is_today {
            format!("{done}/{total} TODAY")
        } else {
            format!(
                "{done}/{total} · {}",
                self.habit_calendar_anchor_date()
                    .format("%a %-d %b %Y")
                    .to_string()
                    .to_uppercase()
            )
        };

        let head = div()
            .flex()
            .items_end()
            .justify_between()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(5.))
                    .child(self.mono(
                        kicker,
                        if brass { 7.5 } else { 9.0 },
                        c(pal.text_3),
                    ))
                    .child(
                        self.t(
                            if brass {
                                "Small things, kept."
                            } else {
                                "The kind of repetition that grows things."
                            },
                            if brass { 34. } else { 28. },
                            c(pal.text),
                        )
                        .font_family(if brass { self.serif() } else { self.sans() })
                        .font_weight(if brass {
                            FontWeight::LIGHT
                        } else {
                            FontWeight::BOLD
                        })
                        .line_height(px(if brass { 38. } else { 33. })),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_baseline()
                    .gap(px(8.))
                    .pb(px(4.))
                    .child(
                        self.t(
                            format!("{:.0}%", rhythm * 100.0),
                            if brass { 26. } else { 24. },
                            c(pal.text),
                        )
                        .font_family(if brass { self.serif() } else { self.sans() })
                        .line_height(px(26.)),
                    )
                    .child(self.mono(
                        count_label,
                        if brass { 8. } else { 9. },
                        c(pal.text_3),
                    )),
            );

        // cards
        let habits: Vec<Habit> = self.root_habits();
        let mut grid = div().flex().flex_col().gap(px(if brass { 12. } else { 14. }));
        for pair in habits.chunks(2) {
            let mut row = div().flex().gap(px(if brass { 12. } else { 14. }));
            for habit in pair {
                row = row.child(self.habit_card(habit, window, cx));
            }
            if pair.len() == 1 {
                row = row.child(div().flex_1());
            }
            grid = grid.child(row);
        }

        div()
            .flex()
            .flex_col()
            .gap(px(if brass { 16. } else { 16. }))
            .child(head)
            .child(self.habit_week_calendar(window, cx))
            .child(grid)
            .child(self.habit_month_card())
            .into_any_element()
    }

    /// The week calendar: seven day cells per habit. Click any cell to edit
    /// that habit on that day; the arrows move back through previous weeks.
    fn habit_week_calendar(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        let habits = self.root_habits();
        let anchor = self.habit_calendar_anchor_date();
        let week = self.habit_calendar_week.max(0);
        let selected_edit = self.habit_calendar_edit.clone();

        let days: Vec<(String, String, String, bool)> = (0..7)
            .rev()
            .map(|i| {
                let offset = week * 7 + i;
                let date = anchor - chrono::Duration::days(offset);
                (
                    date.format("%Y-%m-%d").to_string(),
                    date.format("%a")
                        .to_string()
                        .chars()
                        .next()
                        .unwrap_or('·')
                        .to_string(),
                    date.format("%-d %b").to_string(),
                    offset == 0,
                )
            })
            .collect();

        let mut header = div()
            .flex()
            .items_center()
            .gap(px(6.))
            .child(div().w(px(if brass { 100. } else { 112. })).flex_shrink_0());
        for (_, weekday, day, today) in &days {
            header = header.child(
                div()
                    .flex()
                    .flex_1()
                    .min_w(px(0.))
                    .flex()
                    .flex_col()
                    .items_center()
                    .child(self.mono(
                        weekday.clone(),
                        if brass { 6.5 } else { 7.5 },
                        if *today { c(pal.accent) } else { c(pal.text_3) },
                    ))
                    .child(self.mono(
                        day.clone(),
                        if brass { 8. } else { 9. },
                        if *today { c(pal.accent) } else { c(pal.text_2) },
                    )),
            );
        }

        let mut rows = div().flex().flex_col().gap(px(5.));
        for habit in &habits {
            let tone = habit_tone(&pal, &habit.tone);
            let hid = habit.id;
            let mut cells = div().flex().flex_1().min_w(px(0.)).gap(px(6.));
            for (day, _, _, today) in &days {
                let amount = self.habit_day_value(habit.id, day);
                let ratio = self.habit_day_ratio(habit.id, day);
                let goal_here = self.habit_day_goal_value(habit.id);
                let is_checklist = habit.mode == "checklist";
                let selected = selected_edit
                    .as_ref()
                    .map(|(edit_id, edit_day)| *edit_id == hid && edit_day == day)
                    .unwrap_or(false);
                let mut cell = div()
                    .flex()
                    .flex_1()
                    .min_w(px(0.))
                    .h(px(if brass { 26. } else { 30. }))
                    .items_center()
                    .justify_center()
                    .rounded(px(if brass { 0. } else { 7. }))
                    .border_1()
                    .border_color(if selected {
                        c(pal.accent)
                    } else if *today {
                        if ratio >= 1.0 { tone } else { a(pal.accent, 0.55) }
                    } else if ratio > 0.0 {
                        a(0x000000, 0.0)
                    } else {
                        a(pal.line, 0.75)
                    })
                    .bg(if ratio >= 1.0 {
                        tone
                    } else if ratio > 0.0 {
                        tone.opacity(if brass { 0.20 } else { 0.26 })
                    } else if brass {
                        a(0xFFFFFF, 0.03)
                    } else {
                        c(pal.surface_2)
                    })
                    .cursor_pointer()
                    .hover(move |s| s.border_color(a(pal.accent, 0.7)))
                    .child(self.mono(
                        if amount > 0.0 {
                            if is_checklist {
                                format!("{}/{}", trim_num(amount), trim_num(goal_here))
                            } else {
                                trim_num(amount)
                            }
                        } else {
                            String::new()
                        },
                        if brass { 6.5 } else { 7.5 },
                        if ratio >= 1.0 {
                            c(pal.bg)
                        } else {
                            c(pal.text_2)
                        },
                    ));
                let day_key = day.clone();
                cell = cell.on_mouse_down(MouseButton::Left, cx.listener(
                    move |this, _, window, cx| {
                        cx.stop_propagation();
                        this.open_habit_calendar_editor(hid, day_key.clone(), window, cx);
                    },
                ));
                cells = cells.child(cell);
            }

            rows = rows.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .child(
                        div()
                            .w(px(if brass { 100. } else { 112. }))
                            .flex_shrink_0()
                            .flex()
                            .items_center()
                            .gap(px(6.))
                            .child(
                                div()
                                    .w(px(6.))
                                    .h(px(6.))
                                    .rounded(px(3.))
                                    .bg(tone),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .min_w(px(0.))
                                    .child(self.t(
                                        habit.name.clone(),
                                        if brass { 10.5 } else { 11. },
                                        c(pal.text),
                                    ))
                                    .text_ellipsis(),
                            ),
                    )
                    .child(cells),
            );
        }

        let older_btn = div()
            .flex()
            .items_center()
            .justify_center()
            .w(px(22.))
            .h(px(22.))
            .rounded(px(if brass { 0. } else { 6. }))
            .border_1()
            .border_color(a(pal.line, 0.9))
            .cursor_pointer()
            .hover(move |s| s.bg(a(pal.accent, 0.10)))
            .child(icons::icon("arrow-left", 10.0, c(pal.text_2)))
            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                this.shift_habit_calendar_week(1, cx)
            }));
        let newer_btn = div()
            .flex()
            .items_center()
            .justify_center()
            .w(px(22.))
            .h(px(22.))
            .rounded(px(if brass { 0. } else { 6. }))
            .border_1()
            .border_color(a(pal.line, 0.9))
            .when(week > 0, |d| {
                d.cursor_pointer().hover(move |s| s.bg(a(pal.accent, 0.10)))
            })
            .child(icons::icon(
                "arrow-right",
                10.0,
                if week > 0 { c(pal.text_2) } else { a(pal.text_3, 0.35) },
            ))
            .when(week > 0, |d| {
                d.on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                    this.shift_habit_calendar_week(-1, cx)
                }))
            });
        let range_label = if week == 0 {
            if anchor == chrono::Local::now().date_naive() {
                "THIS WEEK".to_string()
            } else {
                "SELECTED WEEK".to_string()
            }
        } else {
            format!("{week} WK{} BACK", if week == 1 { "" } else { "S" })
        };
        let week_end = anchor - chrono::Duration::days(week * 7);
        let week_year = week_end.format("%Y").to_string();
        let nav = div()
            .flex()
            .items_center()
            .gap(px(7.))
            .child(older_btn)
            .child(self.mono(
                week_year,
                if brass { 7.2 } else { 8.2 },
                c(pal.accent),
            ))
            .child(self.mono(
                range_label,
                if brass { 6.5 } else { 7.5 },
                c(pal.text_2),
            ))
            .child(newer_btn);

        let editor = if let Some((hid, day)) = selected_edit {
            if let Some(habit) = self.habits.iter().find(|h| h.id == hid).cloned() {
                self.habit_calendar_edit_panel(&habit, &day, window, cx)
            } else {
                div().into_any_element()
            }
        } else {
            div().into_any_element()
        };

        self.card()
            .p(px(if brass { 14. } else { 15. }))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(10.))
                    .mb(px(10.))
                    .child(
                        self.t(
                            if brass { "The calendar" } else { "This week, in cells" },
                            if brass { 15. } else { 14. },
                            c(pal.text),
                        )
                        .font_family(if brass { self.serif() } else { self.sans() })
                        .font_weight(if brass {
                            FontWeight::NORMAL
                        } else {
                            FontWeight::SEMIBOLD
                        }),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(10.))
                            .child(self.mono(
                                "CLICK A CELL TO EDIT THAT DAY",
                                if brass { 6.2 } else { 7.2 },
                                c(pal.text_3),
                            ))
                            .child(nav),
                    ),
            )
            .child(header)
            .child(div().mt(px(8.)).child(editor).child(rows))
            .into_any_element()
    }

    fn habit_calendar_edit_panel(
        &mut self,
        habit: &Habit,
        day: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        let children = self.habit_children(habit.id);
        let is_group = !children.is_empty() || habit.mode == "checklist";
        let is_boolean = habit.mode == "boolean";
        let mut row = div()
            .flex()
            .items_center()
            .flex_wrap()
            .gap(px(8.))
            .w_full()
            .p(px(10.))
            .mb(px(9.))
            .rounded(px(if brass { 1. } else { 10. }))
            .border_1()
            .border_color(a(pal.accent, 0.42))
            .bg(a(pal.accent, if brass { 0.08 } else { 0.06 }))
            .child(icons::icon("calendar", 11.0, c(pal.accent)))
            .child(self.mono(
                format!("EDIT · {day}"),
                if brass { 6.8 } else { 7.6 },
                c(pal.accent),
            ))
            .child(
                self.t(
                    if brass {
                        habit.name.clone()
                    } else {
                        format!("{} — {}", habit.name, day)
                    },
                    if brass { 12. } else { 12.5 },
                    c(pal.text),
                )
                .font_weight(FontWeight::SEMIBOLD),
            )
            .child(div().flex_1());

        if is_group || is_boolean {
            let done_label = if is_boolean {
                "MARK DONE"
            } else {
                "TICK ALL"
            };
            row = row
                .child(
                    div()
                        .px(px(10.))
                        .py(px(5.))
                        .rounded(px(if brass { 1. } else { 999. }))
                        .bg(c(pal.accent))
                        .cursor_pointer()
                        .hover(move |s| s.bg(c(pal.accent_2)))
                        .child(self.mono(
                            done_label,
                            if brass { 6.8 } else { 7.6 },
                            c(pal.on_accent),
                        ))
                        .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                            this.set_habit_calendar_done(true, cx)
                        })),
                )
                .child(
                    div()
                        .px(px(10.))
                        .py(px(5.))
                        .rounded(px(if brass { 1. } else { 999. }))
                        .border_1()
                        .border_color(a(pal.line_2, 1.0))
                        .cursor_pointer()
                        .hover(move |s| s.bg(a(pal.text, 0.05)))
                        .child(self.mono(
                            "CLEAR",
                            if brass { 6.8 } else { 7.6 },
                            c(pal.text_2),
                        ))
                        .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                            this.set_habit_calendar_done(false, cx)
                        })),
                );
        } else {
            let focus = self.habit_calendar_focus.clone();
            let focused = focus.is_focused(window);
            let draft = self.habit_calendar_value.clone();
            let input = TextField::new(
                "habit.calendar.value",
                draft,
                "0",
                focus,
                focused,
                self.mono_font(),
                if brass { 14. } else { 15. },
                c(pal.text),
                c(pal.text_3),
                c(pal.accent),
                a(pal.accent, 0.22),
            )
            .filter(|ch| ch.is_ascii_digit() || ch == '.' || ch == ',')
            .max_chars(12);
            let callbacks = TextCallbacks::change(|this, text| {
                this.habit_calendar_value = text;
            })
            .on_enter(|this, _, cx| this.commit_habit_calendar_value(cx))
            .on_tab(|this, _, _, cx| this.commit_habit_calendar_value(cx))
            .on_escape(|this, _, cx| this.close_habit_calendar_editor(cx));
            let field = self.text_input(input, callbacks, cx);
            row = row
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(5.))
                        .w(px(116.))
                        .h(px(32.))
                        .px(px(8.))
                        .rounded(px(if brass { 1. } else { 8. }))
                        .border_1()
                        .border_color(if focused {
                            c(pal.accent)
                        } else {
                            a(pal.line_2, 1.0)
                        })
                        .bg(if brass { c(pal.surface_2) } else { c(pal.surface) })
                        .cursor_text()
                        .child(div().flex_1().min_w(px(0.)).child(field))
                        .child(self.mono(
                            habit.unit.clone(),
                            if brass { 7. } else { 7.8 },
                            c(pal.text_3),
                        )),
                )
                .child(
                    div()
                        .px(px(11.))
                        .py(px(6.))
                        .rounded(px(if brass { 1. } else { 999. }))
                        .bg(c(pal.accent))
                        .cursor_pointer()
                        .hover(move |s| s.bg(c(pal.accent_2)))
                        .child(self.mono("SET", if brass { 7. } else { 7.8 }, c(pal.on_accent)))
                        .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                            this.commit_habit_calendar_value(cx)
                        })),
                )
                .child(
                    div()
                        .px(px(10.))
                        .py(px(6.))
                        .rounded(px(if brass { 1. } else { 999. }))
                        .border_1()
                        .border_color(a(pal.line_2, 1.0))
                        .cursor_pointer()
                        .hover(move |s| s.bg(a(pal.text, 0.05)))
                        .child(self.mono("CLEAR", if brass { 7. } else { 7.8 }, c(pal.text_2)))
                        .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                            this.habit_calendar_value = "0".into();
                            this.commit_habit_calendar_value(cx)
                        })),
                );
        }

        row = row.child(
            div()
                .flex()
                .items_center()
                .justify_center()
                .w(px(24.))
                .h(px(24.))
                .rounded(px(if brass { 1. } else { 6. }))
                .cursor_pointer()
                .hover(move |s| s.bg(a(pal.text, 0.06)))
                .child(icons::icon("x", 10.0, c(pal.text_3)))
                .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                    this.close_habit_calendar_editor(cx)
                })),
        );
        row.into_any_element()
    }

    /// A 30-day, per-habit consistency strip.
    fn habit_month_card(&mut self) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        let habits: Vec<Habit> = self.root_habits();
        let cell_h = if brass { 13. } else { 14. };

        let mut rows = div()
            .flex()
            .flex_col()
            .gap(px(if brass { 9. } else { 10. }));
        let mut overall = 0.0f32;

        for habit in &habits {
            let month = self.habit_month(habit.id);
            let tone = habit_tone(&pal, &habit.tone);
            let mut cells = div()
                .flex()
                .flex_1()
                .min_w(px(0.))
                .gap(px(3.));
            let mut sum = 0.0f32;
            let last = month.len().saturating_sub(1);

            for (i, v) in month.iter().enumerate() {
                let f = (*v).clamp(0.0, 1.0);
                sum += f;
                let cell = if f <= 0.001 {
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .h(px(cell_h))
                        .rounded(px(if brass { 0. } else { 3. }))
                        .bg(if brass {
                            a(0xFFFFFF, 0.045)
                        } else {
                            c(pal.surface_2)
                        })
                } else {
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .h(px(cell_h))
                        .rounded(px(if brass { 0. } else { 3. }))
                        .bg(tone.opacity(0.22 + 0.68 * f))
                };
                let cell = if i == last {
                    cell.border_1().border_color(c(pal.text_3))
                } else {
                    cell
                };
                cells = cells.child(cell);
            }

            let pct = sum / month.len().max(1) as f32;
            overall += pct;

            rows = rows.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(if brass { 14. } else { 12. }))
                    .child(
                        div()
                            .w(px(if brass { 82. } else { 92. }))
                            .flex_shrink_0()
                            .child(self.t(
                                habit.name.clone(),
                                if brass { 11.5 } else { 12. },
                                c(pal.text),
                            )),
                    )
                    .child(cells)
                    .child(
                        div()
                            .w(px(36.))
                            .flex_shrink_0()
                            .child(self.mono(
                                format!("{:.0}%", pct * 100.0),
                                if brass { 8. } else { 8.5 },
                                c(pal.text_3),
                            )),
                    ),
            );
        }

        let avg = overall / habits.len().max(1) as f32;

        self.card()
            .p(px(if brass { 16. } else { 17. }))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .mb(px(if brass { 12. } else { 13. }))
                    .child(self.mono(
                        "LAST 30 DAYS · CONSISTENCY",
                        if brass { 7. } else { 8. },
                        if brass {
                            c(pal.accent_dim)
                        } else {
                            c(pal.text_3)
                        },
                    ))
                    .child(self.mono(
                        format!("{:.0}% AVERAGE · EACH CELL = ONE DAY", avg * 100.0),
                        if brass { 7. } else { 8. },
                        c(pal.text_3),
                    )),
            )
            .child(rows)
            .into_any_element()
    }

    fn habit_card(&mut self, habit: &Habit, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        let id = habit.id;
        let is_checklist = habit.mode == "checklist";
        let is_boolean = habit.mode == "boolean";
        let today = self.habit_active_day();
        let amount = self.habit_day_value(id, &today);
        let day_goal = self.habit_day_goal_value(id);
        let pct = self.habit_day_ratio(id, &today);
        let tone = habit_tone(&pal, &habit.tone);
        let week = self.habit_week_for(id, &today);
        let kept = self.habit_days_kept(id);
        let complete = pct >= 0.999;
        let children = self.habit_children(id);

        let habit_reminders = self.reminders_for("habit", id);
        let reminder_label = if habit_reminders.is_empty() {
            String::new()
        } else if habit_reminders.len() == 1 {
            habit_reminders[0].at.clone()
        } else {
            format!("{} +{}", habit_reminders[0].at, habit_reminders.len() - 1)
        };
        let ring_size = if brass { 58. } else { 60. };
        let ring = div()
            .relative()
            .w(px(ring_size))
            .h(px(ring_size))
            .flex_shrink_0()
            .child(charts::ring(
                ring_size,
                if brass { 3. } else { 6. },
                pct,
                c(pal.surface_2),
                tone,
            ))
            .child(
                div()
                    .absolute()
                    .top(px(0.))
                    .left(px(0.))
                    .size_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(if complete {
                        icons::icon("check", 18.0, tone).into_any_element()
                    } else {
                        self.mono(
                            format!("{:.0}", pct * 100.0),
                            if brass { 13. } else { 13. },
                            c(pal.text),
                        )
                        .into_any_element()
                    }),
            );

        let step = habit.step.max(0.1);
        let minus = div()
            .flex()
            .items_center()
            .justify_center()
            .w(px(if brass { 26. } else { 28. }))
            .h(px(if brass { 26. } else { 28. }))
            .rounded(px(if brass { 1. } else { 999. }))
            .border_1()
            .border_color(c(pal.line_2))
            .cursor_pointer()
            .child(icons::icon("minus", 11.0, c(pal.text_2)))
            .hover(move |s| s.bg(a(pal.plum, 0.08)))
            .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                cx.stop_propagation();
                this.bump_habit(id, -step, cx)
            }));

        let plus = div()
            .flex()
            .items_center()
            .justify_center()
            .w(px(if brass { 26. } else { 28. }))
            .h(px(if brass { 26. } else { 28. }))
            .rounded(px(if brass { 1. } else { 999. }))
            .bg(if complete { tone } else { c(pal.accent) })
            .cursor_pointer()
            .child(icons::icon("plus", 11.0, c(pal.on_accent)))
            .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                cx.stop_propagation();
                this.bump_habit(id, step, cx)
            }));

        let action = if is_checklist {
            div()
                .flex()
                .items_center()
                .gap(px(5.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(5.))
                        .h(px(if brass { 26. } else { 28. }))
                        .px(px(9.))
                        .rounded(px(if brass { 1. } else { 999. }))
                        .border_1()
                        .border_color(if complete { tone } else { c(pal.line_2) })
                        .bg(if complete {
                            tone.opacity(if brass { 0.14 } else { 0.14 })
                        } else {
                            a(0x000000, 0.0)
                        })
                        .cursor_pointer()
                        .hover(move |s| s.bg(a(pal.accent, 0.10)))
                        .child(icons::icon("check", 10.0, tone))
                        .child(self.mono(
                            if complete { "CLEAR ALL" } else { "TICK ALL" },
                            if brass { 6.2 } else { 7.2 },
                            tone,
                        ))
                        .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                            cx.stop_propagation();
                            this.toggle_habit_node(id, cx)
                        })),
                )
        } else if is_boolean {
            div()
                .flex()
                .items_center()
                .justify_center()
                .gap(px(5.))
                .h(px(if brass { 26. } else { 28. }))
                .px(px(10.))
                .rounded(px(if brass { 1. } else { 999. }))
                .border_1()
                .border_color(if complete { tone } else { c(pal.line_2) })
                .bg(if complete {
                    tone.opacity(if brass { 0.16 } else { 0.14 })
                } else {
                    a(0x000000, 0.0)
                })
                .cursor_pointer()
                .hover(move |s| s.bg(a(pal.accent, 0.10)))
                .child(icons::icon("check", 10.0, tone))
                .child(self.mono(
                    if complete { "DONE · TAP TO UNDO" } else { "MARK DONE" },
                    if brass { 6.2 } else { 7.2 },
                    tone,
                ))
                .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                    cx.stop_propagation();
                    this.toggle_habit_node(id, cx)
                }))
        } else {
            div().flex().items_center().gap(px(5.)).child(minus).child(plus)
        };

        let values: Vec<f32> = week.iter().map(|v| v.clamp(0.0, 1.0)).collect();
        let bars = charts::bars(
            values.clone(),
            if brass { 26. } else { 30. },
            if brass {
                c(pal.line_2)
            } else {
                c(pal.surface_2)
            },
            tone,
            Some(values.len().saturating_sub(1)),
            if brass { 0. } else { 3. },
        );

        let mut title_col = div().flex().flex_col().gap(px(4.)).min_w(px(0.));
        if let Some(category) = self.category(habit.category_id).cloned() {
            title_col = title_col.child(self.category_badge(&category));
        }
        title_col = title_col.child(
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .child(
                    self.t(habit.name.clone(), if brass { 14. } else { 13.5 }, c(pal.text))
                        .font_family(if brass { self.serif() } else { self.sans() })
                        .font_weight(if brass {
                            FontWeight::NORMAL
                        } else {
                            FontWeight::SEMIBOLD
                        })
                        .text_ellipsis(),
                )
                .when(is_checklist, |d| {
                    d.child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(3.))
                            .px(px(5.))
                            .py(px(1.))
                            .rounded(px(if brass { 0. } else { 999. }))
                            .bg(tone.opacity(if brass { 0.12 } else { 0.12 }))
                            .child(icons::icon("list", 8.0, tone))
                            .child(self.mono("CHECKLIST", if brass { 5.8 } else { 6.6 }, tone)),
                    )
                })
                .when(is_boolean, |d| {
                    d.child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(3.))
                            .px(px(5.))
                            .py(px(1.))
                            .rounded(px(if brass { 0. } else { 999. }))
                            .bg(tone.opacity(if brass { 0.12 } else { 0.12 }))
                            .child(icons::icon("check", 8.0, tone))
                            .child(self.mono("YES / NO", if brass { 5.8 } else { 6.6 }, tone)),
                    )
                }),
        );

        let mut body = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w(px(0.))
            .gap(px(if brass { 9. } else { 10. }))
            .child(
                div()
                    .flex()
                    .items_baseline()
                    .justify_between()
                    .child(title_col)
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(7.))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(3.))
                                    .when(!reminder_label.is_empty(), |d| {
                                        d.child(icons::icon("clock", 9.0, c(pal.teal)))
                                    })
                                    .when(!reminder_label.is_empty(), |d| {
                                        d.child(self.mono(
                                            reminder_label.clone(),
                                            if brass { 6.5 } else { 7.5 },
                                            c(pal.teal),
                                        ))
                                    }),
                            )
                            .child(self.mono(
                                format!("{kept} days kept"),
                                if brass { 7. } else { 8. },
                                c(pal.text_3),
                            ))
                            .child(self.mention_copy_button("habit", id, cx))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .h(px(22.))
                                    .px(px(7.))
                                    .rounded(px(if brass { 0. } else { 999. }))
                                    .border_1()
                                    .border_color(a(pal.line, 0.9))
                                    .cursor_pointer()
                                    .hover(move |s| s.bg(a(pal.accent, 0.09)).border_color(c(pal.accent)))
                                    .child(self.mono(
                                        "EDIT",
                                        if brass { 6.5 } else { 7.5 },
                                        c(pal.text_2),
                                    ))
                                    .on_mouse_down(MouseButton::Left, cx.listener(
                                        move |this, _, window, cx| {
                                            cx.stop_propagation();
                                            this.open_habit_editor(id, window, cx)
                                        },
                                    )),
                            ),
                    ),
            )
            .child({
                let mut amount_row = div().flex().items_center().gap(px(6.));
                if is_checklist {
                    amount_row = amount_row.child(
                        self.t(trim_num(amount), if brass { 19. } else { 17. }, c(pal.text))
                            .font_family(self.mono_font())
                            .line_height(px(20.)),
                    );
                } else if is_boolean {
                    amount_row = amount_row.child(
                        self.t(
                            if amount >= 0.5 { "Done today" } else { "Not done yet" },
                            if brass { 15. } else { 13. },
                            if amount >= 0.5 { tone } else { c(pal.text_2) },
                        )
                        .font_weight(FontWeight::MEDIUM),
                    );
                } else {
                    let value_focus = if let Some(focus) = self.habit_value_focuses.get(&id).cloned() {
                        focus
                    } else {
                        let focus = cx.focus_handle();
                        let sub = cx.on_focus_out(&focus, window, move |this: &mut Self, _, _, cx| {
                            if this.habit_value_draft.contains_key(&id) {
                                this.commit_habit_value(id, cx);
                            }
                        });
                        self.habit_value_focuses.insert(id, focus.clone());
                        self.habit_value_subs.insert(id, sub);
                        focus
                    };
                    let value_focused = value_focus.is_focused(window);
                    let draft = self
                        .habit_value_draft
                        .get(&id)
                        .cloned()
                        .unwrap_or_else(|| trim_num(amount));
                    let value_input = TextField::new(
                        format!("habit.value.{id}"),
                        draft,
                        "0",
                        value_focus,
                        value_focused,
                        self.mono_font(),
                        if brass { 17. } else { 18. },
                        c(pal.text),
                        c(pal.text_3),
                        c(pal.accent),
                        a(pal.accent, 0.22),
                    )
                    .weight(FontWeight::MEDIUM)
                    .filter(|ch| ch.is_ascii_digit() || ch == '.' || ch == ',')
                    .max_chars(12);
                    let callbacks = TextCallbacks::change(move |this, text| {
                        this.habit_value_draft.insert(id, text);
                    })
                    .on_enter(move |this, _, cx| this.commit_habit_value(id, cx))
                    .on_escape(move |this, _, cx| this.cancel_habit_value(id, cx))
                    .on_blur(move |this, _, cx| this.commit_habit_value(id, cx))
                    .on_tab(move |this, backward, window, cx| {
                        this.commit_habit_value(id, cx);
                        if backward {
                            window.focus_prev(cx);
                        } else {
                            window.focus_next(cx);
                        }
                    });
                    amount_row = amount_row.child(
                        div()
                            .flex()
                            .items_center()
                            .w(px(if brass { 78. } else { 84. }))
                            .px(px(7.))
                            .py(px(2.))
                            .rounded(px(if brass { 1. } else { 8. }))
                            .border_1()
                            .border_color(if value_focused {
                                c(pal.accent)
                            } else {
                                a(pal.line, 0.85)
                            })
                            .bg(if brass {
                                a(0xFFFFFF, 0.02)
                            } else {
                                c(pal.bg_soft)
                            })
                            .cursor_text()
                            .child(self.text_input(value_input, callbacks, cx)),
                    );
                }
                if !is_boolean {
                    amount_row = amount_row.child(self.mono(
                        if is_checklist {
                            format!("/ {} items", trim_num(day_goal))
                        } else {
                            format!("/ {} {}", trim_num(day_goal), habit.unit)
                        },
                        if brass { 8.5 } else { 9.5 },
                        c(pal.text_3),
                    ));
                }
                amount_row
            });

        if is_checklist {
            if children.is_empty() {
                body = body.child(self.mono(
                    "NO ITEMS YET · EDIT TO ADD THE FIRST ONE",
                    if brass { 6.2 } else { 7.2 },
                    c(pal.text_3),
                ));
            } else {
                let mut checklist = div().flex().flex_col().gap(px(2.));
                for child in children {
                    checklist = checklist.child(self.checklist_card_node(&child, 0, tone, cx));
                }
                body = body.child(checklist);
            }
        }

        body = body.child(
            div()
                .flex()
                .items_end()
                .justify_between()
                .child(div().w(px(if brass { 96. } else { 108. })).child(bars))
                .child(action),
        );

        let card = self
            .card()
            .flex_1()
            .min_w(px(0.))
            .p(px(if brass { 14. } else { 16. }))
            .child(
                div()
                    .flex()
                    .items_start()
                    .gap(px(if brass { 14. } else { 13. }))
                    .child(ring)
                    .child(body),
            );

        if is_checklist {
            card.into_any_element()
        } else if is_boolean {
            card.cursor_pointer()
                .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                    this.toggle_habit_node(id, cx)
                }))
                .into_any_element()
        } else {
            // clicking the card body also increments, keeping it forgiving
            card.cursor_pointer()
                .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                    this.bump_habit(id, step, cx)
                }))
                .into_any_element()
        }
    }

    fn checklist_card_node(
        &mut self,
        habit: &Habit,
        depth: usize,
        inherited_tone: Hsla,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        let today = self.habit_active_day();
        let tone = if habit.tone.trim().is_empty() {
            inherited_tone
        } else {
            habit_tone(&pal, &habit.tone)
        };
        let done = self.habit_day_ratio(habit.id, &today) >= 0.999;
        let children = self.habit_children(habit.id);
        let value = self.habit_day_value(habit.id, &today);
        let goal = self.habit_day_goal_value(habit.id);
        let is_group = !children.is_empty() || habit.mode == "checklist";
        let summary = if children.is_empty() && habit.mode != "checklist" && habit.unit != "done" {
            format!("{} / {} {}", trim_num(value), trim_num(goal), habit.unit)
        } else if is_group {
            format!(
                "{} {}",
                children.len(),
                if children.len() == 1 { "item" } else { "items" }
            )
        } else {
            String::new()
        };
        let id = habit.id;
        let mut col = div().flex().flex_col().gap(px(1.));
        let mut checkbox = div()
            .flex()
            .items_center()
            .justify_center()
            .w(px(16.))
            .h(px(16.))
            .flex_shrink_0()
            .rounded(px(if brass { 0. } else { 5. }))
            .border_1()
            .border_color(if done { tone } else { a(pal.text_3, 0.55) })
            .bg(if done {
                tone
            } else {
                a(0x000000, 0.0)
            });
        if done {
            checkbox = checkbox.child(icons::icon("check", 9.0, c(pal.bg)));
        }
        if children.is_empty() && habit.mode != "checklist" && habit.unit == "done" && value <= 0.0 {
            checkbox = checkbox.child(div().w(px(4.)).h(px(4.)).rounded(px(2.)).bg(a(pal.text_3, 0.4)));
        }
        let row = div()
            .flex()
            .items_center()
            .gap(px(6.))
            .pl(px(depth as f32 * 16.))
            .py(px(2.5))
            .rounded(px(if brass { 0. } else { 6. }))
            .cursor_pointer()
            .hover(move |s| s.bg(a(pal.accent, 0.06)))
            .child(checkbox)
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .child(
                        self.t(
                            habit.name.clone(),
                            if brass { 10.5 } else { 11.5 },
                            if done { c(pal.text_3) } else { c(pal.text) },
                        )
                        .when(done, |d| d.line_through())
                        .text_ellipsis(),
                    ),
            )
            .when(!summary.is_empty(), |d| {
                d.child(self.mono(
                    summary,
                    if brass { 6.0 } else { 7.0 },
                    c(pal.text_3),
                ))
            })
            .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                cx.stop_propagation();
                this.toggle_habit_node(id, cx)
            }));
        col = col.child(row);
        for child in children {
            col = col.child(self.checklist_card_node(&child, depth + 1, tone, cx));
        }
        col.into_any_element()
    }
}
