//! The task edit modal: every parameter, markdown notes, tags, nesting and time.

use crate::icons;
use crate::model::*;
use crate::state::*;
use crate::text_input::{TextCallbacks, TextField};
use crate::theme::{a, c};
use gpui_kit::prelude::*;
use gpui_kit::*;

impl Lattice {
    pub(crate) fn task_editor(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        if self.editor.is_none() {
            return div().into_any_element();
        }

        let (id_opt, title, description, notes, status, priority, project_ids, tags, new_tags, tags_open, _preview, pinned, category_id, repeat, repeat_interval, repeat_days, repeat_anchor, subtask, minutes, error, due_date, start_date, snooze_until, blocked_by) = {
            let e = self.editor.as_ref().unwrap();
            (
                e.id,
                e.title.clone(),
                e.description.clone(),
                e.notes.clone(),
                e.status,
                e.priority,
                e.project_ids.clone(),
                e.tags.clone(),
                e.new_tags.clone(),
                e.tags_open,
                e.preview,
                e.pinned,
                e.category_id,
                e.repeat.clone(),
                e.repeat_interval,
                e.repeat_days,
                e.repeat_anchor.clone(),
                e.subtask.clone(),
                e.minutes.clone(),
                e.error.clone(),
                e.due_date.clone(),
                e.start_date.clone(),
                e.snooze_until.clone(),
                e.blocked_by.clone(),
            )
        };
        let total = id_opt.map(|id| self.time_for_task(id)).unwrap_or(0);
        let running = id_opt
            .map(|id| {
                self.running_entry()
                    .map(|e| e.task_id == Some(id))
                    .unwrap_or(false)
            })
            .unwrap_or(false);
        let editing = id_opt.is_some();
        let task_reminders: Vec<(String, String, FocusHandle, FocusHandle)> = self
            .editor
            .as_ref()
            .map(|e| {
                e.reminders
                    .iter()
                    .map(|r| (r.at.clone(), r.note.clone(), r.at_focus.clone(), r.note_focus.clone()))
                    .collect()
            })
            .unwrap_or_default();

        let mut body = div()
            .flex()
            .flex_col()
            .gap(px(14.))
            .id("editor-scroll")
            .max_h(px(640.))
            .overflow_y_scroll()
            .pr(px(4.));

        body = body
            .child(self.ed_field(
                "TITLE",
                EditField::Title,
                &title,
                "What needs doing?",
                if brass { 14. } else { 15. },
                1,
                window,
                cx,
            ))
            .child(self.ed_field(
                "DESCRIPTION",
                EditField::Description,
                &description,
                "One line of context",
                11.5,
                1,
                window,
                cx,
            ));

        // status
        body = body.child(self.ed_section(
            "STATUS",
            self.ed_status_grid(status, cx),
        ));

        // priority
        body = body.child(self.ed_section(
            "PRIORITY",
            self.ed_priority_row(priority, cx),
        ));

        // category
        let mut category_row = div().flex().flex_wrap().gap(px(5.));
        let none_active = category_id.is_none();
        category_row = category_row.child(
            div()
                .px(px(9.))
                .py(px(4.))
                .rounded(px(if brass { 0. } else { 999. }))
                .border_1()
                .border_color(if none_active { c(pal.accent) } else { a(pal.line, 0.95) })
                .bg(if none_active {
                    if brass {
                        a(pal.accent, 0.12)
                    } else {
                        c(pal.accent)
                    }
                } else {
                    a(0x000000, 0.0)
                })
                .cursor_pointer()
                .child(
                    self.t(
                        "Uncategorised",
                        if brass { 9. } else { 10. },
                        if none_active {
                            if brass { c(pal.accent) } else { c(pal.bg) }
                        } else {
                            c(pal.text_2)
                        },
                    ),
                )
                .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                    if let Some(editor) = this.editor.as_mut() {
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
                    .px(px(9.))
                    .py(px(4.))
                    .rounded(px(if brass { 0. } else { 999. }))
                    .border_1()
                    .border_color(if active { tone } else { a(pal.line, 0.95) })
                    .bg(if active {
                        if brass {
                            tone.opacity(0.14)
                        } else {
                            tone
                        }
                    } else {
                        a(0x000000, 0.0)
                    })
                    .cursor_pointer()
                    .child(icons::icon(
                        &category.icon,
                        10.0,
                        if active && !brass { c(pal.bg) } else { tone },
                    ))
                    .child(self.t(
                        category.name.clone(),
                        if brass { 9. } else { 10. },
                        if active {
                            if brass { tone } else { c(pal.bg) }
                        } else {
                            c(pal.text_2)
                        },
                    ))
                    .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                        if let Some(editor) = this.editor.as_mut() {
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
        if self.categories.is_empty() {
            category_row = category_row.child(self.mono(
                "NO CATEGORIES YET — CREATE SOME ON THE CATEGORIES PAGE",
                if brass { 7. } else { 8. },
                c(pal.text_3),
            ));
        }
        body = body.child(self.ed_section("CATEGORY", category_row));

        // repeat / recurrence
        let today_date = chrono::Local::now().date_naive();
        let today_stamp = today_date.format("%Y-%m-%d").to_string();
        let mut repeat_row = div().flex().flex_col().gap(px(8.));
        let mut repeat_chips = div().flex().items_center().flex_wrap().gap(px(5.));
        for (key, label) in [
            ("none", "Never"),
            ("day", "Daily"),
            ("week", "Weekly"),
            ("month", "Monthly"),
            ("year", "Yearly"),
        ] {
            let active = repeat == key;
            let key_owned = key.to_string();
            let today_for_click = today_stamp.clone();
            repeat_chips = repeat_chips.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(5.))
                    .px(px(9.))
                    .py(px(4.))
                    .rounded(px(if brass { 0. } else { 999. }))
                    .border_1()
                    .border_color(if active { c(pal.teal) } else { a(pal.line, 0.95) })
                    .bg(if active {
                        if brass {
                            a(pal.teal, 0.14)
                        } else {
                            c(pal.teal)
                        }
                    } else {
                        a(0x000000, 0.0)
                    })
                    .cursor_pointer()
                    .child(self.t(
                        label,
                        if brass { 9. } else { 10. },
                        if active {
                            if brass { c(pal.teal) } else { c(pal.bg) }
                        } else {
                            c(pal.text_2)
                        },
                    ))
                    .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                        if let Some(editor) = this.editor.as_mut() {
                            editor.repeat = key_owned.clone();
                            editor.repeat_interval = editor.repeat_interval.max(1);
                            if key_owned == "none" {
                                editor.repeat_anchor.clear();
                            } else {
                                editor.repeat_anchor = today_for_click.clone();
                            }
                        }
                        cx.notify();
                    })),
            );
        }
        repeat_row = repeat_row.child(repeat_chips);
        if repeat != "none" {
            let n = repeat_interval.max(1);
            let next_preview = next_repeat_date(
                &repeat,
                n,
                repeat_days,
                today_date,
                today_date,
            );
            let mut interval_row = div().flex().items_center().flex_wrap().gap(px(8.));
            interval_row = interval_row
                .child(self.mono("EVERY", if brass { 6.5 } else { 7.5 }, c(pal.text_3)))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_center()
                        .w(px(22.))
                        .h(px(22.))
                        .rounded(px(if brass { 1. } else { 6. }))
                        .border_1()
                        .border_color(c(pal.line_2))
                        .cursor_pointer()
                        .hover(move |s| s.bg(a(pal.teal, 0.10)))
                        .child(icons::icon("minus", 9.0, c(pal.text_2)))
                        .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                            if let Some(editor) = this.editor.as_mut() {
                                editor.repeat_interval = (editor.repeat_interval - 1).max(1);
                            }
                            cx.notify();
                        })),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_center()
                        .min_w(px(26.))
                        .h(px(24.))
                        .px(px(5.))
                        .rounded(px(if brass { 1. } else { 6. }))
                        .bg(if brass { a(0xFFFFFF, 0.04) } else { c(pal.bg_soft) })
                        .child(self.t(
                            n.to_string(),
                            if brass { 11. } else { 12. },
                            c(pal.text),
                        )),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_center()
                        .w(px(22.))
                        .h(px(22.))
                        .rounded(px(if brass { 1. } else { 6. }))
                        .border_1()
                        .border_color(c(pal.line_2))
                        .cursor_pointer()
                        .hover(move |s| s.bg(a(pal.teal, 0.10)))
                        .child(icons::icon("plus", 9.0, c(pal.text_2)))
                        .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                            if let Some(editor) = this.editor.as_mut() {
                                editor.repeat_interval = (editor.repeat_interval + 1).min(999);
                            }
                            cx.notify();
                        })),
                )
                .child(self.mono(
                    repeat_unit_noun(&repeat, n).to_uppercase(),
                    if brass { 6.5 } else { 7.5 },
                    c(pal.text_2),
                ))
                .child(div().flex_1())
                .child(
                    self.mono(
                        format!("NEXT · {}", next_preview.format("%d %b %Y").to_string().to_uppercase()),
                        if brass { 6.2 } else { 7.2 },
                        c(pal.teal),
                    ),
                );
            repeat_row = repeat_row.child(interval_row);
            if repeat == "week" {
                let mut weekday_row = div().flex().items_center().gap(px(4.));
                for (bit, label) in ["M", "T", "W", "T", "F", "S", "S"].iter().enumerate() {
                    let on = repeat_days & (1 << bit) != 0;
                    let bit = bit as u8;
                    weekday_row = weekday_row.child(
                        div()
                            .flex()
                            .items_center()
                            .justify_center()
                            .w(px(26.))
                            .h(px(24.))
                            .rounded(px(if brass { 0. } else { 7. }))
                            .border_1()
                            .border_color(if on { c(pal.teal) } else { a(pal.line, 0.95) })
                            .bg(if on {
                                if brass {
                                    a(pal.teal, 0.16)
                                } else {
                                    c(pal.teal)
                                }
                            } else {
                                a(0x000000, 0.0)
                            })
                            .cursor_pointer()
                            .child(self.mono(
                                label.to_string(),
                                if brass { 7. } else { 7.5 },
                                if on {
                                    if brass { c(pal.teal) } else { c(pal.bg) }
                                } else {
                                    c(pal.text_3)
                                },
                            ))
                            .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                                if let Some(editor) = this.editor.as_mut() {
                                    editor.repeat_days ^= 1 << bit;
                                }
                                cx.notify();
                            })),
                    );
                }
                weekday_row = weekday_row.child(self.mono(
                    if repeat_days == 0 {
                        "ANY DAY · OR PICK WEEKDAYS"
                    } else {
                        "REPEATS ON THESE DAYS"
                    },
                    if brass { 6.2 } else { 7.2 },
                    c(pal.text_3),
                ));
                repeat_row = repeat_row.child(weekday_row);
            }
            repeat_row = repeat_row.child(self.mono(
                if repeat_anchor.is_empty() {
                    "THE NEXT COPY IS CREATED WHEN THIS ONE IS MARKED DONE"
                } else if repeat_anchor == today_stamp {
                    "COMPLETING THIS CREATES THE NEXT COPY · THIS ONE STAYS IN DONE"
                } else {
                    "A COPY IS ALREADY SCHEDULED · COMPLETING THIS CREATES THE FOLLOWING ONE"
                },
                if brass { 6.2 } else { 7.2 },
                c(pal.text_3),
            ));
        } else {
            repeat_row = repeat_row.child(self.mono(
                "NO REPEAT · TURN THIS ON TO GET A FRESH COPY WHEN THE TASK IS DONE",
                if brass { 6.2 } else { 7.2 },
                c(pal.text_3),
            ));
        }
        body = body.child(self.ed_section("REPEAT", repeat_row));

        // planning: due date and start date
        let today_date = chrono::Local::now().date_naive();
        let date_iso = |offset: i64| {
            (today_date + chrono::Duration::days(offset))
                .format("%Y-%m-%d")
                .to_string()
        };
        let due_focused = self.editor_due_focus.is_focused(window);
        let start_focused = self.editor_start_focus.is_focused(window);
        let due_input = TextField::new(
            "editor.planning.due",
            due_date.clone(),
            "YYYY-MM-DD",
            self.editor_due_focus.clone(),
            due_focused,
            self.mono_font(),
            if brass { 9.6 } else { 10.2 },
            c(pal.text),
            c(pal.text_3),
            c(pal.plum),
            a(pal.plum, 0.22),
        )
        .filter(|ch| ch.is_ascii_digit() || ch == '-')
        .max_chars(10);
        let due_callbacks = TextCallbacks::change(|this, text| {
            if let Some(editor) = this.editor.as_mut() {
                editor.due_date = text;
            }
        })
        .on_escape(|this, _, cx| this.close_editor(cx))
        .on_enter(|this, _, cx| this.save_editor(cx))
        .on_tab(|_, backward, window, cx| {
            if backward {
                window.focus_prev(cx);
            } else {
                window.focus_next(cx);
            }
        });
        let start_input = TextField::new(
            "editor.planning.start",
            start_date.clone(),
            "YYYY-MM-DD",
            self.editor_start_focus.clone(),
            start_focused,
            self.mono_font(),
            if brass { 9.6 } else { 10.2 },
            c(pal.text),
            c(pal.text_3),
            c(pal.teal),
            a(pal.teal, 0.22),
        )
        .filter(|ch| ch.is_ascii_digit() || ch == '-')
        .max_chars(10);
        let start_callbacks = TextCallbacks::change(|this, text| {
            if let Some(editor) = this.editor.as_mut() {
                editor.start_date = text;
            }
        })
        .on_escape(|this, _, cx| this.close_editor(cx))
        .on_enter(|this, _, cx| this.save_editor(cx))
        .on_tab(|_, backward, window, cx| {
            if backward {
                window.focus_prev(cx);
            } else {
                window.focus_next(cx);
            }
        });
        let date_box = |focused: bool,
                        color: gpui_kit::Hsla,
                        field: Div,
                        this: &Self| {
            div()
                .flex()
                .items_center()
                .w(px(118.))
                .px(px(8.))
                .py(px(5.))
                .rounded(px(if brass { 1. } else { 8. }))
                .border_1()
                .border_color(if focused {
                    color
                } else {
                    c(pal.line_2)
                })
                .bg(if brass {
                    a(0xFFFFFF, 0.02)
                } else {
                    c(pal.bg_soft)
                })
                .cursor_text()
                .child(field)
                .font_family(this.mono_font())
        };
        let mut plan_row = div().flex().items_center().gap(px(7.));
        plan_row = plan_row
            .child(self.mono(
                "DUE",
                if brass { 6.4 } else { 7.2 },
                c(pal.plum),
            ))
            .child(date_box(
                due_focused,
                c(pal.plum),
                self.text_input(due_input, due_callbacks, cx),
                self,
            ))
            .child(self.mono(
                "START",
                if brass { 6.4 } else { 7.2 },
                c(pal.teal),
            ))
            .child(date_box(
                start_focused,
                c(pal.teal),
                self.text_input(start_input, start_callbacks, cx),
                self,
            ));
        if let Some(badge) = crate::views::planning::due_badge(&due_date, today_date) {
            plan_row = plan_row.child(self.mono(
                badge.0.to_uppercase(),
                if brass { 6.4 } else { 7.2 },
                if badge.1 == crate::views::planning::DueTone::Overdue {
                    c(pal.accent)
                } else if badge.1 == crate::views::planning::DueTone::Later {
                    c(pal.text_3)
                } else {
                    c(pal.plum)
                },
            ));
        }
        let mut chip_row = div().flex().items_center().flex_wrap().gap(px(5.));
        for (label, value, tone) in [
            ("TODAY", date_iso(0), c(pal.plum)),
            ("TOMORROW", date_iso(1), c(pal.plum)),
            ("NEXT WEEK", date_iso(7), c(pal.plum)),
            ("CLEAR DUE", String::new(), c(pal.text_3)),
        ] {
            chip_row = chip_row.child(
                div()
                    .flex()
                    .items_center()
                    .h(px(22.))
                    .px(px(8.))
                    .rounded(px(if brass { 0. } else { 999. }))
                    .border_1()
                    .border_color(c(pal.line_2))
                    .cursor_pointer()
                    .hover(move |s| s.bg(a(pal.plum, 0.1)).border_color(c(pal.plum)))
                    .child(self.mono(label, if brass { 5.8 } else { 6.6 }, tone))
                    .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                        if let Some(editor) = this.editor.as_mut() {
                            editor.due_date = value.clone();
                        }
                        cx.notify();
                    })),
            );
        }
        chip_row = chip_row.child(
            div().w(px(8.)).h(px(1.)).bg(a(pal.line, 0.8)),
        );
        for (label, value, tone) in [
            ("START TODAY", date_iso(0), c(pal.teal)),
            ("START TOMORROW", date_iso(1), c(pal.teal)),
            ("CLEAR START", String::new(), c(pal.text_3)),
        ] {
            chip_row = chip_row.child(
                div()
                    .flex()
                    .items_center()
                    .h(px(22.))
                    .px(px(8.))
                    .rounded(px(if brass { 0. } else { 999. }))
                    .border_1()
                    .border_color(c(pal.line_2))
                    .cursor_pointer()
                    .hover(move |s| s.bg(a(pal.teal, 0.1)).border_color(c(pal.teal)))
                    .child(self.mono(label, if brass { 5.8 } else { 6.6 }, tone))
                    .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                        if let Some(editor) = this.editor.as_mut() {
                            editor.start_date = value.clone();
                        }
                        cx.notify();
                    })),
            );
        }
        chip_row = chip_row.child(div().w(px(8.)).h(px(1.)).bg(a(pal.line, 0.8)));
        for (label, days, tone) in [
            ("SNOOZE 1D", 1, c(pal.plum)),
            ("SNOOZE 3D", 3, c(pal.plum)),
            ("CLEAR SNOOZE", 0, c(pal.text_3)),
        ] {
            let value = if days > 0 { date_iso(days) } else { String::new() };
            chip_row = chip_row.child(
                div()
                    .flex()
                    .items_center()
                    .h(px(22.))
                    .px(px(8.))
                    .rounded(px(if brass { 0. } else { 999. }))
                    .border_1()
                    .border_color(c(pal.line_2))
                    .cursor_pointer()
                    .hover(move |s| s.bg(a(pal.plum, 0.1)).border_color(c(pal.plum)))
                    .child(self.mono(label, if brass { 5.8 } else { 6.6 }, tone))
                    .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                        if let Some(editor) = this.editor.as_mut() {
                            editor.snooze_until = value.clone();
                        }
                        cx.notify();
                    })),
            );
        }
        let snoozed_now =
            crate::views::planning::is_snoozed(&snooze_until, today_date);
        if snoozed_now {
            plan_row = plan_row.child(self.mono(
                format!("SNOOZED UNTIL {}", snooze_until),
                if brass { 6.2 } else { 7.0 },
                c(pal.plum),
            ));
        }
        body = body.child(self.ed_section(
            "PLANNING",
            div()
                .flex()
                .flex_col()
                .gap(px(7.))
                .child(plan_row)
                .child(chip_row)
                .child(self.mono(
                    "DUE DATES FEED THE TODAY AGENDA · START HIDES A TASK FROM THE AGENDA UNTIL THAT DAY",
                    if brass { 6.0 } else { 6.8 },
                    c(pal.text_3),
                )),
        ));

        // templates: apply or save a reusable draft
        let mut tpl_row = div().flex().flex_wrap().items_center().gap(px(5.));
        for template in self.templates.clone() {
            let tpl_name = template.name.clone();
            tpl_row = tpl_row.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(4.))
                    .h(px(24.))
                    .px(px(8.))
                    .rounded(px(if brass { 0. } else { 999. }))
                    .border_1()
                    .border_color(a(pal.line_2, 0.9))
                    .cursor_pointer()
                    .hover(move |s| s.bg(a(pal.accent, 0.08)).border_color(c(pal.accent)))
                    .child(icons::icon("book", 9.0, c(pal.accent)))
                    .child(self.mono(
                        template.name.to_uppercase(),
                        if brass { 6.4 } else { 7.2 },
                        c(pal.text_2),
                    ))
                    .child(
                        div()
                            .cursor_pointer()
                            .p(px(1.))
                            .child(icons::icon("x", 7.5, c(pal.text_3)))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |this, _, _, cx| {
                                    cx.stop_propagation();
                                    this.delete_template(&tpl_name, cx);
                                }),
                            ),
                    )
                    .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                        this.apply_template_to_editor(&template.name, cx)
                    })),
            );
        }
        tpl_row = tpl_row.child(
            div()
                .flex()
                .items_center()
                .gap(px(4.))
                .h(px(24.))
                .px(px(9.))
                .rounded(px(if brass { 0. } else { 999. }))
                .border_1()
                .border_color(c(pal.accent))
                .cursor_pointer()
                .hover(move |s| s.bg(a(pal.accent, 0.1)))
                .child(icons::icon("plus", 9.0, c(pal.accent)))
                .child(self.mono(
                    "SAVE AS TEMPLATE",
                    if brass { 6.4 } else { 7.2 },
                    c(pal.accent),
                ))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _, _, cx| this.save_editor_as_template(cx)),
                ),
        );
        body = body.child(self.ed_section(
            "TEMPLATES",
            div()
                .flex()
                .flex_col()
                .gap(px(6.))
                .child(tpl_row)
                .child(self.mono(
                    "THE TITLE NAMES THE TEMPLATE · CLICK ONE TO APPLY · X REMOVES IT",
                    if brass { 6.0 } else { 6.8 },
                    c(pal.text_3),
                )),
        ));

        // dependencies: blockers that should finish first
        let mut dep_block = div().flex().flex_col().gap(px(6.));
        if let Some(task_id) = id_opt {
            let mut dep_row = div().flex().flex_wrap().gap(px(5.));
            let candidates: Vec<(i64, String, bool)> = self
                .tasks
                .iter()
                .filter(|task| {
                    task.id != task_id
                        && (!task.status.settled() || blocked_by.contains(&task.id))
                })
                .take(28)
                .map(|task| {
                    let clean = crate::views::markdown::strip_markdown_inline(&task.title);
                    let mut label: String = clean.trim().chars().take(26).collect();
                    if clean.trim().chars().count() > 26 {
                        label.push('…');
                    }
                    (task.id, label, blocked_by.contains(&task.id))
                })
                .collect();
            for (candidate, label, chosen) in candidates {
                dep_row = dep_row.child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(4.))
                        .px(px(8.))
                        .py(px(4.))
                        .rounded(px(if brass { 0. } else { 999. }))
                        .border_1()
                        .border_color(if chosen {
                            c(pal.accent)
                        } else {
                            a(pal.line_2, 0.9)
                        })
                        .bg(if chosen {
                            a(pal.accent, 0.10)
                        } else {
                            a(0x000000, 0.0)
                        })
                        .cursor_pointer()
                        .hover(move |s| s.bg(a(pal.accent, 0.08)))
                        .child(icons::icon(
                            if chosen { "check" } else { "plus" },
                            8.0,
                            if chosen { c(pal.accent) } else { c(pal.text_3) },
                        ))
                        .child(self.t(
                            label,
                            if brass { 10.2 } else { 10.8 },
                            if chosen { c(pal.text) } else { c(pal.text_2) },
                        ))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _, _, cx| {
                                this.toggle_editor_dependency(candidate, cx)
                            }),
                        ),
                );
            }
            dep_block = dep_block
                .child(dep_row)
                .child(self.mono(
                    "BLOCKED TASKS SHOW A BADGE ON THE ROW · LOOPS ARE REFUSED",
                    if brass { 6.0 } else { 6.8 },
                    c(pal.text_3),
                ));
            if self.tasks.iter().all(|task| {
                task.id == task_id
                    || (task.status.settled() && !blocked_by.contains(&task.id))
            }) {
                dep_block = dep_block.child(self.mono(
                    "NO OTHER OPEN TASKS TO DEPEND ON YET",
                    if brass { 6.2 } else { 7.0 },
                    c(pal.text_3),
                ));
            }
        } else {
            dep_block = dep_block.child(self.mono(
                "SAVE THE TASK FIRST TO ADD DEPENDENCIES",
                if brass { 6.2 } else { 7.0 },
                c(pal.text_3),
            ));
        }
        body = body.child(self.ed_section("DEPENDS ON", dep_block));

        // reminders: multiple dated moments per task
        let mut reminder_rows = div().flex().flex_col().gap(px(6.));
        if task_reminders.is_empty() {
            reminder_rows = reminder_rows.child(self.mono(
                "NO REMINDERS · ADD ONE FOR A SPECIFIC DATE AND TIME",
                if brass { 6.5 } else { 7.5 },
                c(pal.text_3),
            ));
        }
        for (index, (at_value, note_value, at_focus, note_focus)) in task_reminders.into_iter().enumerate() {
            let at_focused = at_focus.is_focused(window);
            let note_focused = note_focus.is_focused(window);
            let at_input = TextField::new(
                format!("editor.reminder.at.{index}"),
                at_value,
                "2026-12-16 09:00",
                at_focus,
                at_focused,
                self.mono_font(),
                if brass { 10.0 } else { 10.5 },
                c(pal.text),
                c(pal.text_3),
                c(pal.teal),
                a(pal.teal, 0.22),
            )
            .filter(|ch| ch.is_ascii_digit() || ch == '-' || ch == ':' || ch == ' ')
            .max_chars(19);
            let note_input = TextField::new(
                format!("editor.reminder.note.{index}"),
                note_value,
                "note (optional)",
                note_focus,
                note_focused,
                self.sans(),
                if brass { 10.0 } else { 10.5 },
                c(pal.text),
                c(pal.text_3),
                c(pal.teal),
                a(pal.teal, 0.22),
            )
            .max_chars(120);
            let at_callbacks = TextCallbacks::change(move |this, text| {
                if let Some(editor) = this.editor.as_mut() {
                    if let Some(item) = editor.reminders.get_mut(index) {
                        item.at = text;
                    }
                }
            })
            .on_escape(|this, _, cx| this.close_editor(cx))
            .on_tab(|_, backward, window, cx| {
                if backward {
                    window.focus_prev(cx);
                } else {
                    window.focus_next(cx);
                }
            });
            let note_callbacks = TextCallbacks::change(move |this, text| {
                if let Some(editor) = this.editor.as_mut() {
                    if let Some(item) = editor.reminders.get_mut(index) {
                        item.note = text;
                    }
                }
            })
            .on_escape(|this, _, cx| this.close_editor(cx));
            reminder_rows = reminder_rows.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .child(icons::icon(
                        "bell",
                        11.0,
                        if at_focused || note_focused { c(pal.teal) } else { c(pal.text_3) },
                    ))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .w(px(182.))
                            .px(px(8.))
                            .py(px(5.))
                            .rounded(px(if brass { 1. } else { 8. }))
                            .border_1()
                            .border_color(if at_focused { c(pal.teal) } else { c(pal.line_2) })
                            .bg(if brass { a(0xFFFFFF, 0.02) } else { c(pal.bg_soft) })
                            .cursor_text()
                            .child(self.text_input(at_input, at_callbacks, cx)),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .flex_1()
                            .min_w(px(0.))
                            .px(px(8.))
                            .py(px(5.))
                            .rounded(px(if brass { 1. } else { 8. }))
                            .border_1()
                            .border_color(if note_focused { c(pal.teal) } else { c(pal.line_2) })
                            .bg(if brass { a(0xFFFFFF, 0.02) } else { c(pal.bg_soft) })
                            .cursor_text()
                            .child(self.text_input(note_input, note_callbacks, cx)),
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
                            .hover(move |s| s.bg(a(pal.plum, 0.12)))
                            .child(icons::icon("trash", 10.0, c(pal.text_3)))
                            .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                                this.remove_task_reminder(index, cx)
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
                            "ADD REMINDER",
                            if brass { 6.5 } else { 7.5 },
                            c(pal.teal),
                        ))
                        .on_mouse_down(MouseButton::Left, cx.listener(|this, _, window, cx| {
                            this.add_task_reminder(cx);
                            if let Some(reminder) = this
                                .editor
                                .as_ref()
                                .and_then(|editor| editor.reminders.last())
                            {
                                reminder.at_focus.focus(window, cx);
                            }
                            cx.notify();
                        })),
                )
                .child(self.mono(
                    "IN-APP TOASTS WHEN THE DATE AND TIME ARRIVE · DONE OR CANCELED TASKS STAY QUIET",
                    if brass { 6.0 } else { 7.0 },
                    c(pal.text_3),
                )),
        );
        body = body.child(self.ed_section("REMINDERS", reminder_rows));

        // projects
        let mut project_row = div().flex().flex_wrap().gap(px(5.));
        let mut any_project = false;
        let mut seen: Vec<i64> = Vec::new();
        for project in self.profile_projects() {
            any_project = true;
            seen.push(project.id);
            let pid = project.id;
            project_row = project_row.child(self.ed_toggle_chip(
                &project.name,
                project_ids.contains(&pid),
                crate::theme::tone_color(&pal, &project.tone),
                move |this: &mut Self, cx: &mut Context<Self>| {
                    if let Some(e) = this.editor.as_mut() {
                        if e.project_ids.contains(&pid) {
                            e.project_ids.retain(|p| *p != pid);
                        } else {
                            e.project_ids.push(pid);
                        }
                    }
                    cx.notify();
                },
                cx,
            ));
        }
        for pid in &project_ids {
            if seen.contains(pid) {
                continue;
            }
            if let Some(project) = self.projects.iter().find(|p| p.id == *pid) {
                project_row = project_row.child(self.ed_toggle_chip(
                    &project.name,
                    true,
                    crate::theme::tone_color(&pal, &project.tone),
                    {
                        let pid = *pid;
                        move |this: &mut Self, cx: &mut Context<Self>| {
                            if let Some(e) = this.editor.as_mut() {
                                e.project_ids.retain(|p| *p != pid);
                            }
                            cx.notify();
                        }
                    },
                    cx,
                ));
            }
        }
        if !any_project {
            project_row = project_row.child(self.mono(
                "NO PROJECTS IN THIS PROFILE",
                if brass { 7. } else { 8. },
                c(pal.text_3),
            ));
        }
        body = body.child(self.ed_section("PROJECTS", project_row));

        // tags
        let mut tag_heading = div().flex().items_center().gap(px(6.));
        for tag in &tags {
            tag_heading = tag_heading.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(5.))
                    .px(px(7.))
                    .py(px(3.))
                    .rounded(px(if brass { 0. } else { 999. }))
                    .bg(if brass { a(pal.blue, 0.10) } else { a(pal.blue, 0.09) })
                    .child(self.mono(
                        format!("#{tag}"),
                        if brass { 7.5 } else { 8.5 },
                        c(pal.blue),
                    ))
                    .child(
                        div()
                            .cursor_pointer()
                            .child(icons::icon("x", 8.0, c(pal.blue)))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener({
                                    let tag = tag.clone();
                                    move |this, _, _, cx| this.toggle_editor_tag(&tag, cx)
                                }),
                            ),
                    ),
            );
        }
        let mut tags_open_btn = div()
            .flex()
            .items_center()
            .gap(px(5.))
            .px(px(8.))
            .py(px(3.))
            .rounded(px(if brass { 0. } else { 999. }))
            .border_1()
            .border_color(c(pal.line_2))
            .cursor_pointer()
            .child(icons::icon("tag", 10.0, c(pal.text_2)))
            .child(self.mono(
                format!("TAGS ({})", tags.len()),
                if brass { 7. } else { 8. },
                c(pal.text_2),
            ));
        tags_open_btn = tags_open_btn.on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
            if let Some(e) = this.editor.as_mut() {
                e.tags_open = !e.tags_open;
            }
            cx.notify();
        }));
        tag_heading = tag_heading.child(tags_open_btn);
        body = body.child(self.ed_section("TAGS", tag_heading));

        if tags_open {
            let mut menu = div()
                .flex()
                .flex_col()
                .gap(px(8.))
                .p(px(10.))
                .rounded(px(if brass { 1. } else { 12. }))
                .border_1()
                .border_color(c(pal.line))
                .bg(if brass { a(0xFFFFFF, 0.02) } else { c(pal.surface_2) });

            let mut all = self.tag_counts().into_iter().map(|(t, _)| t).collect::<Vec<_>>();
            for tag in &tags {
                if !all.contains(tag) {
                    all.push(tag.clone());
                }
            }
            all.sort();
            let mut chips = div().flex().flex_wrap().gap(px(5.));
            if all.is_empty() {
                chips = chips.child(self.mono(
                    "NO TAGS YET · CREATE SOME BELOW",
                    if brass { 7. } else { 8. },
                    c(pal.text_3),
                ));
            }
            for tag in all {
                let active = tags.contains(&tag);
                chips = chips.child(
                    div()
                        .px(px(8.))
                        .py(px(3.))
                        .rounded(px(if brass { 0. } else { 999. }))
                        .border_1()
                        .border_color(if active { c(pal.blue) } else { a(pal.line, 0.9) })
                        .bg(if active {
                            if brass {
                                a(pal.blue, 0.12)
                            } else {
                                c(pal.blue)
                            }
                        } else {
                            a(0x000000, 0.0)
                        })
                        .cursor_pointer()
                        .child(self.mono(
                            format!("#{tag}"),
                            if brass { 7.5 } else { 8.5 },
                            if active {
                                if brass {
                                    c(pal.blue)
                                } else {
                                    c(pal.bg)
                                }
                            } else {
                                c(pal.text_2)
                            },
                        ))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener({
                                let tag = tag.clone();
                                move |this, _, _, cx| this.toggle_editor_tag(&tag, cx)
                            }),
                        ),
                );
            }
            menu = menu.child(chips);
            menu = menu.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .child(div().flex_1().min_w(px(0.)).child(self.ed_field(
                        "NEW TAGS · COMMA SEPARATED",
                        EditField::NewTags,
                        &new_tags,
                        "print, errands, ideas",
                        10.5,
                        1,
                        window,
                        cx,
                    )))
                    .child(self.ed_small_button("CREATE", {
                        move |this: &mut Self, cx: &mut Context<Self>| this.create_editor_tags(cx)
                    }, cx)),
            );
            body = body.child(menu);
        }

        // notes (rendered markdown lives in the task row's chevron details)
        body = body.child(
            div()
                .flex()
                .flex_col()
                .gap(px(7.))
                .child(self.mono(
                    "NOTES · MARKDOWN",
                    if brass { 7. } else { 8. },
                    c(pal.text_3),
                ))
                .child(self.ed_field(
                    "",
                    EditField::Notes,
                    &notes,
                    "Write in markdown — # heading, - bullet, **bold**, `code`, @task-44",
                    12.0,
                    6,
                    window,
                    cx,
                )),
        );

        // subtasks + time only exist once the task exists
        if let Some(task_id) = id_opt {
        let children: Vec<TaskItem> = self
            .tasks
            .iter()
            .filter(|t| t.parent_id == Some(task_id))
            .cloned()
            .collect();
        let mut sub_col = div().flex().flex_col().gap(px(4.));
        for child in &children {
            sub_col = sub_col.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .py(px(3.))
                    .child(self.status_badge(child.status, if brass { 16. } else { 17. }))
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .child(self.markdown_title(
                                &child.title,
                                if brass { 11. } else { 11.5 },
                                c(pal.text_2),
                                FontWeight::NORMAL,
                                window,
                                cx,
                            )),
                    )
                    .child(self.mono(
                        format!("#{}", child.id),
                        if brass { 7. } else { 8. },
                        c(pal.text_3),
                    )),
            );
        }
        if children.is_empty() {
            sub_col = sub_col.child(self.mono(
                "NO NESTED TASKS YET",
                if brass { 7. } else { 8. },
                c(pal.text_3),
            ));
        }
        sub_col = sub_col.child(
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .pt(px(4.))
                .child(div().flex_1().min_w(px(0.)).child(self.ed_field(
                    "",
                    EditField::Subtask,
                    &subtask,
                    "Add a nested task…",
                    10.5,
                    1,
                    window,
                    cx,
                )))
                .child(self.ed_small_button("NEST", {
                    move |this: &mut Self, cx: &mut Context<Self>| this.add_editor_subtask(cx)
                }, cx)),
        );
        body = body.child(self.ed_section(
            &format!("NESTED TASKS ({})", children.len()),
            sub_col,
        ));

        // time
        let mut time_row = div().flex().items_center().gap(px(8.)).flex_wrap();
        time_row = time_row.child(self.mono(
            fmt_duration(total),
            if brass { 12. } else { 12.5 },
            c(pal.text),
        ));
        time_row = time_row.child(self.mono(
            if running { "RUNNING" } else { "TRACKED" },
            if brass { 7. } else { 8. },
            if running { c(pal.accent) } else { c(pal.text_3) },
        ));
        time_row = time_row.child(div().w(px(120.)).child(self.ed_field(
            "",
            EditField::Minutes,
            &minutes,
            "25 or 1.5h",
            10.5,
            1,
            window,
            cx,
        )));
        time_row = time_row.child(self.ed_small_button("LOG", {
            move |this: &mut Self, cx: &mut Context<Self>| this.add_editor_minutes(cx)
        }, cx));
        time_row = time_row.child(self.ed_small_button(
            if running { "STOP" } else { "START" },
            move |this: &mut Self, cx: &mut Context<Self>| {
                this.toggle_timer(Some(task_id), None, cx)
            },
            cx,
        ));
        body = body.child(self.ed_section("TIME", time_row));
        }

        if let Some(err) = &error {
            body = body.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .child(icons::icon("alert", 10.0, c(pal.accent)))
                    .child(self.t(err.clone(), 10.5, c(pal.accent))),
            );
        }

        if let Some(task_id) = id_opt {
            body = body.child(self.attachment_section("task", task_id, None, window, cx));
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
                    .gap(px(10.))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(5.))
                            .px(px(9.))
                            .py(px(5.))
                            .rounded(px(if brass { 1. } else { 999. }))
                            .border_1()
                            .border_color(if pinned { c(pal.accent) } else { c(pal.line_2) })
                            .bg(if pinned {
                                a(pal.accent, 0.08)
                            } else {
                                a(0x000000, 0.0)
                            })
                            .cursor_pointer()
                            .child(icons::icon("pin", 9.0, if pinned {
                                c(pal.accent)
                            } else {
                                c(pal.text_3)
                            }))
                            .child(self.mono(
                                if pinned { "PINNED" } else { "PIN" },
                                if brass { 6.5 } else { 7.5 },
                                if pinned { c(pal.accent) } else { c(pal.text_3) },
                            ))
                            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                                if let Some(editor) = this.editor.as_mut() {
                                    editor.pinned = !editor.pinned;
                                }
                                cx.notify();
                            })),
                    )
                    .child(self.mono(
                        id_opt
                            .map(|id| format!("EDITING · #{id}"))
                            .unwrap_or_else(|| "NEW TASK".to_string()),
                        if brass { 7. } else { 8. },
                        c(pal.text_3),
                    )),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(
                        div()
                            .px(px(14.))
                            .py(px(7.))
                            .rounded(px(if brass { 1. } else { 999. }))
                            .border_1()
                            .border_color(c(pal.line_2))
                            .cursor_pointer()
                            .hover(move |s| s.bg(a(pal.text, 0.04)))
                            .child(self.t("Cancel", 11.0, c(pal.text_2)))
                            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                                this.close_editor(cx)
                            })),
                    )
                    .child(
                        div()
                            .px(px(16.))
                            .py(px(7.))
                            .rounded(px(if brass { 1. } else { 999. }))
                            .bg(c(pal.accent))
                            .cursor_pointer()
                            .hover(move |s| s.bg(c(pal.accent_2)))
                            .child(self.t(
                                if editing { "Save changes" } else { "Create task" },
                                11.0,
                                c(pal.on_accent),
                            ))
                            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                                this.save_editor(cx)
                            })),
                    ),
            );

        let card = div()
            .flex()
            .flex_col()
            .gap(px(12.))
            .w(px(760.))
            .max_h(px(760.))
            .p(px(if brass { 22. } else { 24. }))
            .rounded(px(if brass { 2. } else { 20. }))
            .border_1()
            .border_color(if brass { c(pal.line) } else { c(pal.line_2) })
            .bg(if brass { c(pal.surface) } else { c(pal.surface) })
            .shadow(vec![crate::app::bs(px(0.), px(24.), px(60.), px(-26.), a(pal.shadow, 0.45))])
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(self.section_title(
                        "the task",
                        if editing { "Edit task" } else { "New task" },
                        id_opt
                            .map(|id| format!("#{id} · press Esc to close"))
                            .unwrap_or_else(|| "fills the lattice · press Esc to close".to_string()),
                    ))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .when(id_opt.is_some(), |d| {
                                let task_id = id_opt.unwrap_or(0);
                                d.child(self.mention_copy_button("task", task_id, cx))
                            })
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
                                        this.close_editor(cx)
                                    })),
                            ),
                    ),
            )
            .child(body)
            .child(footer);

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

    // ------------------------------------------------------------- pieces

    fn ed_section(&self, label: &str, content: impl IntoElement) -> AnyElement {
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

    fn ed_field(
        &mut self,
        label: &str,
        field: EditField,
        value: &str,
        placeholder: &str,
        size: f32,
        rows: usize,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        let handle = self.editor_focus(field).clone();
        let focused = handle.is_focused(window);
        let mut input = TextField::new(
            format!("editor.{field:?}"),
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
        if field == EditField::Title {
            input = input.weight(FontWeight::MEDIUM);
        }
        let set_value = move |this: &mut Self, text: String| {
            if let Some(editor) = this.editor.as_mut() {
                match field {
                    EditField::Title => editor.title = text,
                    EditField::Description => editor.description = text,
                    EditField::Notes => editor.notes = text,
                    EditField::NewTags => editor.new_tags = text,
                    EditField::Subtask => editor.subtask = text,
                    EditField::Minutes => editor.minutes = text,
                }
            }
        };
        let changed = set_value.clone();
        let on_enter_field = field;
        let on_tab_field = field;
        let on_escape_field = field;
        let callbacks = TextCallbacks::change(move |this, text| {
            changed(this, text);
        })
        .on_enter(move |this, window, cx| {
            this.editor_field = on_enter_field;
            match on_enter_field {
                EditField::Title => this.editor_goto(EditField::Description, window, cx),
                EditField::Description => this.editor_goto(EditField::Notes, window, cx),
                EditField::NewTags => this.create_editor_tags(cx),
                EditField::Subtask => this.add_editor_subtask(cx),
                EditField::Minutes => this.add_editor_minutes(cx),
                EditField::Notes => {}
            }
        })
        .on_escape(move |this, _, cx| {
            this.editor_field = on_escape_field;
            this.close_editor(cx);
        })
        .on_tab(move |this, backward, window, cx| {
            let next = match (on_tab_field, backward) {
                (EditField::Title, false) => EditField::Description,
                (EditField::Description, false) => EditField::Notes,
                (EditField::Notes, false) => EditField::NewTags,
                (EditField::NewTags, false) => EditField::Subtask,
                (EditField::Subtask, false) => EditField::Minutes,
                (EditField::Minutes, false) => EditField::Title,
                (EditField::Title, true) => EditField::Minutes,
                (EditField::Description, true) => EditField::Title,
                (EditField::Notes, true) => EditField::Description,
                (EditField::NewTags, true) => EditField::Notes,
                (EditField::Subtask, true) => EditField::NewTags,
                (EditField::Minutes, true) => EditField::Subtask,
            };
            this.editor_field = next;
            this.editor_goto(next, window, cx);
        });
        let field_view = self.text_input(input, callbacks, cx);

        let mut boxed = div()
            .flex()
            .flex_col()
            .px(px(if brass { 10. } else { 12. }))
            .py(px(if brass { 8. } else { 9. }))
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

    fn ed_toggle_chip(
        &self,
        label: &str,
        active: bool,
        tone: Hsla,
        toggle: impl Fn(&mut Self, &mut Context<Self>) + 'static,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        div()
            .flex()
            .items_center()
            .gap(px(5.))
            .px(px(8.))
            .py(px(3.5))
            .rounded(px(if brass { 0. } else { 999. }))
            .border_1()
            .border_color(if active { tone } else { a(pal.line, 0.9) })
            .bg(if active {
                if brass {
                    tone.opacity(0.12)
                } else {
                    tone
                }
            } else {
                a(0x000000, 0.0)
            })
            .cursor_pointer()
            .child(
                div()
                    .w(px(5.))
                    .h(px(5.))
                    .rounded(px(2.5))
                    .bg(if active && !brass { c(pal.bg) } else { tone }),
            )
            .child(self.t(
                label.to_string(),
                if brass { 9. } else { 9.5 },
                if active {
                    if brass {
                        tone
                    } else {
                        c(pal.bg)
                    }
                } else {
                    c(pal.text_2)
                },
            ))
            .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                toggle(this, cx)
            }))
            .into_any_element()
    }

    fn ed_small_button(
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
            .h(px(if brass { 24. } else { 26. }))
            .px(px(10.))
            .rounded(px(if brass { 1. } else { 999. }))
            .border_1()
            .border_color(c(pal.line_2))
            .cursor_pointer()
            .hover(move |s| s.bg(a(pal.accent, 0.08)))
            .child(self.mono(
                label.to_string(),
                if brass { 7. } else { 8. },
                c(pal.text_2),
            ))
            .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| action(this, cx)))
            .into_any_element()
    }

    fn ed_status_grid(&self, current: Status, cx: &mut Context<Self>) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        let mut grid = div().flex().flex_col().gap(px(3.));
        let all_statuses = Status::all_with_custom();
        for chunk in all_statuses.chunks(6) {
            let mut row = div().flex().gap(px(3.));
            for &status in chunk {
                let active = status == current;
                let mut cell = div()
                    .flex()
                    .items_center()
                    .gap(px(5.))
                    .w(px(if brass { 112. } else { 114. }))
                    .h(px(if brass { 24. } else { 26. }))
                    .px(px(4.))
                    .rounded(px(if brass { 0. } else { 6. }))
                    .cursor_pointer()
                    .child(self.status_badge(status, if brass { 14. } else { 15. }))
                    .child(self.mono(
                        status.code(),
                        if brass { 6.5 } else { 7.5 },
                        if active { c(pal.text) } else { c(pal.text_3) },
                    ))
                    .child(
                        div().flex_1().min_w(px(0.)).child(
                            self.t(
                                status.label(),
                                if brass { 8.5 } else { 9. },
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
                row = row.child(cell.on_mouse_down(MouseButton::Left, cx.listener(
                    move |this, _, _, cx| {
                        if let Some(e) = this.editor.as_mut() {
                            e.status = status;
                        }
                        cx.notify();
                    },
                )));
            }
            grid = grid.child(row);
        }
        grid.into_any_element()
    }

    fn ed_priority_row(&self, current: TaskPriority, cx: &mut Context<Self>) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        let mut row = div().flex().items_center().gap(px(5.));
        for priority in TaskPriority::ALL {
            let active = priority == current;
            let tone = priority_color(&pal, priority);
            let label = format!("{} {}", priority.code(), priority.label());
            row = row.child(
                div()
                    .px(px(8.))
                    .py(px(3.5))
                    .rounded(px(if brass { 0. } else { 999. }))
                    .border_1()
                    .border_color(if active { tone } else { a(pal.line, 0.9) })
                    .bg(if active {
                        if brass {
                            tone.opacity(0.12)
                        } else {
                            tone
                        }
                    } else {
                        a(0x000000, 0.0)
                    })
                    .cursor_pointer()
                    .child(self.mono(
                        label,
                        if brass { 7.5 } else { 8.5 },
                        if active {
                            if brass {
                                tone
                            } else {
                                c(pal.bg)
                            }
                        } else {
                            c(pal.text_2)
                        },
                    ))
                    .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                        if let Some(e) = this.editor.as_mut() {
                            e.priority = priority;
                        }
                        cx.notify();
                    })),
            );
        }
        row.into_any_element()
    }
}
