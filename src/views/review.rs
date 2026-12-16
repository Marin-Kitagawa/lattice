//! Weekly review helpers and the review overlay.

use crate::icons;
use crate::state::*;
use crate::text_input::{TextCallbacks, TextField};
use crate::theme::{a, c};
use chrono::{Datelike, Duration, Local, NaiveDate};
use gpui_kit::prelude::*;
use gpui_kit::*;

/// Monday of the week containing `day`, formatted `YYYY-MM-DD`.
pub(crate) fn week_start_iso(day: NaiveDate) -> String {
    let monday = day - Duration::days(day.weekday().num_days_from_monday() as i64);
    monday.format("%Y-%m-%d").to_string()
}

/// Pearson correlation coefficient; `None` when there are fewer than three
/// pairs, lengths differ, or either series has no variance.
pub(crate) fn pearson(xs: &[f32], ys: &[f32]) -> Option<f32> {
    if xs.len() != ys.len() || xs.len() < 3 {
        return None;
    }
    let n = xs.len() as f32;
    let mean_x = xs.iter().sum::<f32>() / n;
    let mean_y = ys.iter().sum::<f32>() / n;
    let mut cov = 0.0f32;
    let mut var_x = 0.0f32;
    let mut var_y = 0.0f32;
    for (x, y) in xs.iter().zip(ys.iter()) {
        let dx = x - mean_x;
        let dy = y - mean_y;
        cov += dx * dy;
        var_x += dx * dx;
        var_y += dy * dy;
    }
    if var_x <= 1e-9 || var_y <= 1e-9 {
        return None;
    }
    Some((cov / (var_x.sqrt() * var_y.sqrt())).clamp(-1.0, 1.0))
}

pub(crate) fn correlation_label(r: f32) -> &'static str {
    let a = r.abs();
    let strength = if a >= 0.7 {
        "strong"
    } else if a >= 0.4 {
        "moderate"
    } else if a >= 0.15 {
        "slight"
    } else {
        "near zero"
    };
    if r >= 0.15 {
        match strength {
            "strong" => "strong positive",
            "moderate" => "moderate positive",
            "slight" => "slight positive",
            _ => "near zero",
        }
    } else if r <= -0.15 {
        match strength {
            "strong" => "strong negative",
            "moderate" => "moderate negative",
            "slight" => "slight negative",
            _ => "near zero",
        }
    } else {
        "near zero"
    }
}

#[cfg(test)]
mod tests {
    use super::{correlation_label, pearson, week_start_iso};
    use chrono::NaiveDate;

    #[test]
    fn week_start_is_the_monday_of_the_week() {
        assert_eq!(week_start_iso(NaiveDate::from_ymd_opt(2026, 12, 16).unwrap()), "2026-12-14");
        assert_eq!(week_start_iso(NaiveDate::from_ymd_opt(2026, 12, 14).unwrap()), "2026-12-14");
        assert_eq!(week_start_iso(NaiveDate::from_ymd_opt(2026, 12, 20).unwrap()), "2026-12-14");
        assert_eq!(week_start_iso(NaiveDate::from_ymd_opt(2027, 1, 1).unwrap()), "2026-12-28");
    }

    #[test]
    fn pearson_handles_positive_negative_and_zero() {
        let r = pearson(&[1.0, 2.0, 3.0, 4.0], &[2.0, 4.0, 6.0, 8.0]).unwrap();
        assert!((r - 1.0).abs() < 1e-5);
        let neg = pearson(&[1.0, 2.0, 3.0, 4.0], &[8.0, 6.0, 4.0, 2.0]).unwrap();
        assert!((neg + 1.0).abs() < 1e-5);
        let zero = pearson(&[-1.0, 0.0, 1.0], &[1.0, 0.0, 1.0]).unwrap();
        assert!(zero.abs() < 1e-5);
    }

    #[test]
    fn pearson_refuses_small_or_constant_series() {
        assert!(pearson(&[1.0, 2.0], &[2.0, 3.0]).is_none());
        assert!(pearson(&[1.0, 2.0, 3.0], &[1.0, 2.0]).is_none());
        assert!(pearson(&[2.0, 2.0, 2.0], &[1.0, 2.0, 3.0]).is_none());
        let r = pearson(&[1.0, 2.0, 3.0], &[1.0, 2.0, 4.0]).unwrap();
        assert!(r > 0.9 && r <= 1.0);
    }

    #[test]
    fn labels_describe_strength_and_direction() {
        assert_eq!(correlation_label(0.85), "strong positive");
        assert_eq!(correlation_label(0.5), "moderate positive");
        assert_eq!(correlation_label(0.2), "slight positive");
        assert_eq!(correlation_label(0.05), "near zero");
        assert_eq!(correlation_label(-0.5), "moderate negative");
        assert_eq!(correlation_label(-0.8), "strong negative");
        assert_eq!(correlation_label(-0.02), "near zero");
    }
}


