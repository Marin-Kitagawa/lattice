//! Habit editor: the whole ritual — unit, goal, schedule, reminder and notes.

use crate::icons;
use crate::state::*;
use crate::theme::{a, c};
use chrono::Local;
use gpui_kit::prelude::*;
use gpui_kit::*;

impl Lattice {
    pub(crate) fn habit_editor_modal(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        let Some(editor) = self.habit_editor.as_ref() else {
            return div().into_any_element();
        };
        let (id_opt, name, unit, goal, step, tone, note, reminder, days) = (
            editor.id,
            editor.name.clone(),
            editor.unit.clone(),
            editor.goal.clone(),
            editor.step.clone(),
            editor.tone.clone(),
            editor.note.clone(),
            editor.reminder.clone(),
            editor.days,
        );
        let kept = id_opt.map(|id| self.habit_days_kept(id)).unwrap_or(0);
        let rate = id_opt.map(|id| self.habit_rate(id)).unwrap_or(0.0);
        let today = id_opt.map(|id| self.habit_today(id)).unwrap_or(0.0);
        let goal_num = goal.parse::<f64>().unwrap_or(1.0);
        let goal_raw = goal.trim().parse::<f64>().unwrap_or(0.0);
        let calendar_enabled = id_opt.is_some() || (!unit.trim().is_empty() && goal_raw > 0.0);
        let focus = self.habit_editor_focus.clone();

        let mut body = div()
            .flex()
            .flex_col()
            .gap(px(12.))
            .id("habit-editor-scroll")
            .max_h(px(560.))
            .overflow_y_scroll()
            .pr(px(4.));

        // name + unit
        body = body
            .child(self.hed_field(
                "NAME",
                HabitField::Name,
                &name,
                "Morning pages",
                14.0,
                1,
                window,
                cx,
            ))
            .child(
                div()
                    .flex()
                    .gap(px(8.))
                    .child(div().flex_1().child(self.hed_field(
                        "UNIT",
                        HabitField::Unit,
                        &unit,
                        "pages",
                        11.0,
                        1,
                        window,
                        cx,
                    )))
                    .child(div().w(px(120.)).child(self.hed_field(
                        "GOAL",
                        HabitField::Goal,
                        &goal,
                        "50",
                        11.0,
                        1,
                        window,
                        cx,
                    )))
                    .child(div().w(px(120.)).child(self.hed_field(
                        "STEP",
                        HabitField::Step,
                        &step,
                        "5",
                        11.0,
                        1,
                        window,
                        cx,
                    ))),
            );

        // tone
        let mut tones = div().flex().items_center().gap(px(6.));
        for key in ["accent", "olive", "blue", "plum", "teal"] {
            let tone_color = crate::app::habit_tone(&pal, key);
            let active = tone == key;
            tones = tones.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(5.))
                    .px(px(8.))
                    .py(px(4.))
                    .rounded(px(if brass { 0. } else { 999. }))
                    .border_1()
                    .border_color(if active { tone_color } else { a(pal.line, 0.9) })
                    .bg(if active {
                        if brass {
                            tone_color.opacity(0.12)
                        } else {
                            tone_color
                        }
                    } else {
                        a(0x000000, 0.0)
                    })
                    .cursor_pointer()
                    .child(
                        div()
                            .w(px(7.))
                            .h(px(7.))
                            .rounded(px(3.5))
                            .bg(if active && !brass {
                                c(pal.bg)
                            } else {
                                tone_color
                            }),
                    )
                    .child(self.t(
                        key,
                        if brass { 8.5 } else { 9. },
                        if active {
                            if brass {
                                tone_color
                            } else {
                                c(pal.bg)
                            }
                        } else {
                            c(pal.text_2)
                        },
                    ))
                    .on_mouse_down(MouseButton::Left, cx.listener({
                        let key = key.to_string();
                        move |this, _, _, cx| {
                            if let Some(editor) = this.habit_editor.as_mut() {
                                editor.tone = key.clone();
                            }
                            cx.notify();
                        }
                    })),
            );
        }
        body = body.child(self.hed_section("COLOUR", tones));

        // schedule
        let mut day_row = div().flex().items_center().gap(px(4.));
        for (bit, label) in ["M", "T", "W", "T", "F", "S", "S"].iter().enumerate() {
            let on = days & (1 << bit) != 0;
            day_row = day_row.child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .w(px(if brass { 28. } else { 30. }))
                    .h(px(if brass { 24. } else { 26. }))
                    .rounded(px(if brass { 0. } else { 8. }))
                    .border_1()
                    .border_color(if on { c(pal.accent) } else { a(pal.line, 0.9) })
                    .bg(if on {
                        if brass {
                            a(pal.accent, 0.12)
                        } else {
                            c(pal.accent)
                        }
                    } else {
                        a(0x000000, 0.0)
                    })
                    .cursor_pointer()
                    .child(self.mono(
                        label.to_string(),
                        if brass { 7. } else { 8. },
                        if on {
                            if brass {
                                c(pal.accent_2)
                            } else {
                                c(pal.bg)
                            }
                        } else {
                            c(pal.text_3)
                        },
                    ))
                    .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                        if let Some(editor) = this.habit_editor.as_mut() {
                            editor.days ^= 1 << bit;
                        }
                        cx.notify();
                    })),
            );
        }
        day_row = day_row.child(self.mono(
            if days == 127 { "EVERY DAY" } else { "ON THESE DAYS" },
            if brass { 6.5 } else { 7.5 },
            c(pal.text_3),
        ));
        body = body.child(self.hed_section("SCHEDULE", day_row));

        // reminder
        let reminder_on = !reminder.trim().is_empty();
        let mut reminder_row = div().flex().items_center().gap(px(8.));
        reminder_row = reminder_row.child(
            div()
                .flex()
                .items_center()
                .justify_center()
                .h(px(if brass { 26. } else { 28. }))
                .px(px(10.))
                .rounded(px(if brass { 0. } else { 999. }))
                .border_1()
                .border_color(if reminder_on { c(pal.teal) } else { c(pal.line_2) })
                .bg(if reminder_on {
                    if brass {
                        a(pal.teal, 0.10)
                    } else {
                        c(pal.teal)
                    }
                } else {
                    a(0x000000, 0.0)
                })
                .cursor_pointer()
                .child(self.mono(
                    if reminder_on { "REMINDER ON" } else { "REMINDER OFF" },
                    if brass { 7. } else { 8. },
                    if reminder_on {
                        if brass {
                            c(pal.teal)
                        } else {
                            c(pal.on_accent)
                        }
                    } else {
                        c(pal.text_2)
                    },
                ))
                .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, window, cx| {
                    if let Some(editor) = this.habit_editor.as_mut() {
                        if editor.reminder.trim().is_empty() {
                            editor.reminder = "08:00".to_string();
                            this.habit_goto(HabitField::Reminder, window, cx);
                        } else {
                            editor.reminder.clear();
                        }
                    }
                    cx.notify();
                })),
        );
        reminder_row = reminder_row.child(div().w(px(120.)).child(self.hed_field(
            "TIME",
            HabitField::Reminder,
            &reminder,
            "08:00",
            11.0,
            1,
            window,
            cx,
        )));
        reminder_row = reminder_row.child(self.mono(
            "A QUIET IN-APP NUDGE AT THIS TIME",
            if brass { 6.5 } else { 7.5 },
            c(pal.text_3),
        ));
        body = body.child(self.hed_section("REMINDER", reminder_row));

        body = body.child(self.habit_calendar_section(calendar_enabled, window, cx));

        // note
        body = body.child(self.hed_field(
            "INTENTION · NOTE",
            HabitField::Note,
            &note,
            "Why this habit matters, or how to make it easy.",
            11.0,
            4,
            window,
            cx,
        ));

        // stats
        body = body.child(
            div()
                .flex()
                .items_center()
                .gap(px(18.))
                .p(px(10.))
                .rounded(px(if brass { 1. } else { 12. }))
                .border_1()
                .border_color(c(pal.line))
                .bg(if brass {
                    a(0xFFFFFF, 0.012)
                } else {
                    c(pal.bg_soft)
                })
                .child(self.mono(
                    format!("{} DAYS KEPT", kept),
                    if brass { 7. } else { 8. },
                    c(pal.text_3),
                ))
                .child(self.mono(
                    format!("{:.0}% THIS WEEK", rate * 100.0),
                    if brass { 7. } else { 8. },
                    c(pal.text_3),
                ))
                .child(self.mono(
                    format!("TODAY {} / {}", trim_num(today), trim_num(goal_num)),
                    if brass { 7. } else { 8. },
                    c(pal.teal),
                )),
        );

        let attachment_day = self
            .habit_editor
            .as_ref()
            .and_then(|editor| editor.editing_day.clone())
            .unwrap_or_else(|| chrono::Local::now().format("%Y-%m-%d").to_string());
        if let Some(habit_id) = id_opt {
            body = body.child(self.attachment_section(
                "habit",
                habit_id,
                Some(&attachment_day),
                window,
                cx,
            ));
        }

        let footer = div()
            .flex()
            .items_center()
            .justify_between()
            .pt(px(12.))
            .border_t_1()
            .border_color(a(pal.line, 0.8))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .when(id_opt.is_some(), |d| {
                        d.child(
                            div()
                                .flex()
                                .items_center()
                                .justify_center()
                                .h(px(28.))
                                .px(px(10.))
                                .rounded(px(if brass { 0. } else { 999. }))
                                .border_1()
                                .border_color(a(pal.plum, 0.5))
                                .cursor_pointer()
                                .hover(move |s| s.bg(a(pal.plum, 0.10)))
                                .child(self.mono(
                                    "DELETE HABIT",
                                    if brass { 7. } else { 8. },
                                    c(pal.plum),
                                ))
                                .on_mouse_down(MouseButton::Left, cx.listener(
                                    move |this, _, _, cx| {
                                        if let Some(id) = id_opt {
                                            this.delete_habit(id, cx)
                                        }
                                    },
                                )),
                        )
                    })
                    .child(self.mono(
                        if id_opt.is_some() {
                            "LOGS ARE REMOVED WITH IT"
                        } else {
                            "A NEW RITUAL"
                        },
                        if brass { 6.5 } else { 7.5 },
                        c(pal.text_3),
                    )),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(self.hed_button("Cancel", false, {
                        move |this: &mut Self, cx: &mut Context<Self>| this.close_habit_editor(cx)
                    }, cx))
                    .child(self.hed_button("Save habit", true, {
                        move |this: &mut Self, cx: &mut Context<Self>| this.save_habit_editor(cx)
                    }, cx)),
            );

        let card = div()
            .flex()
            .flex_col()
            .gap(px(12.))
            .w(px(660.))
            .max_h(px(760.))
            .p(px(if brass { 22. } else { 24. }))
            .rounded(px(if brass { 2. } else { 20. }))
            .border_1()
            .border_color(c(pal.line_2))
            .bg(c(pal.surface))
            .shadow(vec![crate::app::bs(px(0.), px(24.), px(60.), px(-26.), a(pal.shadow, 0.45))])
            .track_focus(&focus)
            .on_key_down(cx.listener(|this, ev: &KeyDownEvent, _, cx| {
                if ev.keystroke.key == "escape" {
                    this.close_habit_editor(cx);
                }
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
                            .gap(px(9.))
                            .child(icons::icon("chart", 18.0, c(pal.accent)))
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .child(self.t(
                                        if name.trim().is_empty() {
                                            "New habit".to_string()
                                        } else {
                                            name.clone()
                                        },
                                        if brass { 18. } else { 17. },
                                        c(pal.text),
                                    ))
                                    .child(self.mono(
                                        id_opt
                                            .map(|id| format!("HABIT · #{id} · EDITING"))
                                            .unwrap_or_else(|| "NEW HABIT · A RITUAL TO KEEP".into()),
                                        if brass { 6.5 } else { 7.5 },
                                        c(pal.text_3),
                                    )),
                            ),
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
                                this.close_habit_editor(cx)
                            })),
                    ),
            )
            .child(body)
            .child(footer);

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

    fn habit_calendar_section(
        &mut self,
        enabled: bool,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        let month = self.habit_calendar_month();
        use chrono::Datelike;
        let year = month.year();
        let month_num = month.month();
        let days_in_month = {
            let next = if month_num == 12 {
                chrono::NaiveDate::from_ymd_opt(year + 1, 1, 1)
            } else {
                chrono::NaiveDate::from_ymd_opt(year, month_num + 1, 1)
            };
            next.map(|d| (d - chrono::Duration::days(1)).day())
                .unwrap_or(28)
        };
        let lead = month.weekday().num_days_from_monday() as usize;
        let tone = crate::app::habit_tone(&pal, &self.habit_editor.as_ref().map(|e| e.tone.clone()).unwrap_or_else(|| "accent".into()));

        let mut head = div()
            .flex()
            .items_center()
            .justify_between()
            .child(self.mono(
                format!("PAST PROGRESS · {}", month.format("%B %Y")),
                if brass { 7. } else { 8. },
                c(pal.text_3),
            ));
        if enabled {
            head = head.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_center()
                            .w(px(20.))
                            .h(px(20.))
                            .rounded(px(if brass { 0. } else { 5. }))
                            .cursor_pointer()
                            .hover(move |s| s.bg(a(pal.accent, 0.09)))
                            .child(self.mono("‹", 11.0, c(pal.text_2)))
                            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                                this.shift_habit_month(-1, cx)
                            })),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_center()
                            .w(px(20.))
                            .h(px(20.))
                            .rounded(px(if brass { 0. } else { 5. }))
                            .cursor_pointer()
                            .hover(move |s| s.bg(a(pal.accent, 0.09)))
                            .child(self.mono("›", 11.0, c(pal.text_2)))
                            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                                this.shift_habit_month(1, cx)
                            })),
                    ),
            );
        }

        let mut section = div().flex().flex_col().gap(px(6.)).child(head);
        if !enabled {
            section = section.child(self.mono(
                "SET A UNIT AND A GOAL ABOVE TO UNLOCK THE CALENDAR",
                if brass { 6.5 } else { 7.5 },
                c(pal.accent),
            ));
            return section.into_any_element();
        }

        let (year_v, month_v, day_v) = self
            .habit_editor
            .as_ref()
            .map(|e| {
                (
                    e.date_year.clone(),
                    e.date_month.clone(),
                    e.date_day.clone(),
                )
            })
            .unwrap_or_default();
        let date_row = div()
            .flex()
            .items_center()
            .gap(px(6.))
            .child(self.mono(
                "GO TO",
                if brass { 6.5 } else { 7.5 },
                c(pal.text_3),
            ))
            .child(self.habit_date_field(
                HabitDateField::Year,
                &year_v,
                52.,
                window,
                cx,
            ))
            .child(self.mono("/", if brass { 8. } else { 9. }, c(pal.text_3)))
            .child(self.habit_date_field(
                HabitDateField::Month,
                &month_v,
                34.,
                window,
                cx,
            ))
            .child(self.mono("/", if brass { 8. } else { 9. }, c(pal.text_3)))
            .child(self.habit_date_field(
                HabitDateField::Day,
                &day_v,
                34.,
                window,
                cx,
            ))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .h(px(24.))
                    .px(px(9.))
                    .rounded(px(if brass { 0. } else { 999. }))
                    .bg(c(pal.accent))
                    .cursor_pointer()
                    .child(self.mono(
                        "OPEN",
                        if brass { 6.5 } else { 7.5 },
                        c(pal.on_accent),
                    ))
                    .on_mouse_down(MouseButton::Left, cx.listener(|this, _, window, cx| {
                        this.jump_habit_date(window, cx)
                    })),
            )
            .child(
                div()
                    .cursor_pointer()
                    .child(self.mono(
                        "TODAY",
                        if brass { 6.5 } else { 7.5 },
                        c(pal.accent),
                    ))
                    .on_mouse_down(MouseButton::Left, cx.listener(|this, _, window, cx| {
                        let now = Local::now();
                        if let Some(editor) = this.habit_editor.as_mut() {
                            editor.date_year = now.format("%Y").to_string();
                            editor.date_month = now.format("%-m").to_string();
                            editor.date_day = now.format("%-d").to_string();
                        }
                        this.jump_habit_date(window, cx);
                    })),
            );
        if let Some(editor) = self.habit_editor.as_mut() {
            editor.date_year = year_v;
            editor.date_month = month_v;
            editor.date_day = day_v;
        }
        section = section.child(date_row);

        let mut weekday_row = div().flex().gap(px(3.));
        for label in ["M", "T", "W", "T", "F", "S", "S"] {
            weekday_row = weekday_row.child(
                div()
                    .flex()
                    .flex_1()
                    .items_center()
                    .justify_center()
                    .child(self.mono(label, if brass { 6. } else { 7. }, c(pal.text_3))),
            );
        }

        let today = chrono::Local::now().date_naive().format("%Y-%m-%d").to_string();
        let selected = self
            .habit_editor
            .as_ref()
            .and_then(|e| e.editing_day.clone());
        let mut grid = div().flex().flex_col().gap(px(3.)).child(weekday_row);
        for week in 0..6u32 {
            let mut row = div().flex().gap(px(3.));
            for col in 0..7usize {
                let index = week as usize * 7 + col;
                if index < lead || index >= lead + days_in_month as usize {
                    row = row.child(div().flex_1().h(px(42.)));
                    continue;
                }
                let day_num = (index - lead + 1) as u32;
                let date = chrono::NaiveDate::from_ymd_opt(year, month_num, day_num)
                    .map(|d| d.format("%Y-%m-%d").to_string())
                    .unwrap_or_default();
                let amount = self.habit_editor_day_amount(&date);
                let ratio = (amount / {
                    let g = self
                        .habit_editor
                        .as_ref()
                        .and_then(|e| e.goal.parse::<f64>().ok())
                        .unwrap_or(1.0);
                    if g > 0.0 { g } else { 1.0 }
                })
                .clamp(0.0, 1.0) as f32;
                let is_today = date == today;
                let is_selected = selected.as_deref() == Some(date.as_str());
                let mut cell = div()
                    .flex()
                    .flex_1()
                    .min_w(px(0.))
                    .h(px(42.))
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .rounded(px(if brass { 0. } else { 6. }))
                    .border_1()
                    .border_color(if is_selected {
                        c(pal.accent)
                    } else if is_today {
                        a(pal.accent, 0.55)
                    } else if ratio > 0.0 {
                        a(0x000000, 0.0)
                    } else {
                        a(pal.line, 0.8)
                    })
                    .bg(if ratio >= 1.0 {
                        tone
                    } else if ratio > 0.0 {
                        tone.opacity(if brass { 0.20 } else { 0.26 })
                    } else if brass {
                        a(0xFFFFFF, 0.025)
                    } else {
                        c(pal.surface_2)
                    })
                    .cursor_pointer()
                    .child(self.mono(
                        day_num.to_string(),
                        if brass { 6.5 } else { 7.5 },
                        if ratio >= 1.0 {
                            c(pal.bg)
                        } else {
                            c(pal.text_2)
                        },
                    ))
                    .when(amount > 0.0, |d| {
                        d.child(self.mono(
                            trim_num(amount),
                            if brass { 6. } else { 7. },
                            if ratio >= 1.0 {
                                c(pal.bg)
                            } else {
                                c(pal.text)
                            },
                        ))
                    });
                cell = cell.on_mouse_down(MouseButton::Left, cx.listener({
                    let date = date.clone();
                    move |this, _, window, cx| this.begin_habit_day(&date, window, cx)
                }));
                row = row.child(cell);
            }
            grid = grid.child(row);
        }
        section = section.child(grid);

        if let Some(day) = selected {
            let focused = self.habit_day_focus.is_focused(window);
            let value = self
                .habit_editor
                .as_ref()
                .map(|e| e.day_input.clone())
                .unwrap_or_default();
            let input = div()
                .flex()
                .items_center()
                .w(px(110.))
                .px(px(8.))
                .py(px(4.))
                .rounded(px(if brass { 0. } else { 7. }))
                .border_1()
                .border_color(if focused { c(pal.accent) } else { c(pal.line_2) })
                .bg(if brass { a(0xFFFFFF, 0.02) } else { c(pal.bg_soft) })
                .track_focus(&self.habit_day_focus)
                .cursor_text()
                .child(
                    div()
                        .flex_1()
                        .text_size(px(if brass { 10. } else { 11. }))
                        .text_color(c(pal.text))
                        .child(if value.is_empty() {
                            "0".to_string()
                        } else {
                            value
                        }),
                )
                .on_mouse_down(MouseButton::Left, cx.listener(|this, _, window, cx| {
                    this.habit_day_focus.focus(window, cx);
                    cx.notify();
                }))
                .on_key_down(cx.listener(|this, ev: &KeyDownEvent, window, cx| {
                    this.habit_day_key(ev, window, cx)
                }));

            let editor_row = div()
                .flex()
                .items_center()
                .gap(px(7.))
                .child(self.mono(
                    format!("PROGRESS · {}", day),
                    if brass { 6.5 } else { 7.5 },
                    c(pal.text_3),
                ))
                .child(input)
                .child(self.hed_small_button("SET", {
                    move |this: &mut Self, cx: &mut Context<Self>| this.save_habit_day(cx)
                }, cx))
                .child(self.hed_small_button("CLEAR", {
                    move |this: &mut Self, cx: &mut Context<Self>| {
                        if let Some(editor) = this.habit_editor.as_mut() {
                            editor.day_input.clear();
                        }
                        this.save_habit_day(cx)
                    }
                }, cx))
                .child(self.hed_small_button("CANCEL", {
                    move |this: &mut Self, cx: &mut Context<Self>| this.cancel_habit_day(cx)
                }, cx));
            section = section.child(editor_row);
        }

        section.into_any_element()
    }

    fn habit_date_field(
        &self,
        field: HabitDateField,
        value: &str,
        width: f32,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        let handle = self.habit_date_focus(field).clone();
        let focused = handle.is_focused(window);
        div()
            .flex()
            .items_center()
            .justify_center()
            .w(px(width))
            .h(px(24.))
            .px(px(4.))
            .rounded(px(if brass { 0. } else { 6. }))
            .border_1()
            .border_color(if focused { c(pal.accent) } else { c(pal.line_2) })
            .bg(if brass { a(0xFFFFFF, 0.02) } else { c(pal.bg_soft) })
            .cursor_text()
            .track_focus(&handle)
            .child(
                div()
                    .text_size(px(if brass { 9.5 } else { 10.5 }))
                    .text_color(if value.is_empty() {
                        c(pal.text_3)
                    } else {
                        c(pal.text)
                    })
                    .child(if value.is_empty() {
                        "—".to_string()
                    } else {
                        value.to_string()
                    }),
            )
            .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, window, cx| {
                this.habit_date_goto(field, window, cx)
            }))
            .on_key_down(cx.listener(move |this, ev: &KeyDownEvent, window, cx| {
                this.habit_date_key(field, ev, window, cx)
            }))
            .into_any_element()
    }

    fn hed_section(&self, label: &str, content: impl IntoElement) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        div()
            .flex()
            .flex_col()
            .gap(px(5.))
            .child(self.mono(
                label.to_string(),
                if brass { 7. } else { 8. },
                c(pal.text_3),
            ))
            .child(content)
            .into_any_element()
    }

    #[allow(clippy::too_many_arguments)]
    fn hed_field(
        &self,
        label: &str,
        field: HabitField,
        value: &str,
        placeholder: &str,
        size: f32,
        rows: usize,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        let handle = self.habit_editor_focus(field).clone();
        let focused = handle.is_focused(window);
        let empty = value.trim().is_empty();

        let caret = || div().w(px(1.2)).h(px(size)).bg(c(pal.accent));
        let mut text_col = div().flex().flex_col();
        for line in value.split('\n') {
            text_col = text_col.child(
                div()
                    .flex()
                    .items_center()
                    .min_h(px(size * 1.45))
                    .text_size(px(size))
                    .text_color(if empty { c(pal.text_3) } else { c(pal.text) })
                    .child(if empty && focused && line.is_empty() {
                        caret()
                    } else {
                        div()
                    })
                    .child(if line.is_empty() && value.is_empty() {
                        placeholder.to_string()
                    } else if line.is_empty() {
                        " ".to_string()
                    } else {
                        line.to_string()
                    }),
            );
        }
        if focused && !empty {
            text_col = text_col.child(caret());
        }

        let mut boxed = div()
            .flex()
            .flex_col()
            .min_h(px(size * 1.45 * rows as f32 + 14.))
            .px(px(if brass { 10. } else { 11. }))
            .py(px(if brass { 7. } else { 8. }))
            .rounded(px(if brass { 1. } else { 10. }))
            .border_1()
            .border_color(if focused { c(pal.accent) } else { c(pal.line) })
            .bg(if brass { a(0xFFFFFF, 0.015) } else { c(pal.bg_soft) })
            .cursor_text()
            .track_focus(&handle)
            .child(text_col)
            .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, window, cx| {
                this.habit_goto(field, window, cx);
            }))
            .on_key_down(cx.listener(move |this, ev: &KeyDownEvent, window, cx| {
                this.habit_key(field, ev, window, cx);
            }));

        if !label.is_empty() {
            boxed = div()
                .flex()
                .flex_col()
                .gap(px(4.))
                .child(self.mono(
                    label.to_string(),
                    if brass { 6.5 } else { 7.5 },
                    c(pal.text_3),
                ))
                .child(boxed);
        }
        boxed.into_any_element()
    }

    fn hed_small_button(
        &self,
        label: &str,
        action: impl Fn(&mut Self, &mut Context<Self>) + 'static,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        div()
            .flex()
            .items_center()
            .justify_center()
            .h(px(24.))
            .px(px(8.))
            .rounded(px(if brass { 0. } else { 999. }))
            .border_1()
            .border_color(c(pal.line_2))
            .cursor_pointer()
            .hover(move |s| s.bg(a(pal.accent, 0.08)))
            .child(self.mono(
                label.to_string(),
                if brass { 6.5 } else { 7.5 },
                c(pal.text_2),
            ))
            .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                action(this, cx)
            }))
            .into_any_element()
    }

    fn hed_button(
        &self,
        label: &str,
        primary: bool,
        action: impl Fn(&mut Self, &mut Context<Self>) + 'static,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        div()
            .flex()
            .items_center()
            .justify_center()
            .h(px(30.))
            .px(px(if primary { 14. } else { 12. }))
            .rounded(px(if brass { 1. } else { 999. }))
            .border_1()
            .border_color(if primary {
                c(pal.accent)
            } else {
                c(pal.line_2)
            })
            .bg(if primary {
                c(pal.accent)
            } else {
                a(0x000000, 0.0)
            })
            .cursor_pointer()
            .hover(move |s| {
                if primary {
                    s.bg(c(pal.accent_2))
                } else {
                    s.bg(a(pal.text, 0.04))
                }
            })
            .child(self.t(
                label.to_string(),
                if brass { 10. } else { 11. },
                if primary {
                    c(pal.on_accent)
                } else {
                    c(pal.text_2)
                },
            ))
            .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                action(this, cx)
            }))
            .into_any_element()
    }
}
