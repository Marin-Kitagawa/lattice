//! Overview: the calm instrument panel, now the first page you meet.

use crate::state::*;
use crate::theme::c;
use gpui_kit::prelude::*;
use gpui_kit::*;

impl Lattice {
    pub(crate) fn view_overview(
        &mut self,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        let done = self.habits_done_today();
        let mut col = div().flex().flex_col().gap(px(16.));
        col = col.child(self.section_title(
            "overview",
            "The shape of the day.",
            format!(
                "{} open · {} habits kept · {} moods this month",
                self.open_count(),
                done,
                self.moods
                    .iter()
                    .filter(|mood| mood.day.starts_with(&Self::month_prefix()))
                    .count()
            ),
        ));

        if self.overview_widgets {
            let week = crate::views::review::week_start_iso(chrono::Local::now().date_naive());
            let done_week = self.tasks_settled_this_week();
            let rhythm = self.week_rhythm() * 100.0;
            let mood7 = self.mood_avg(7);
            let widgets = div()
                .flex()
                .items_center()
                .gap(px(10.))
                .child(
                    self.card()
                        .flex_1()
                        .p(px(if brass { 12. } else { 13. }))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_between()
                                .child(self.mono("THIS WEEK", 6.4, c(pal.text_3)))
                                .child(self.mono(format!("W/C {week}"), 6.2, c(pal.text_3)))
                                .child(self.t(format!("{done_week} settled"), 12.0, c(pal.text))),
                        ),
                )
                .child(
                    self.card()
                        .w(px(170.))
                        .p(px(if brass { 12. } else { 13. }))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_between()
                                .child(self.mono("RHYTHM", 6.4, c(pal.text_3)))
                                .child(self.t(format!("{rhythm:.0}%"), 12.0, c(pal.text))),
                        ),
                )
                .child(
                    self.card()
                        .w(px(170.))
                        .p(px(if brass { 12. } else { 13. }))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_between()
                                .child(self.mono("MOOD 7D", 6.4, c(pal.text_3)))
                                .child(self.t(format!("{mood7:.1}"), 12.0, c(pal.text))),
                        ),
                )
                .child(
                    div()
                        .cursor_pointer()
                        .px(px(10.))
                        .py(px(8.))
                        .rounded(px(if brass { 1. } else { 9. }))
                        .border_1()
                        .border_color(c(pal.accent))
                        .hover(move |s| s.bg(crate::theme::a(pal.accent, 0.10)))
                        .child(self.mono("WEEKLY REVIEW", 6.8, c(pal.accent)))
                        .on_mouse_down(MouseButton::Left, cx.listener(|this, _, window, cx| {
                            this.open_review(window, cx)
                        })),
                );
            col = col.child(widgets);
        }

        let left = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w(px(0.))
            .gap(px(14.))
            .child(self.mono(
                "MOOD · TODAY",
                if brass { 6.5 } else { 7.5 },
                c(pal.text_3),
            ))
            .child(self.rail_mood_card(cx))
            .child(self.rail_mood_chart_card(cx))
            .child(self.mono(
                format!("HABITS · {done} TODAY"),
                if brass { 6.5 } else { 7.5 },
                c(pal.text_3),
            ))
            .child(self.rail_habits_card(cx));
        let right = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w(px(0.))
            .gap(px(14.))
            .child(self.rail_focus_card())
            .child(self.rail_status_card());
        col = col.child(div().flex().items_start().gap(px(14.)).child(left).child(right));

        col = col.child(
            div()
                .flex()
                .items_center()
                .justify_end()
                .gap(px(10.))
                .child(self.mono(
                    if brass { "SAVED LOCALLY · " } else { "saved locally · " },
                    if brass { 6.5 } else { 7.5 },
                    c(pal.text_3),
                ))
                .child(self.mono(
                    format!("v{} · {}", crate::update::VERSION, self.today_clock()),
                    if brass { 6.5 } else { 7.5 },
                    c(pal.text_3),
                )),
        );
        col.into_any_element()
    }

    fn month_prefix() -> String {
        chrono::Local::now().format("%Y-%m").to_string()
    }
}
