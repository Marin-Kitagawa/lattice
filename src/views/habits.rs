//! Habits: custom units, gentle rings, weekly rhythm.

use gpui_kit::prelude::*;
use crate::app::habit_tone;
use crate::charts;
use crate::icons;
use crate::model::Habit;
use crate::state::*;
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
        let done = self.habits_done_today();
        let total = self.habits.len();
        let rhythm = self.week_rhythm();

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
                        "Habits · any unit you like",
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
                        format!("{done}/{total} TODAY"),
                        if brass { 8. } else { 9. },
                        c(pal.text_3),
                    )),
            );

        // cards
        let habits: Vec<Habit> = self.habits.clone();
        let mut grid = div().flex().flex_col().gap(px(if brass { 12. } else { 14. }));
        for pair in habits.chunks(2) {
            let mut row = div().flex().gap(px(if brass { 12. } else { 14. }));
            for habit in pair {
                row = row.child(self.habit_card(habit, cx));
            }
            if pair.len() == 1 {
                row = row.child(div().flex_1());
            }
            grid = grid.child(row);
        }

        // new habit
        let form_open = self.habit_form_open;
        let focused = self.habit_focus.is_focused(window);
        let accent = c(pal.accent);
        let empty = self.habit_form.is_empty();

        let mut form = div()
            .flex()
            .items_center()
            .gap(px(10.))
            .h(px(if brass { 40. } else { 44. }))
            .px(px(if brass { 12. } else { 14. }))
            .rounded(px(if brass { 1. } else { 14. }))
            .border_1()
            .border_color(if focused {
                accent
            } else {
                c(pal.line_2)
            })
            .bg(if brass {
                a(0xFFFFFF, 0.015)
            } else {
                c(pal.surface)
            })
            .cursor_text()
            .track_focus(&self.habit_focus)
            .child(icons::icon("chart", 14.0, c(pal.text_3)))
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_w(px(0.))
                    .items_center()
                    .text_size(px(if brass { 12. } else { 13. }))
                    .text_color(if empty { c(pal.text_3) } else { c(pal.text) })
                    .child(if empty && focused {
                        div().w(px(1.2)).h(px(14.)).bg(accent).ml(px(1.))
                    } else {
                        div()
                    })
                    .child(if empty {
                        "Read · pages · 50".into()
                    } else {
                        self.habit_form.clone()
                    })
                    .child(if !empty && focused {
                        div().w(px(1.2)).h(px(14.)).bg(accent).ml(px(1.))
                    } else {
                        div()
                    }),
            )
            .child(self.mono(
                "NAME · UNIT · GOAL",
                if brass { 7. } else { 8. },
                c(pal.text_3),
            ))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .h(px(26.))
                    .px(px(if brass { 10. } else { 12. }))
                    .rounded(px(if brass { 1. } else { 999. }))
                    .bg(c(pal.accent))
                    .cursor_pointer()
                    .child(
                        self.t(
                            "Add habit",
                            if brass { 9.5 } else { 10.5 },
                            c(pal.on_accent),
                        )
                        .font_weight(FontWeight::MEDIUM),
                    )
                    .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| this.submit_habit(cx))),
            )
            .on_key_down(cx.listener(|this, ev: &KeyDownEvent, _, cx| {
                match ev.keystroke.key.as_str() {
                    "enter" => this.submit_habit(cx),
                    "escape" => {
                        this.habit_form_open = false;
                        this.habit_form.clear();
                        cx.notify();
                    }
                    "backspace" => {
                        this.habit_form.pop();
                        cx.notify();
                    }
                    _ => {
                        if let Some(ch) = &ev.keystroke.key_char {
                            if !ev.keystroke.modifiers.control
                                && !ev.keystroke.modifiers.platform
                            {
                                this.habit_form.push_str(ch);
                                cx.notify();
                            }
                        }
                    }
                }
            }))
            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, window, cx| {
                this.habit_form_open = true;
                this.habit_focus.focus(window, cx);
                cx.notify();
            }));

        if !form_open {
            // still allow typing straight into it
            form = form.on_mouse_down(MouseButton::Left, cx.listener(|this, _, window, cx| {
                this.habit_form_open = true;
                this.habit_focus.focus(window, cx);
                cx.notify();
            }));
        }

        let form_card = self
            .card()
            .p(px(if brass { 14. } else { 15. }))
            .child(form);

        div()
            .flex()
            .flex_col()
            .gap(px(if brass { 16. } else { 16. }))
            .child(head)
            .child(self.habit_week_calendar())
            .child(grid)
            .child(self.habit_month_card())
            .child(form_card)
            .into_any_element()
    }

    /// The default calendar: the last seven days, per habit. Full tone means
    /// the goal was met, a wash means partial, an empty cell means no progress.
    fn habit_week_calendar(&mut self) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        let habits = self.habits.clone();
        let now = chrono::Local::now();

        let days: Vec<(String, String, String, bool)> = (0..7)
            .rev()
            .map(|offset| {
                let date = now - chrono::Duration::days(offset);
                (
                    date.format("%Y-%m-%d").to_string(),
                    date.format("%a").to_string().chars().next().unwrap_or('·').to_string(),
                    date.format("%-d").to_string(),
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
            let mut cells = div().flex().flex_1().min_w(px(0.)).gap(px(6.));
            for (day, _, _, today) in &days {
                let amount = self
                    .logs
                    .iter()
                    .find(|l| l.habit_id == habit.id && l.day == *day)
                    .map(|l| l.amount)
                    .unwrap_or(0.0);
                let ratio = (amount / habit.goal.max(0.1)).clamp(0.0, 1.0) as f32;
                let mut cell = div()
                    .flex()
                    .flex_1()
                    .min_w(px(0.))
                    .h(px(if brass { 26. } else { 30. }))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(if brass { 0. } else { 7. }))
                    .border_1()
                    .border_color(if *today {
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
                    .child(self.mono(
                        if amount > 0.0 {
                            trim_num(amount)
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
                if *today && ratio <= 0.0 {
                    cell = cell.border_color(a(pal.accent, 0.55));
                }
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

        self.card()
            .p(px(if brass { 14. } else { 15. }))
            .child(
                div()
                    .flex()
                    .items_baseline()
                    .justify_between()
                    .mb(px(10.))
                    .child(self.t(
                        if brass { "The calendar" } else { "This week, in cells" },
                        if brass { 15. } else { 14. },
                        c(pal.text),
                    ))
                    .child(self.mono(
                        "FILLED = DONE · WASH = PARTIAL",
                        if brass { 6.5 } else { 7.5 },
                        c(pal.text_3),
                    )),
            )
            .child(header)
            .child(div().mt(px(8.)).child(rows))
            .into_any_element()
    }

    /// A 30-day, per-habit consistency strip.
    fn habit_month_card(&mut self) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        let habits: Vec<Habit> = self.habits.clone();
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
                let f = (*v as f64 / habit.goal).clamp(0.0, 1.0) as f32;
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

    fn habit_card(&mut self, habit: &Habit, cx: &mut Context<Self>) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        let id = habit.id;
        let amount = self.habit_today(id);
        let pct = (amount / habit.goal).clamp(0.0, 1.0) as f32;
        let tone = habit_tone(&pal, &habit.tone);
        let week = self.habit_week(id);
        let kept = self.habit_days_kept(id);
        let complete = amount >= habit.goal;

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
            .child(icons::icon(
                "plus",
                11.0,
                c(pal.on_accent),
            ))
            .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                cx.stop_propagation();
                this.bump_habit(id, step, cx)
            }));

        let values: Vec<f32> = week.iter().map(|v| (*v as f64 / habit.goal) as f32).collect();
        let bars = charts::bars(
            values.clone(),
            if brass { 26. } else { 30. },
            if brass {
                c(pal.line_2)
            } else {
                c(pal.surface_2)
            },
            tone,
            Some(values.len() - 1),
            if brass { 0. } else { 3. },
        );

        let body = div()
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
                    .child(
                        self.t(habit.name.clone(), if brass { 14. } else { 13.5 }, c(pal.text))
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
                            .gap(px(7.))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(3.))
                                    .when(!habit.reminder.trim().is_empty(), |d| {
                                        d.child(icons::icon("clock", 9.0, c(pal.teal)))
                                    })
                                    .when(!habit.reminder.trim().is_empty(), |d| {
                                        d.child(self.mono(
                                            habit.reminder.clone(),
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
            .child(
                div()
                    .flex()
                    .items_baseline()
                    .gap(px(6.))
                    .child(
                        self.t(
                            trim_num(amount),
                            if brass { 19. } else { 17. },
                            c(pal.text),
                        )
                        .font_family(self.mono_font())
                        .line_height(px(20.)),
                    )
                    .child(self.mono(
                        format!("/ {} {}", trim_num(habit.goal), habit.unit),
                        if brass { 8.5 } else { 9.5 },
                        c(pal.text_3),
                    )),
            )
            .child(
                div()
                    .flex()
                    .items_end()
                    .justify_between()
                    .child(div().w(px(if brass { 96. } else { 108. })).child(bars))
                    .child(div().flex().items_center().gap(px(5.)).child(minus).child(plus)),
            );

        let card = self
            .card()
            .flex_1()
            .p(px(if brass { 14. } else { 16. }))
            .child(
                div()
                    .flex()
                    .items_start()
                    .gap(px(if brass { 14. } else { 13. }))
                    .child(ring)
                    .child(body),
            );

        // clicking the card body also increments, keeping it forgiving
        card.cursor_pointer()
            .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| this.bump_habit(id, step, cx)))
            .into_any_element()
    }
}
