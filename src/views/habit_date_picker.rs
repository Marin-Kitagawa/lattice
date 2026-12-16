//! Calendar popover for the Habits page date pill: pick any past date to
//! traverse the week calendar there. Only reachable while on the Habits page.

use crate::app::{SIDEBAR_BRASS, SIDEBAR_ORGANICO};
use crate::icons;
use crate::state::*;
use crate::theme::{a, c};
use chrono::{Datelike, Duration, Local, NaiveDate};
use gpui_kit::prelude::*;
use gpui_kit::*;

impl Lattice {
    pub(crate) fn habit_date_picker_overlay(
        &mut self,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        let selected = self.habit_calendar_anchor_date();
        let today = Local::now().date_naive();

        let fallback = (
            selected.format("%Y").to_string().parse::<i32>().unwrap_or(2026),
            selected.format("%m").to_string().parse::<u32>().unwrap_or(1),
        );
        let (year, month) = self
            .habit_calendar_picker_month
            .split_once('-')
            .and_then(|(y, m)| Some((y.parse::<i32>().ok()?, m.parse::<u32>().ok()?)))
            .unwrap_or(fallback);
        let month = month.clamp(1, 12);
        let first = NaiveDate::from_ymd_opt(year, month, 1).unwrap_or(today);
        let month_offset = first.weekday().num_days_from_monday() as i64;
        let grid_start = first - Duration::days(month_offset);

        let arrow_btn = |glyph_icon: &'static str| {
            div()
                .flex()
                .items_center()
                .justify_center()
                .w(px(26.))
                .h(px(26.))
                .rounded(px(if brass { 1. } else { 7. }))
                .border_1()
                .border_color(a(pal.line, 0.9))
                .cursor_pointer()
                .hover(move |s| s.bg(a(pal.accent, 0.10)))
                .child(icons::icon(glyph_icon, 11.0, c(pal.text_2)))
        };

        let mut card = div()
            .flex()
            .flex_col()
            .gap(px(9.))
            .w(px(334.))
            .p(px(if brass { 14. } else { 16. }))
            .rounded(px(if brass { 2. } else { 16. }))
            .border_1()
            .border_color(if brass { c(pal.line) } else { c(pal.line_2) })
            .bg(c(pal.surface))
            .shadow(vec![crate::app::bs(
                px(0.),
                px(18.),
                px(42.),
                px(-20.),
                a(pal.shadow, 0.40),
            )])
            .on_mouse_down(MouseButton::Left, cx.listener(|_, _, _, cx| {
                cx.stop_propagation();
            }));

