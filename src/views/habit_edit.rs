//! Habit editor: the whole ritual — unit, goal, schedule, reminder and notes.

use crate::icons;
use crate::model::Habit;
use crate::state::*;
use crate::text_input::{TextCallbacks, TextField};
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
        let (id_opt, name, unit, goal, step, tone, note, days, grace_days, category_id, mode) = (
            editor.id,
            editor.name.clone(),
            editor.unit.clone(),
            editor.goal.clone(),
            editor.step.clone(),
            editor.tone.clone(),
            editor.note.clone(),
            editor.days,
            editor.grace_days,
            editor.category_id,
            editor.mode.clone(),
        );
        let reminders: Vec<(String, FocusHandle)> = editor
            .reminders
            .iter()
            .map(|r| (r.time.clone(), r.focus.clone()))
            .collect();
        let is_checklist = mode == "checklist";
        let is_boolean = mode == "boolean";
        let kept = id_opt.map(|id| self.habit_days_kept(id)).unwrap_or(0);
        let rate = id_opt.map(|id| self.habit_rate(id)).unwrap_or(0.0);
        let today = id_opt.map(|id| self.habit_today(id)).unwrap_or(0.0);
        let goal_num = if is_checklist {
            if let Some(id) = id_opt {
                self.habit_day_goal_value(id)
            } else {
                self.habit_editor
                    .as_ref()
                    .map(|e| e.pending_items.len() as f64)
                    .unwrap_or(0.0)
            }
        } else {
            goal.parse::<f64>().unwrap_or(1.0)
        };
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

        // name
        body = body.child(self.hed_field(
            "NAME",
            HabitField::Name,
            &name,
            if is_checklist { "Evening reset" } else if is_boolean { "No screens after ten" } else { "Morning pages" },
            14.0,
            1,
            window,
            cx,
        ));

        // mode: Quantity vs Checklist
        let mut mode_row = div().flex().gap(px(8.)).items_stretch();
        for (key, title, subtitle) in [
            ("quantity", "Quantity", "Track a number toward a goal: pages, minutes, bottles."),
            ("boolean", "Boolean", "One tap a day: done or not done. No numbers needed."),
            ("checklist", "Checklist", "A nested list of habits. Done when every item is ticked."),
        ] {
            let active = mode == key;
            let key_owned = key.to_string();
            mode_row = mode_row.child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w(px(0.))
                    .gap(px(3.))
                    .p(px(10.))
                    .rounded(px(if brass { 1. } else { 12. }))
                    .border_1()
                    .border_color(if active {
                        c(pal.accent)
                    } else {
                        a(pal.line, 0.95)
                    })
                    .bg(if active {
                        a(pal.accent, if brass { 0.12 } else { 0.08 })
                    } else if brass {
                        a(0xFFFFFF, 0.012)
                    } else {
                        c(pal.bg_soft)
                    })
                    .cursor_pointer()
                    .hover(move |s| s.border_color(a(pal.accent, 0.65)))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(6.))
                            .child(icons::icon(
                                if key == "quantity" {
                                    "chart"
                                } else if key == "boolean" {
                                    "check"
                                } else {
                                    "list"
                                },
                                12.0,
                                if active { c(pal.accent) } else { c(pal.text_3) },
                            ))
                            .child(self.t(
                                title,
                                if brass { 12.5 } else { 12. },
                                if active { c(pal.accent) } else { c(pal.text) },
                            )),
                    )
                    .child(self.mono(
                        subtitle,
                        if brass { 6.2 } else { 7.2 },
                        c(pal.text_3),
                    ))
                    .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                        if let Some(editor) = this.habit_editor.as_mut() {
                            editor.mode = key_owned.clone();
                            if editor.id.is_some() && editor.checklist_target.is_none() {
                                editor.checklist_target = editor.id;
                            }
                        }
                        cx.notify();
                    })),
            );
        }
        body = body.child(self.hed_section("MODE", mode_row));

        if is_checklist {
            body = body.child(self.habit_checklist_builder(window, cx));
        } else if is_boolean {
            body = body.child(self.hed_section(
                "TRACKING",
                self.mono(
                    "ONE TAP A DAY · DONE OR NOT DONE · NO UNIT OR GOAL NEEDED",
                    if brass { 7. } else { 8. },
                    c(pal.text_3),
                ),
            ));
        } else {
            body = body.child(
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
        }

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

        // category
        let mut category_row = div().flex().flex_wrap().gap(px(6.));
        let none_active = category_id.is_none();
        category_row = category_row.child(
            div()
                .flex()
                .items_center()
                .gap(px(5.))
                .px(px(8.))
                .py(px(4.))
                .rounded(px(if brass { 0. } else { 999. }))
                .border_1()
                .border_color(if none_active { c(pal.accent) } else { a(pal.line, 0.9) })
                .bg(if none_active {
                    a(pal.accent, 0.08)
                } else {
                    a(0x000000, 0.0)
                })
                .cursor_pointer()
                .child(self.t(
                    "None",
                    if brass { 8.5 } else { 9. },
                    if none_active { c(pal.accent) } else { c(pal.text_2) },
                ))
                .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                    if let Some(editor) = this.habit_editor.as_mut() {
                        editor.category_id = None;
                    }
                    cx.notify();
                })),
        );
        for category in self.categories.clone() {
            let active = category_id == Some(category.id);
            let tone = c(crate::theme::category_color(&category.color, brass));
            category_row = category_row.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(5.))
                    .px(px(8.))
                    .py(px(4.))
                    .rounded(px(if brass { 0. } else { 999. }))
                    .border_1()
                    .border_color(if active { tone } else { a(pal.line, 0.9) })
                    .bg(if active {
                        tone.opacity(if brass { 0.14 } else { 0.16 })
                    } else {
                        a(0x000000, 0.0)
                    })
                    .cursor_pointer()
                    .child(icons::icon(&category.icon, 10.0, tone))
                    .child(self.t(
                        category.name.clone(),
                        if brass { 8.5 } else { 9. },
                        if active { tone } else { c(pal.text_2) },
                    ))
                    .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                        if let Some(editor) = this.habit_editor.as_mut() {
                            editor.category_id = if editor.category_id == Some(category.id) {
                                None
                            } else {
                                Some(category.id)
                            };
                        }
                        cx.notify();
                    })),
            );
        }
        body = body.child(self.hed_section("CATEGORY", category_row));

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

        // grace days: forgive the N lowest days in weekly averages
        let mut grace_row = div().flex().items_center().gap(px(6.));
        for option in 0..=3i64 {
            let active = grace_days == option;
            grace_row = grace_row.child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .w(px(if brass { 26. } else { 28. }))
                    .h(px(if brass { 24. } else { 26. }))
                    .rounded(px(if brass { 0. } else { 8. }))
                    .border_1()
                    .border_color(if active { c(pal.accent) } else { a(pal.line, 0.9) })
                    .bg(if active { a(pal.accent, 0.14) } else { a(0x000000, 0.0) })
                    .cursor_pointer()
                    .hover(move |s| s.bg(a(pal.accent, 0.08)))
                    .child(self.mono(
                        option.to_string(),
                        if brass { 7.4 } else { 8.4 },
                        if active { c(pal.accent) } else { c(pal.text_3) },
                    ))
                    .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                        if let Some(editor) = this.habit_editor.as_mut() {
                            editor.grace_days = option;
                        }
                        cx.notify();
                    })),
            );
        }
        grace_row = grace_row.child(self.mono(
            "GRACE DAYS · THE LOWEST N DAYS OF EACH WEEK ARE FORGIVEN IN AVERAGES",
            if brass { 6.2 } else { 7.0 },
            c(pal.text_3),
        ));
        body = body.child(self.hed_section("GRACE", grace_row));

        // reminders: as many daily times as the ritual needs
        let mut reminder_rows = div().flex().flex_col().gap(px(6.));
        if reminders.is_empty() {
            reminder_rows = reminder_rows.child(self.mono(
                "NO REMINDERS · ADD A TIME FOR EACH MOMENT YOUR RITUAL NEEDS",
                if brass { 6.5 } else { 7.5 },
                c(pal.text_3),
            ));
        }
        for (index, (time_value, reminder_focus)) in reminders.into_iter().enumerate() {
            let row_focused = reminder_focus.is_focused(window);
            let time_input = TextField::new(
                format!("habit.reminder.{index}"),
                time_value,
                "08:00",
                reminder_focus,
                row_focused,
                self.mono_font(),
                if brass { 10.5 } else { 11.0 },
                c(pal.text),
                c(pal.text_3),
                c(pal.teal),
                a(pal.teal, 0.22),
            )
            .filter(|ch| ch.is_ascii_digit() || ch == ':')
            .max_chars(5);
            let callbacks = TextCallbacks::change(move |this, text| {
                if let Some(editor) = this.habit_editor.as_mut() {
                    if let Some(reminder) = editor.reminders.get_mut(index) {
                        reminder.time = text;
                    }
                }
            })
            .on_enter(|this, _, cx| this.add_habit_reminder(cx))
            .on_escape(|this, _, cx| this.close_habit_editor(cx))
            .on_tab(|this, backward, window, cx| {
                let _ = this;
                if backward {
                    window.focus_prev(cx);
                } else {
                    window.focus_next(cx);
                }
            });
            reminder_rows = reminder_rows.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(icons::icon(
                        "clock",
                        11.0,
                        if row_focused { c(pal.teal) } else { c(pal.text_3) },
                    ))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .w(px(118.))
                            .px(px(9.))
                            .py(px(5.))
                            .rounded(px(if brass { 1. } else { 8. }))
                            .border_1()
                            .border_color(if row_focused {
                                c(pal.teal)
                            } else {
                                c(pal.line_2)
                            })
                            .bg(if brass {
                                a(0xFFFFFF, 0.02)
                            } else {
                                c(pal.bg_soft)
                            })
                            .cursor_text()
                            .child(self.text_input(time_input, callbacks, cx)),
                    )
                    .child(self.mono(
                        format!(
                            "REMINDER {} · {}",
                            index + 1,
                            if days == 127 {
                                "EVERY DAY".to_string()
                            } else {
                                "ON SCHEDULED DAYS".to_string()
                            }
                        ),
                        if brass { 6.2 } else { 7.2 },
                        c(pal.text_3),
                    ))
                    .child(div().flex_1())
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_center()
                            .w(px(22.))
                            .h(px(22.))
                            .rounded(px(if brass { 0. } else { 6. }))
                            .cursor_pointer()
                            .hover(move |s| s.bg(a(pal.plum, 0.12)))
                            .child(icons::icon("x", 10.0, c(pal.text_3)))
                            .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                                this.remove_habit_reminder(index, cx)
                            })),
                    ),
            );
        }
        reminder_rows = reminder_rows.child(
            div()
                .flex()
                .items_center()
                .gap(px(8.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(5.))
                        .h(px(24.))
                        .px(px(9.))
                        .rounded(px(if brass { 0. } else { 999. }))
                        .border_1()
                        .border_color(c(pal.line_2))
                        .cursor_pointer()
                        .hover(move |s| s.bg(a(pal.teal, 0.10)).border_color(c(pal.teal)))
                        .child(icons::icon("plus", 9.0, c(pal.teal)))
                        .child(self.mono(
                            "ADD TIME",
                            if brass { 6.5 } else { 7.5 },
                            c(pal.teal),
                        ))
                        .on_mouse_down(MouseButton::Left, cx.listener(|this, _, window, cx| {
                            this.add_habit_reminder(cx);
                            if let Some(reminder) = this
                                .habit_editor
                                .as_ref()
                                .and_then(|editor| editor.reminders.last())
                            {
                                reminder.focus.focus(window, cx);
                            }
                            cx.notify();
                        })),
                )
                .child(self.mono(
                    "IN-APP TOASTS AT EACH TIME WHILE THE HABIT IS OPEN · ENTER ADDS ANOTHER",
                    if brass { 6.0 } else { 7.0 },
                    c(pal.text_3),
                )),
        );
        body = body.child(self.hed_section("REMINDERS", reminder_rows));

        if !is_checklist && !is_boolean {
            body = body.child(self.habit_calendar_section(calendar_enabled, window, cx));
        }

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
                    if is_checklist {
                        format!("TODAY {} / {} ITEMS", trim_num(today), trim_num(goal_num))
                    } else if is_boolean {
                        if today >= 0.5 {
                            "TODAY · DONE".to_string()
                        } else {
                            "TODAY · NOT DONE".to_string()
                        }
                    } else {
                        format!("TODAY {} / {}", trim_num(today), trim_num(goal_num))
                    },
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
                            )
                            .when(id_opt.is_some(), |d| {
                                let habit_id = id_opt.unwrap_or(0);
                                d.child(self.mention_copy_button("habit", habit_id, cx))
                            }),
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

    fn habit_checklist_builder(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        let Some(editor) = self.habit_editor.as_ref() else {
            return div().into_any_element();
        };
        let id_opt = editor.id;
        let tone = editor.tone.clone();
        let checklist_target = editor.checklist_target;
        let pending_target = editor.pending_target;
        let checklist_input = editor.checklist_input.clone();
        let pending_items = editor.pending_items.clone();
        let mut target_existing = checklist_target.or(id_opt);
        if let (Some(parent_id), Some(target)) = (id_opt, target_existing) {
            if target != parent_id && !self.habits.iter().any(|h| h.id == target) {
                target_existing = Some(parent_id);
            }
        }
        let nodes: Vec<CheckNode> = if let Some(parent_id) = id_opt {
            build_existing_check_nodes(&self.habits, parent_id, &tone)
        } else {
            build_pending_check_nodes(&pending_items, None, &tone)
        };
        let leaf_total: usize = nodes.iter().map(check_node_leaf_count).sum();

        let target_name: Option<String> = if let Some(parent_id) = id_opt {
            let target = target_existing.unwrap_or(parent_id);
            if target == parent_id {
                None
            } else {
                self.habits
                    .iter()
                    .find(|h| h.id == target)
                    .map(|h| h.name.clone())
            }
        } else {
            pending_target.and_then(|key| {
                pending_items
                    .iter()
                    .find(|item| item.key == key)
                    .map(|item| item.name.clone())
            })
        };

        let mut panel = div()
            .flex()
            .flex_col()
            .gap(px(7.))
            .p(px(10.))
            .rounded(px(if brass { 1. } else { 12. }))
            .border_1()
            .border_color(c(pal.line))
            .bg(if brass {
                a(0xFFFFFF, 0.012)
            } else {
                c(pal.bg_soft)
            })
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(8.))
                    .child(self.mono(
                        if target_name.is_some() {
                            format!(
                                "ADD SUB-ITEM UNDER {}",
                                target_name.clone().unwrap_or_default().to_uppercase()
                            )
                        } else {
                            "ADD ITEM".to_string()
                        },
                        if brass { 6.5 } else { 7.5 },
                        c(pal.accent),
                    ))
                    .when(target_name.is_some(), |d| {
                        d.child(
                            div()
                                .flex()
                                .items_center()
                                .justify_center()
                                .h(px(20.))
                                .px(px(7.))
                                .rounded(px(if brass { 0. } else { 999. }))
                                .border_1()
                                .border_color(a(pal.line, 0.9))
                                .cursor_pointer()
                                .hover(move |s| s.bg(a(pal.accent, 0.08)))
                                .child(self.mono(
                                    "ADD TO ROOT",
                                    if brass { 6. } else { 7. },
                                    c(pal.text_2),
                                ))
                                .on_mouse_down(MouseButton::Left, cx.listener(
                                    move |this, _, window, cx| {
                                        if let Some(editor) = this.habit_editor.as_mut() {
                                            if editor.id.is_some() {
                                                editor.checklist_target = editor.id;
                                            } else {
                                                editor.pending_target = None;
                                            }
                                        }
                                        this.habit_checklist_focus.focus(window, cx);
                                        cx.notify();
                                    },
                                )),
                        )
                    }),
            );

        if nodes.is_empty() {
            panel = panel.child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(3.))
                    .py(px(8.))
                    .child(
                        self.t(
                            "No checklist items yet.",
                            if brass { 11. } else { 11.5 },
                            c(pal.text_2),
                        ),
                    )
                    .child(self.mono(
                        "ITEMS ARE HABITS THEMSELVES · NEST THEM AS DEEP AS YOU LIKE",
                        if brass { 6. } else { 7. },
                        c(pal.text_3),
                    )),
            );
        } else {
            panel = panel.child(self.checklist_node_rows(
                &nodes,
                0,
                target_existing,
                pending_target,
                id_opt,
                window,
                cx,
            ));
            panel = panel.child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(self.mono(
                        format!(
                            "{leaf_total} LEAF ITEM{}",
                            if leaf_total == 1 { "" } else { "S" }
                        ),
                        if brass { 6.2 } else { 7.2 },
                        c(pal.text_3),
                    ))
                    .child(self.mono(
                        "THE WHOLE HABIT IS DONE WHEN EVERY LEAF IS TICKED",
                        if brass { 6.2 } else { 7.2 },
                        c(pal.text_3),
                    )),
            );
        }

        // composer
        let focused = self.habit_checklist_focus.is_focused(window);
        let placeholder = if target_name.is_some() {
            "Type a sub-item and press Enter"
        } else {
            "Type a checklist item and press Enter"
        };
        let composer_field = TextField::new(
            "habit.checklist",
            &checklist_input,
            placeholder,
            self.habit_checklist_focus.clone(),
            focused,
            self.sans(),
            if brass { 11. } else { 11.5 },
            c(pal.text),
            c(pal.text_3),
            c(pal.accent),
            a(pal.accent, 0.22),
        );
        let field = div()
            .flex()
            .items_center()
            .gap(px(7.))
            .h(px(36.))
            .px(px(10.))
            .rounded(px(if brass { 1. } else { 9. }))
            .border_1()
            .border_color(if focused { c(pal.accent) } else { c(pal.line_2) })
            .bg(if brass {
                a(0xFFFFFF, 0.02)
            } else {
                c(pal.surface)
            })
            .cursor_text()
            .child(icons::icon("plus", 11.0, c(pal.accent)))
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .child(self.text_input(
                        composer_field,
                        TextCallbacks::change(|this, text| {
                            if let Some(editor) = this.habit_editor.as_mut() {
                                editor.checklist_input = text;
                            }
                        })
                        .on_enter(|this, window, cx| {
                            this.add_habit_checklist_item(window, cx)
                        })
                        .on_escape(|this, _, cx| this.close_habit_editor(cx)),
                        cx,
                    )),
            );
        let add_button = div()
            .flex()
            .items_center()
            .justify_center()
            .h(px(32.))
            .px(px(11.))
            .rounded(px(if brass { 0. } else { 999. }))
            .bg(c(pal.accent))
            .cursor_pointer()
            .hover(move |s| s.bg(c(pal.accent_2)))
            .child(self.mono(
                "ADD",
                if brass { 6.5 } else { 7.5 },
                c(pal.on_accent),
            ))
            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, window, cx| {
                this.add_habit_checklist_item(window, cx)
            }));
        panel = panel.child(
            div()
                .flex()
                .items_center()
                .gap(px(7.))
                .child(div().flex_1().min_w(px(0.)).child(field))
                .child(add_button),
        );

        let hint = if id_opt.is_some() {
            "ITEMS ARE REAL HABITS · OPEN ONE WITH THE PENCIL TO GIVE IT A GOAL OR TURN IT INTO A CHECKLIST"
        } else {
            "ITEMS ARE SAVED AS HABITS WHEN YOU SAVE THIS CHECKLIST · ADD SUB-ITEMS WITH THE + ON ANY ROW"
        };
        panel.child(self.mono(
            hint,
            if brass { 6.0 } else { 7.0 },
            c(pal.text_3),
        ))
        .into_any_element()
    }

    #[allow(clippy::too_many_arguments)]
    fn checklist_node_rows(
        &mut self,
        nodes: &[CheckNode],
        depth: usize,
        target_existing: Option<i64>,
        target_pending: Option<usize>,
        parent_id: Option<i64>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        let mut col = div().flex().flex_col().gap(px(2.));
        for node in nodes.to_vec() {
            let tone = crate::app::habit_tone(&pal, &node.tone);
            let is_group = !node.children.is_empty() || node.mode == "checklist";
            let leaf_count = check_node_leaf_count(&node);
            let active = if node.id.is_some() {
                target_existing == node.id
            } else {
                target_pending == node.key
            };
            let summary = if is_group {
                format!(
                    "{} ITEM{}",
                    leaf_count,
                    if leaf_count == 1 { "" } else { "S" }
                )
            } else if node.mode == "checklist" {
                "TICK TO COMPLETE".to_string()
            } else if node.unit == "done" && (node.goal - 1.0).abs() < 0.001 {
                "ONE TICK".to_string()
            } else {
                format!("{} {}", trim_num(node.goal), node.unit.to_uppercase())
            };
            let existing_id = node.id;
            let pending_key = node.key;
            let mut row = div()
                .flex()
                .items_center()
                .gap(px(6.))
                .pl(px(depth as f32 * 18. + 6.))
                .pr(px(5.))
                .py(px(5.))
                .rounded(px(if brass { 0. } else { 7. }))
                .border_1()
                .border_color(if active {
                    c(pal.accent)
                } else {
                    a(pal.line, 0.0)
                })
                .bg(if active {
                    a(pal.accent, if brass { 0.12 } else { 0.07 })
                } else {
                    a(0x000000, 0.0)
                })
                .child(icons::icon(
                    if is_group { "layers" } else { "check" },
                    10.0,
                    tone,
                ))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .child(
                            self.t(node.name.clone(), if brass { 11. } else { 11.5 }, c(pal.text))
                                .text_ellipsis(),
                        ),
                )
                .child(self.mono(
                    summary,
                    if brass { 6.0 } else { 7.0 },
                    c(pal.text_3),
                ));

            if let Some(id) = existing_id {
                row = row.child(
                    div()
                        .flex()
                        .items_center()
                        .justify_center()
                        .w(px(22.))
                        .h(px(22.))
                        .rounded(px(if brass { 0. } else { 6. }))
                        .cursor_pointer()
                        .hover(move |s| s.bg(a(pal.accent, 0.10)))
                        .child(icons::icon("pencil", 9.5, c(pal.text_3)))
                        .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, window, cx| {
                            cx.stop_propagation();
                            this.open_habit_editor(id, window, cx)
                        })),
                );
            }

            let target_id = existing_id;
            let target_key = pending_key;
            row = row.child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .w(px(22.,))
                    .h(px(22.))
                    .rounded(px(if brass { 0. } else { 6. }))
                    .cursor_pointer()
                    .hover(move |s| s.bg(a(pal.accent, 0.10)))
                    .child(icons::icon("plus", 9.5, c(pal.text_2)))
                    .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, window, cx| {
                        cx.stop_propagation();
                        if let Some(editor) = this.habit_editor.as_mut() {
                            if editor.id.is_some() {
                                if target_id.is_some() {
                                    editor.checklist_target = target_id;
                                }
                            } else {
                                editor.pending_target = target_key;
                            }
                        }
                        this.habit_checklist_focus.focus(window, cx);
                        cx.notify();
                    })),
            );

            row = row.child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .w(px(22.))
                    .h(px(22.))
                    .rounded(px(if brass { 0. } else { 6. }))
                    .cursor_pointer()
                    .hover(move |s| s.bg(a(pal.plum, 0.12)))
                    .child(icons::icon("trash", 9.5, c(pal.text_3)))
                    .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                        cx.stop_propagation();
                        if let Some(id) = existing_id {
                            this.remove_habit_checklist_existing(id, cx);
                        } else if let Some(key) = pending_key {
                            this.remove_habit_checklist_pending(key, cx);
                        }
                    })),
            );

            col = col.child(row);
            if !node.children.is_empty() {
                col = col.child(self.checklist_node_rows(
                    &node.children,
                    depth + 1,
                    target_existing,
                    target_pending,
                    parent_id,
                    window,
                    cx,
                ));
            }
        }
        col.into_any_element()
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
            let day_input = TextField::new(
                "habit.day_input",
                &value,
                "0",
                self.habit_day_focus.clone(),
                focused,
                self.sans(),
                if brass { 10. } else { 11. },
                c(pal.text),
                c(pal.text_3),
                c(pal.accent),
                a(pal.accent, 0.22),
            )
            .filter(|ch| ch.is_ascii_digit() || ch == '.' || ch == ':')
            .max_chars(12);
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
                .cursor_text()
                .child(self.text_input(
                    day_input,
                    TextCallbacks::change(|this, text| {
                        if let Some(editor) = this.habit_editor.as_mut() {
                            editor.day_input = text;
                        }
                    })
                    .on_enter(|this, _, cx| this.save_habit_day(cx))
                    .on_escape(|this, _, cx| this.cancel_habit_day(cx)),
                    cx,
                ));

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
        &mut self,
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
        let max = match field {
            HabitDateField::Year => 4,
            HabitDateField::Month | HabitDateField::Day => 2,
        };
        let input = TextField::new(
            format!("habit.date.{field:?}"),
            value,
            "-",
            handle,
            focused,
            self.mono_font(),
            if brass { 9.5 } else { 10.5 },
            c(pal.text),
            c(pal.text_3),
            c(pal.accent),
            a(pal.accent, 0.22),
        )
        .filter(|ch| ch.is_ascii_digit())
        .max_chars(max);
        let changed = move |this: &mut Self, text: String| {
            if let Some(editor) = this.habit_editor.as_mut() {
                match field {
                    HabitDateField::Year => editor.date_year = text,
                    HabitDateField::Month => editor.date_month = text,
                    HabitDateField::Day => editor.date_day = text,
                }
            }
        };
        let enter_field = field;
        let callbacks = TextCallbacks::change(changed)
            .on_enter(move |this, window, cx| this.jump_habit_date(window, cx))
            .on_escape(move |this, _, cx| {
                let _ = enter_field;
                this.cancel_habit_day(cx)
            })
            .on_tab(move |this, backward, window, cx| {
                let next = match (enter_field, backward) {
                    (HabitDateField::Year, false) => HabitDateField::Month,
                    (HabitDateField::Month, false) => HabitDateField::Day,
                    (HabitDateField::Day, false) => HabitDateField::Year,
                    (HabitDateField::Year, true) => HabitDateField::Day,
                    (HabitDateField::Month, true) => HabitDateField::Year,
                    (HabitDateField::Day, true) => HabitDateField::Month,
                };
                this.habit_date_focus(next).clone().focus(window, cx);
                cx.notify();
            });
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
            .child(self.text_input(input, callbacks, cx))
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
        &mut self,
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
        let mut input = TextField::new(
            format!("habit.{field:?}"),
            value,
            placeholder,
            handle,
            focused,
            self.sans(),
            size,
            c(pal.text),
            c(pal.text_3),
            c(pal.accent),
            a(pal.accent, 0.22),
        );
        if rows > 1 {
            input = input.multiline(rows);
        }
        if field == HabitField::Name {
            input = input.weight(FontWeight::MEDIUM);
        }
        let changed = move |this: &mut Self, text: String| {
            if let Some(editor) = this.habit_editor.as_mut() {
                match field {
                    HabitField::Name => editor.name = text,
                    HabitField::Unit => editor.unit = text,
                    HabitField::Goal => editor.goal = text,
                    HabitField::Step => editor.step = text,
                    HabitField::Reminder => editor.reminder = text,
                    HabitField::Note => editor.note = text,
                }
            }
        };
        let enter_field = field;
        let tab_field = field;
        let callbacks = TextCallbacks::change(changed)
            .on_enter(move |this, window, cx| {
                this.habit_field = enter_field;
                let simple = this
                    .habit_editor
                    .as_ref()
                    .map(|e| e.mode == "checklist" || e.mode == "boolean")
                    .unwrap_or(false);
                let next = match enter_field {
                    HabitField::Name if simple => HabitField::Note,
                    HabitField::Name => HabitField::Unit,
                    HabitField::Unit => HabitField::Goal,
                    HabitField::Goal => HabitField::Step,
                    HabitField::Step => HabitField::Note,
                    HabitField::Reminder => HabitField::Note,
                    HabitField::Note => HabitField::Note,
                };
                this.habit_goto(next, window, cx);
            })
            .on_escape(move |this, _, cx| this.close_habit_editor(cx))
            .on_tab(move |this, backward, window, cx| {
                this.habit_field = tab_field;
                let simple = this
                    .habit_editor
                    .as_ref()
                    .map(|e| e.mode == "checklist" || e.mode == "boolean")
                    .unwrap_or(false);
                let order: &[HabitField] = if simple {
                    &[HabitField::Name, HabitField::Note]
                } else {
                    &[
                        HabitField::Name,
                        HabitField::Unit,
                        HabitField::Goal,
                        HabitField::Step,
                        HabitField::Note,
                    ]
                };
                let Some(index) = order.iter().position(|f| *f == tab_field) else {
                    return;
                };
                let next = if backward {
                    order[(index + order.len() - 1) % order.len()]
                } else {
                    order[(index + 1) % order.len()]
                };
                this.habit_field = next;
                this.habit_goto(next, window, cx);
            });
        let field_view = self.text_input(input, callbacks, cx);

        let mut boxed = div()
            .flex()
            .flex_col()
            .px(px(if brass { 10. } else { 11. }))
            .py(px(if brass { 7. } else { 8. }))
            .rounded(px(if brass { 1. } else { 10. }))
            .border_1()
            .border_color(if focused { c(pal.accent) } else { c(pal.line) })
            .bg(if brass { a(0xFFFFFF, 0.015) } else { c(pal.bg_soft) })
            .cursor_text()
            .child(field_view);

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