impl Lattice {
    pub(crate) fn review_overlay(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        let week = week_start_iso(Local::now().date_naive());
        let note = self.review_note.clone();
        let focused = self.review_focus.is_focused(window);
        let settled_week = self.tasks_settled_this_week();
        let open = self.open_count();
        let overdue = self.agenda_tasks();
        let today = Local::now().date_naive().format("%Y-%m-%d").to_string();
        let overdue = overdue
            .iter()
            .filter(|task| task.due_date.as_str() < today.as_str())
            .count();
        let rhythm = self.week_rhythm() * 100.0;
        let mood = self.mood_avg(7);
        let input = TextField::new(
            "review.note",
            note,
            "What shaped this week? What will you carry forward?",
            self.review_focus.clone(),
            focused,
            self.sans(),
            12.5,
            c(pal.text),
            c(pal.text_3),
            c(pal.accent),
            a(pal.accent, 0.22),
        )
        .multiline(5);
        let field = self.text_input(
            input,
            TextCallbacks::change(|this, text| this.review_note = text)
                .on_escape(|this, _, cx| this.close_review(cx)),
            cx,
        );
        let mut stats = div().flex().items_center().gap(px(6.));
        for (label, value) in [
            ("SETTLED THIS WEEK", settled_week.to_string()),
            ("OPEN", open.to_string()),
            ("OVERDUE", overdue.to_string()),
            ("RHYTHM", format!("{rhythm:.0}%")),
            ("MOOD 7D", format!("{mood:.1}")),
        ] {
            stats = stats.child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(1.))
                    .px(px(9.))
                    .py(px(5.))
                    .rounded(px(if brass { 1. } else { 7. }))
                    .border_1()
                    .border_color(a(pal.line_2, 0.8))
                    .child(self.mono(label, if brass { 5.4 } else { 6.2 }, c(pal.text_3)))
                    .child(self.t(value, 13.0, c(pal.text)).font_weight(FontWeight::SEMIBOLD)),
            );
        }
        let earlier: Vec<_> = self
            .reviews
            .iter()
            .filter(|review| review.week_start != week)
            .take(3)
            .cloned()
            .collect();
        let has_earlier = !earlier.is_empty();
        let mut past = div().flex().flex_col().gap(px(4.));
        for review in earlier {
            past = past.child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(1.))
                    .pt(px(4.))
                    .border_t_1()
                    .border_color(a(pal.line, 0.6))
                    .child(self.mono(
                        format!("WEEK OF {}", review.week_start),
                        if brass { 5.8 } else { 6.6 },
                        c(pal.text_3),
                    ))
                    .child(self.t(review.note.clone(), 11.0, c(pal.text_2))),
            );
        }
        let mut card_col = div()
            .flex()
            .flex_col()
            .gap(px(10.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(2.))
                            .child(self.mono(
                                format!("WEEKLY REVIEW · WEEK OF {week}"),
                                if brass { 6.4 } else { 7.2 },
                                c(pal.accent),
                            ))
                            .child(self.t(
                                "What shaped this week?",
                                if brass { 17. } else { 18. },
                                c(pal.text),
                            )),
                    )
                    .child(
                        div()
                            .cursor_pointer()
                            .p(px(5.))
                            .child(icons::icon("x", 11.0, c(pal.text_3)))
                            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                                cx.stop_propagation();
                                this.close_review(cx)
                            })),
                    ),
            )
            .child(stats)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .w_full()
                    .px(px(10.))
                    .py(px(7.))
                    .rounded(px(if brass { 1. } else { 9. }))
                    .border_1()
                    .border_color(if focused { c(pal.accent) } else { c(pal.line_2) })
                    .bg(if brass { a(0xFFFFFF, 0.02) } else { c(pal.bg_soft) })
                    .child(field)
                    .child(self.mono(
                        "MULTI-LINE · ESC TO CLOSE WITHOUT SAVING",
                        if brass { 5.6 } else { 6.4 },
                        c(pal.text_3),
                    )),
            );
        if has_earlier {
            card_col = card_col.child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(4.))
                    .child(self.mono(
                        "EARLIER REFLECTIONS",
                        if brass { 6.0 } else { 6.8 },
                        c(pal.text_3),
                    ))
                    .child(past),
            );
        }
        card_col = card_col.child(
            div()
                .flex()
                .items_center()
                .justify_end()
                .gap(px(8.))
                .pt(px(6.))
                .border_t_1()
                .border_color(a(pal.line, 0.7))
                .child(
                    div()
                        .px(px(13.))
                        .py(px(6.))
                        .rounded(px(if brass { 1. } else { 999. }))
                        .border_1()
                        .border_color(c(pal.line_2))
                        .cursor_pointer()
                        .child(self.t("Cancel", 11.0, c(pal.text_2)))
                        .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                            this.close_review(cx)
                        })),
                )
                .child(
                    div()
                        .px(px(15.))
                        .py(px(6.))
                        .rounded(px(if brass { 1. } else { 999. }))
                        .bg(c(pal.accent))
                        .cursor_pointer()
                        .hover(move |s| s.bg(c(pal.accent_2)))
                        .child(self.t("Save review", 11.0, c(pal.on_accent)))
                        .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                            this.save_review(cx)
                        })),
                ),
        );
        let card = div()
            .flex()
            .flex_col()
            .gap(px(10.))
            .w(px(660.))
            .p(px(if brass { 14. } else { 16. }))
            .rounded(px(if brass { 2. } else { 16. }))
            .border_1()
            .border_color(if brass { c(pal.line) } else { c(pal.line_2) })
            .bg(c(pal.surface))
            .shadow(vec![crate::app::bs(px(0.), px(22.), px(54.), px(-24.), a(pal.shadow, 0.45))])
            .on_mouse_down(MouseButton::Left, cx.listener(|_, _, _, cx| {
                cx.stop_propagation();
            }))
            .child(card_col);
        div()
            .absolute()
            .top(px(0.))
            .left(px(0.))
            .size_full()
            .occlude()
            .flex()
            .justify_center()
            .items_start()
            .pt(px(if brass { 76. } else { 82. }))
            .bg(if brass { a(0x000000, 0.55) } else { a(0x2A1F1A, 0.22) })
            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                this.close_review(cx)
            }))
            .child(card)
            .into_any_element()
    }
}