        // header: previous month · month year · next month
        let header = div()
            .flex()
            .items_center()
            .justify_between()
            .child(
                arrow_btn("arrow-left").on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _, _, cx| this.shift_habit_picker_month(-1, cx)),
                ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .child(
                        self.t(
                            first.format("%B %Y").to_string(),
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
                    .child(self.mono(
                        "PICK A DATE · IT OPENS THAT WEEK",
                        if brass { 5.8 } else { 6.6 },
                        c(pal.text_3),
                    )),
            )
            .child(
                arrow_btn("arrow-right").on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _, _, cx| this.shift_habit_picker_month(1, cx)),
                ),
            );
        card = card.child(header);

        // weekday header
        let mut weekdays = div().flex().items_center().gap(px(4.)).w_full();
        for label in ["M", "T", "W", "T", "F", "S", "S"] {
            weekdays = weekdays.child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .w(px(39.))
                    .child(self.mono(
                        label,
                        if brass { 6.4 } else { 7.2 },
                        c(pal.text_3),
                    )),
            );
        }
        card = card.child(weekdays);

        // six fixed week rows so the card never jumps height
        let mut grid = div().flex().flex_col().gap(px(3.)).w_full();
        for row_index in 0..6 {
            let mut row = div().flex().items_center().gap(px(4.)).w_full();
            for col_index in 0..7 {
                let offset = row_index * 7 + col_index;
                let date = grid_start + Duration::days(offset);
                let in_month = date.month() == month;
                let is_future = date > today;
                let is_selected = date == selected;
                let is_today = date == today;
                let day_key = date.format("%Y-%m-%d").to_string();
                let text_color = if is_selected {
                    c(pal.bg)
                } else if is_future {
                    a(pal.text_3, 0.45)
                } else if in_month {
                    c(pal.text)
                } else {
                    a(pal.text_3, 0.72)
                };
                let mut cell = div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .w(px(39.))
                    .h(px(30.))
                    .rounded(px(if brass { 1. } else { 7. }))
                    .border_1()
                    .border_color(if is_selected {
                        c(pal.accent)
                    } else if is_today {
                        a(pal.accent, 0.55)
                    } else {
                        a(0x000000, 0.0)
                    })
                    .bg(if is_selected {
                        c(pal.accent)
                    } else if is_today {
                        a(pal.accent, 0.08)
                    } else {
                        a(0x000000, 0.0)
                    })
                    .child(self.mono(
                        format!("{}", date.day()),
                        if brass { 8.2 } else { 9.2 },
                        text_color,
                    ));
                if !is_future {
                    cell = cell
                        .cursor_pointer()
                        .hover(move |s| {
                            if is_selected {
                                s.bg(c(pal.accent_2))
                            } else {
                                s.bg(a(pal.accent, 0.10))
                                    .border_color(a(pal.accent, 0.45))
                            }
                        })
                        .on_mouse_down(MouseButton::Left, cx.listener(
                            move |this, _, _, cx| {
                                cx.stop_propagation();
                                this.pick_habit_calendar_date(day_key.clone(), cx);
                            },
                        ));
                }
                row = row.child(cell);
            }
            grid = grid.child(row);
        }
        card = card.child(grid);

        // footer: selected date summary + jump to today
        let today_key = today.format("%Y-%m-%d").to_string();
        let footer = div()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(8.))
            .pt(px(7.))
            .border_t_1()
            .border_color(a(pal.line, 0.7))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(1.))
                    .child(self.mono(
                        format!("SELECTED · {}", selected.format("%a %-d %b %Y").to_string().to_uppercase()),
                        if brass { 6.2 } else { 7.0 },
                        c(pal.accent),
                    ))
                    .child(self.mono(
                        "FUTURE DATES ARE LOCKED",
                        if brass { 5.6 } else { 6.4 },
                        c(pal.text_3),
                    )),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(5.))
                    .px(px(9.))
                    .py(px(5.))
                    .rounded(px(if brass { 1. } else { 999. }))
                    .border_1()
                    .border_color(a(pal.line, 0.95))
                    .cursor_pointer()
                    .hover(move |s| s.bg(a(pal.accent, 0.09)).border_color(a(pal.accent, 0.5)))
                    .child(icons::icon("calendar", 9.0, c(pal.accent)))
                    .child(self.mono(
                        "TODAY",
                        if brass { 6.6 } else { 7.4 },
                        c(pal.text_2),
                    ))
                    .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                        cx.stop_propagation();
                        this.pick_habit_calendar_date(today_key.clone(), cx);
                    })),
            );
        card = card.child(footer);

        let sidebar_w = if brass { SIDEBAR_BRASS } else { SIDEBAR_ORGANICO };
        div()
            .absolute()
            .top(px(0.))
            .left(px(0.))
            .size_full()
            .occlude()
            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                this.close_habit_date_picker(cx);
            }))
            .on_key_down(cx.listener(|this, ev: &KeyDownEvent, _, cx| {
                if ev.keystroke.key == "escape" {
                    this.close_habit_date_picker(cx);
                }
            }))
            .child(
                div()
                    .absolute()
                    .left(px(sidebar_w + 34.))
                    .top(px(if brass { 90. } else { 92. }))
                    .child(card),
            )
            .into_any_element()
    }
}