#[derive(Clone)]
struct CheckNode {
    id: Option<i64>,
    key: Option<usize>,
    name: String,
    unit: String,
    goal: f64,
    mode: String,
    tone: String,
    children: Vec<CheckNode>,
}

fn build_existing_check_nodes(habits: &[Habit], parent_id: i64, tone: &str) -> Vec<CheckNode> {
    habits
        .iter()
        .filter(|h| h.parent_id == Some(parent_id))
        .map(|h| CheckNode {
            id: Some(h.id),
            key: None,
            name: h.name.clone(),
            unit: h.unit.clone(),
            goal: h.goal,
            mode: h.mode.clone(),
            tone: if h.tone.is_empty() {
                tone.to_string()
            } else {
                h.tone.clone()
            },
            children: build_existing_check_nodes(habits, h.id, &h.tone),
        })
        .collect()
}

fn build_pending_check_nodes(
    items: &[ChecklistItemDraft],
    parent: Option<usize>,
    tone: &str,
) -> Vec<CheckNode> {
    items
        .iter()
        .filter(|item| item.parent == parent)
        .map(|item| CheckNode {
            id: None,
            key: Some(item.key),
            name: item.name.clone(),
            unit: "done".to_string(),
            goal: 1.0,
            mode: "quantity".to_string(),
            tone: tone.to_string(),
            children: build_pending_check_nodes(items, Some(item.key), tone),
        })
        .collect()
}

fn check_node_leaf_count(node: &CheckNode) -> usize {
    if node.children.is_empty() {
        1
    } else {
        node.children.iter().map(check_node_leaf_count).sum()
    }
}

