//! Insights: every chart, one honest page.

use chrono::Local;
use gpui_kit::prelude::*;
use crate::app::group_color;
use crate::charts;
use crate::icons;
use crate::state::*;
use crate::theme::{a, c};
use gpui_kit::*;

impl Lattice {
    pub(crate) fn view_insights(
        &mut self,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        let total = self.tasks.len().max(1);
        let settled = self.settled_count();
        let habits_done = self.habits_done_today();
        let habits = self.root_habit_count().max(1);
        let mood = self.mood_avg(30);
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
                        "Insights · quietly measured",
                        if brass { 7.5 } else { 9.0 },
                        c(pal.text_3),
                    ))
                    .child(
                        self.t(
                            if brass {
                                "What the lattice holds."
                            } else {
                                "The shape of your days."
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
                    .items_center()
                    .gap(px(12.))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(6.))
                            .px(px(10.))
                            .py(px(6.))
                            .rounded(px(if brass { 1. } else { 8. }))
                            .border_1()
                            .border_color(c(pal.line))
                            .bg(c(pal.surface))
                            .cursor_pointer()
                            .hover(move |s| {
                                s.border_color(c(pal.accent)).bg(a(pal.accent, 0.08))
                            })
                            .child(crate::icons::icon("book", 12.0, c(pal.accent)))
                            .child(self.mono(
                                "EXPORT CSV",
                                if brass { 6.6 } else { 7.4 },
                                c(pal.text_2),
                            ))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _, _, cx| {
                                    cx.stop_propagation();
                                    this.export_insights_csv(cx);
                                }),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(5.))
                            .px(px(10.))
                            .py(px(6.))
                            .rounded(px(if brass { 1. } else { 8. }))
                            .border_1()
                            .border_color(c(pal.line))
                            .bg(c(pal.surface))
                            .cursor_pointer()
                            .hover(move |s| s.border_color(c(pal.accent)).bg(a(pal.accent, 0.08)))
                            .child(icons::icon("book", 11.0, c(pal.accent)))
                            .child(self.mono("PNG", if brass { 6.6 } else { 7.4 }, c(pal.text_2)))
                            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                                cx.stop_propagation();
                                this.export_insights_png(cx);
                            })),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(5.))
                            .px(px(10.))
                            .py(px(6.))
                            .rounded(px(if brass { 1. } else { 8. }))
                            .border_1()
                            .border_color(c(pal.line))
                            .bg(c(pal.surface))
                            .cursor_pointer()
                            .hover(move |s| s.border_color(c(pal.accent)).bg(a(pal.accent, 0.08)))
                            .child(icons::icon("calendar", 11.0, c(pal.accent)))
                            .child(self.mono("REVIEW", if brass { 6.6 } else { 7.4 }, c(pal.text_2)))
                            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, window, cx| {
                                cx.stop_propagation();
                                this.open_review(window, cx);
                            })),
                    )
                    .child(self.mono(
                        format!("{} DAYS TRACKED", 30),
                        if brass { 8. } else { 9. },
                        c(pal.text_3),
                    )),
            );

        // stat tiles
        let mut tiles = div().flex().gap(px(if brass { 10. } else { 12. }));
        let data = [
            (
                "Settled",
                format!("{:.0}%", settled as f32 / total as f32 * 100.0),
                format!("{settled} of {}", self.tasks.len()),
                c(pal.olive),
            ),
            (
                "Habits today",
                format!("{:.0}%", habits_done as f32 / habits as f32 * 100.0),
                format!("{habits_done} of {habits}"),
                c(pal.accent),
            ),
            (
                "Mood avg",
                format!("{mood:.1}"),
                "of 6, last 30d".into(),
                c(pal.blue),
            ),
            (
                "Week rhythm",
                format!("{:.0}%", rhythm * 100.0),
                {
                    let kept = self
                        .week_bars()
                        .iter()
                        .filter(|(_, v)| *v > 0.0)
                        .count();
                    format!("{} {} kept", kept, if kept == 1 { "day" } else { "days" })
                },
                c(pal.plum),
            ),
        ];
        for (label, value, foot, tone) in data {
            tiles = tiles.child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .gap(px(3.))
                    .p(px(if brass { 14. } else { 15. }))
                    .bg(c(pal.surface))
                    .border_1()
                    .border_color(c(pal.line))
                    .rounded(px(if brass { 2. } else { 18. }))
                    .shadow(if brass { Vec::new() } else { pal.soft_shadow() })
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(self.mono(
                                label.to_uppercase(),
                                if brass { 7. } else { 8.5 },
                                c(pal.text_3),
                            ))
                            .child(crate::app::dot(&pal, tone, if brass { 5. } else { 8. })),
                    )
                    .child(
                        div()
                            .flex()
                            .items_baseline()
                            .gap(px(6.))
                            .child(
                                self.t(value, if brass { 28. } else { 26. }, c(pal.text))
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
                                    .line_height(px(29.)),
                            )
                            .child(self.mono(
                                foot,
                                if brass { 7.5 } else { 8.5 },
                                c(pal.text_3),
                            )),
                    ),
            );
        }

        // status bars (per status)
        let counts = self.status_counts();
        let max = counts.iter().map(|(_, n)| *n).max().unwrap_or(0).max(1) as f32;
        let mut status_rows = div().flex().flex_col().gap(px(if brass { 3. } else { 4. }));
        for (status, n) in counts {
            let pct = n as f32 / max;
            let (tone, _) = status_tone(&pal, status);
            status_rows = status_rows.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(7.))
                    .child(self.status_badge(status, if brass { 14. } else { 16. }))
                    .child(
                        div()
                            .w(px(if brass { 64. } else { 70. }))
                            .child(self.t(status.label(), if brass { 9. } else { 10. }, c(pal.text_2))),
                    )
                    .child(
                        div().flex_1().child(self.progress_bar(
                            pct,
                            120.0,
                            if brass { 3. } else { 6. },
                            tone,
                        )),
                    )
                    .child(
                        div()
                            .w(px(18.))
                            .child(
                                self.mono(n.to_string(), 8.5, c(pal.text_3))
                                    .text_align(TextAlign::Right),
                            ),
                    ),
            );
        }

        let groups = self.group_counts();
        let biggest = groups.iter().map(|(_, n)| *n).max().unwrap_or(0).max(1) as f32;
        let segs: Vec<(Hsla, f32)> = groups
            .iter()
            .map(|(g, n)| (group_color(&pal, *g), (*n as f32).max(0.6) / biggest))
            .collect();
        let mut legend = div().flex().flex_col().gap(px(7.));
        for (group, n) in &groups {
            legend = legend.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(7.))
                    .child(crate::app::dot(&pal, group_color(&pal, *group), if brass { 5. } else { 8. }))
                    .child(self.t(group.name().to_lowercase(), 10.5, c(pal.text_2)))
                    .child(div().flex_1())
                    .child(self.mono(n.to_string(), 9.0, c(pal.text))),
            );
        }

        let group_card = self
            .card()
            .p(px(if brass { 16. } else { 18. }))
            .child(
                self.t(
                    if brass { "The four families" } else { "Status families" },
                    14.0,
                    c(pal.text),
                )
                .font_family(if brass { self.serif() } else { self.sans() })
                .font_weight(if brass {
                    FontWeight::NORMAL
                } else {
                    FontWeight::SEMIBOLD
                })
                .mb(px(12.)),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(16.))
                    .child(
                        div()
                            .relative()
                            .w(px(96.))
                            .h(px(96.))
                            .flex_shrink_0()
                            .child(charts::donut(
                                96.0,
                                if brass { 10. } else { 12. },
                                segs,
                                c(pal.surface_2),
                            ))
                            .child(
                                div()
                                    .w(px(96.))
                                    .h(px(96.))
                                    .mt(px(-96.))
                                    .flex()
                                    .flex_col()
                                    .items_center()
                                    .justify_center()
                                    .child(
                                        self.t(
                                            self.tasks.len().to_string(),
                                            if brass { 22. } else { 22. },
                                            c(pal.text),
                                        )
                                        .font_family(self.serif())
                                        .line_height(px(22.)),
                                    )
                                    .child(self.mono("tasks", 6.5, c(pal.text_3))),
                            ),
                    )
                    .child(div().flex_1().child(legend)),
            );

        // habit completion
        let mut habit_rows = div().flex().flex_col().gap(px(if brass { 9. } else { 10. }));
        let habits_vec = self.root_habits();
        for habit in &habits_vec {
            let week = self.habit_week(habit.id);
            let values: Vec<f32> = week.iter().map(|v| v.clamp(0.0, 1.0)).collect();
            let avg = values.iter().sum::<f32>() / values.len().max(1) as f32;
            let tone = crate::app::habit_tone(&pal, &habit.tone);
            habit_rows = habit_rows.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .child(
                        div()
                            .w(px(if brass { 78. } else { 84. }))
                            .child(self.t(habit.name.clone(), 11.0, c(pal.text))),
                    )
                    .child(
                        div()
                            .w(px(if brass { 88. } else { 96. }))
                            .child(charts::bars(
                                values,
                                if brass { 24. } else { 28. },
                                if brass {
                                    c(pal.line_2)
                                } else {
                                    c(pal.surface_2)
                                },
                                tone,
                                Some(week.len() - 1),
                                if brass { 0. } else { 3. },
                            )),
                    )
                    .child(div().flex_1())
                    .child(self.mono(
                        format!("{:.0}%", avg * 100.0),
                        if brass { 8.5 } else { 9.5 },
                        c(pal.text_2),
                    ))
                    .child(self.mono(
                        if habit.mode == "checklist" {
                            format!("{} items", trim_num(self.habit_day_goal_value(habit.id)))
                        } else if habit.mode == "boolean" {
                            "yes / no".to_string()
                        } else {
                            format!("{} {}", trim_num(habit.goal), habit.unit)
                        },
                        if brass { 7.5 } else { 8.5 },
                        c(pal.text_3),
                    )),
            );
        }
        if habits_vec.is_empty() {
            habit_rows = habit_rows.child(self.t("No habits yet.", 12.0, c(pal.text_3)));
        }

        let habit_card = self
            .card()
            .p(px(if brass { 16. } else { 18. }))
            .child(
                div()
                    .flex()
                    .items_baseline()
                    .justify_between()
                    .mb(px(12.))
                    .child(
                        self.t(
                            if brass { "Habits, this week" } else { "This week's habits" },
                            14.0,
                            c(pal.text),
                        )
                        .font_family(if brass { self.serif() } else { self.sans() })
                        .font_weight(if brass {
                            FontWeight::NORMAL
                        } else {
                            FontWeight::SEMIBOLD
                        }),
                    )
                    .child(self.mono("MON → SUN", 7.5, c(pal.text_3))),
            )
            .child(habit_rows);

        // mood curve
        let series = self.mood_series(30);
        let mood_card = self
            .card()
            .p(px(if brass { 16. } else { 18. }))
            .child(
                div()
                    .flex()
                    .items_baseline()
                    .justify_between()
                    .mb(px(12.))
                    .child(
                        self.t(
                            if brass {
                                "Mood, thirty days"
                            } else {
                                "Thirty days of feeling"
                            },
                            14.0,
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
                        format!("avg {:.1} / 6", self.mood_avg(30)),
                        8.0,
                        c(pal.text_3),
                    )),
            )
            .child(charts::area(
                series.clone(),
                if brass { 90. } else { 100. },
                c(pal.accent),
                a(pal.accent, if brass { 0.16 } else { 0.14 }),
                a(pal.line, 0.8),
                Some(series.len() - 1),
                c(pal.accent),
            ));

        // productivity week bars
        let bars = self.week_bars();
        let values: Vec<f32> = bars.iter().map(|(_, v)| *v).collect();
        let labels: Vec<String> = bars.iter().map(|(l, _)| l.clone()).collect();
        let mut week_col = div().flex().items_end().gap(px(8.)).h(px(104.));
        for (index, (value, label)) in values.iter().zip(labels.iter()).enumerate() {
            let hi = index + 1 == values.len();
            week_col = week_col.child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_end()
                    .gap(px(6.))
                    .flex_1()
                    .h_full()
                    .child(self.mono(
                        format!("{:.0}", value * 100.0),
                        if brass { 7. } else { 8. },
                        if hi {
                            c(pal.accent)
                        } else {
                            c(pal.text_3)
                        },
                    ))
                    .child(
                        div()
                            .w(px(if brass { 20. } else { 26. }))
                            .h(px((value.clamp(0.02, 1.0) * 66.0).max(3.0)))
                            .bg(if hi {
                                c(pal.accent)
                            } else if brass {
                                c(pal.line_2)
                            } else {
                                c(pal.surface_3)
                            })
                            .rounded(px(if brass { 0. } else { 4. })),
                    )
                    .child(self.mono(label.clone(), if brass { 7.5 } else { 8. }, c(pal.text_3))),
            );
        }

        let week_card = self
            .card()
            .p(px(if brass { 16. } else { 18. }))
            .child(
                div()
                    .flex()
                    .items_baseline()
                    .justify_between()
                    .mb(px(8.))
                    .child(
                        self.t(
                            if brass {
                                "Productivity, by day"
                            } else {
                                "Kept, day by day"
                            },
                            14.0,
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
                        format!("{:.0}% WEEK", rhythm * 100.0),
                        8.0,
                        c(pal.accent),
                    )),
            )
            .child(week_col);

        let status_card = self
            .card()
            .p(px(if brass { 16. } else { 18. }))
            .child(
                div()
                    .flex()
                    .items_baseline()
                    .justify_between()
                    .mb(px(12.))
                    .child(
                        self.t(
                            if brass {
                                format!("All {} marks", crate::model::Status::all_with_custom().len())
                            } else {
                                "Every status, counted".to_string()
                            },
                            14.0,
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
                        format!("across {} tasks", self.tasks.len()),
                        7.5,
                        c(pal.text_3),
                    )),
            )
            .child(status_rows);

        let top = div().flex().gap(px(if brass { 12. } else { 14. }))
            .child(div().flex_1().min_w(px(0.)).child(status_card))
            .child(
                div()
                    .w(px(if brass { 280. } else { 300. }))
                    .flex_shrink_0()
                    .child(group_card),
            );

        let middle = div().flex().gap(px(if brass { 12. } else { 14. }))
            .child(div().flex_1().min_w(px(0.)).child(habit_card))
            .child(
                div()
                    .w(px(if brass { 280. } else { 300. }))
                    .flex_shrink_0()
                    .child(week_card),
            );

        // habit heatmap (sixteen weeks, Monday-first columns)
        let heat = {
            let roots = self.root_habits();
            crate::views::heatmap::build_heatmap(Local::now().date_naive(), 30, |day| {
                if roots.is_empty() {
                    return 0.0;
                }
                roots
                    .iter()
                    .map(|habit| self.habit_day_ratio(habit.id, day))
                    .sum::<f32>()
                    / roots.len() as f32
            })
        };
        let heat_bg = |level: u8, active: bool| -> Hsla {
            if !active {
                a(pal.line, if brass { 0.16 } else { 0.22 })
            } else {
                match level {
                    0 => {
                        if brass {
                            a(pal.line, 0.32)
                        } else {
                            c(pal.surface_2)
                        }
                    }
                    1 => a(pal.accent, 0.22),
                    2 => a(pal.accent, 0.42),
                    3 => a(pal.accent, 0.66),
                    _ => c(pal.accent),
                }
            }
        };
        let mut month_row = div().flex().gap(px(3.)).pl(px(15.));
        for label in &heat.month_labels {
            month_row = month_row.child(
                div()
                    .w(px(14.))
                    .whitespace_nowrap()
                    .child(self.mono(label.unwrap_or("").to_string(), 6.2, c(pal.text_3))),
            );
        }
        let weekday_labels = ["M", "", "W", "", "F", "", "S"];
        let mut day_labels = div().flex().flex_col().gap(px(3.)).w(px(12.));
        for label in weekday_labels {
            day_labels = day_labels.child(
                div()
                    .h(px(14.))
                    .flex()
                    .items_center()
                    .child(self.mono(label.to_string(), 6.0, c(pal.text_3))),
            );
        }
        let mut heat_cols = div().flex().gap(px(3.));
        for column in &heat.columns {
            let mut column_el = div().flex().flex_col().gap(px(3.));
            for cell in column {
                let mut square = div()
                    .w(px(14.))
                    .h(px(14.))
                    .rounded(px(if brass { 0. } else { 3. }))
                    .bg(heat_bg(cell.level, cell.active));
                if cell.is_today {
                    square = square
                        .border_1()
                        .border_color(if cell.active && cell.level >= 1 {
                            c(pal.text)
                        } else {
                            a(pal.text, 0.55)
                        });
                }
                column_el = column_el.child(square);
            }
            heat_cols = heat_cols.child(column_el);
        }
        let mut legend = div().flex().items_center().gap(px(4.));
        legend = legend.child(self.mono("LESS", 6.2, c(pal.text_3)));
        for level in 0..=4u8 {
            legend = legend.child(
                div()
                    .w(px(9.))
                    .h(px(9.))
                    .rounded(px(if brass { 0. } else { 2. }))
                    .bg(heat_bg(level, true)),
            );
        }
        legend = legend.child(self.mono("MORE", 6.2, c(pal.text_3)));

        let heat_card = self
            .card()
            .p(px(if brass { 16. } else { 18. }))
            .child(
                div()
                    .flex()
                    .items_end()
                    .justify_between()
                    .mb(px(12.))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(3.))
                            .child(
                                self.t(
                                    if brass {
                                        "Thirty weeks of keeping"
                                    } else {
                                        "The habit heatmap"
                                    },
                                    14.0,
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
                                format!(
                                    "{} PERFECT {} · {:.0}% AVG ON {} LOGGED {}",
                                    heat.perfect_days,
                                    if heat.perfect_days == 1 { "DAY" } else { "DAYS" },
                                    heat.average_logged * 100.0,
                                    heat.logged_days,
                                    if heat.logged_days == 1 { "DAY" } else { "DAYS" },
                                ),
                                if brass { 6.6 } else { 7.4 },
                                c(pal.text_3),
                            )),
                    )
                    .child(legend),
            )
            .child(month_row)
            .child(
                div()
                    .flex()
                    .items_start()
                    .gap(px(3.))
                    .child(day_labels)
                    .child(heat_cols),
            );

        let habit_corr = self.mood_habit_correlation();
        let task_corr = self.mood_task_correlation();
        let mut corr_rows = div().flex().flex_col();
        for (label, value) in [
            ("Mood ↔ habits kept", habit_corr),
            ("Mood ↔ tasks settled", task_corr),
        ] {
            let (reading, tone) = match value {
                Some(r) => (
                    format!("r {:+.2} · {}", r, crate::views::review::correlation_label(r)),
                    if r.abs() >= 0.4 {
                        c(pal.accent)
                    } else {
                        c(pal.text_2)
                    },
                ),
                None => ("Not enough shared days yet".to_string(), c(pal.text_3)),
            };
            corr_rows = corr_rows.child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .py(px(7.))
                    .border_t_1()
                    .border_color(a(pal.line, 0.6))
                    .child(self.t(label, if brass { 12.0 } else { 12.5 }, c(pal.text)))
                    .child(self.mono(reading, if brass { 6.8 } else { 7.6 }, tone)),
            );
        }
        let corr_card = self
            .card()
            .p(px(if brass { 16. } else { 18. }))
            .child(
                div()
                    .flex()
                    .items_baseline()
                    .justify_between()
                    .mb(px(6.))
                    .child(
                        self.t(
                            if brass { "Correlations, last 30 days" } else { "How mood moves with routines" },
                            14.0,
                            c(pal.text),
                        )
                        .font_family(if brass { self.serif() } else { self.sans() })
                        .font_weight(if brass { FontWeight::NORMAL } else { FontWeight::SEMIBOLD }),
                    )
                    .child(self.mono("MOOD ↔ ROUTINES", if brass { 6.8 } else { 7.6 }, c(pal.text_3))),
            )
            .child(corr_rows);

        let _ = cx;
        div()
            .flex()
            .flex_col()
            .gap(px(16.))
            .child(head)
            .child(tiles)
            .child(top)
            .child(middle)
            .child(mood_card)
            .child(heat_card)
            .child(corr_card)
            .into_any_element()
    }
}
