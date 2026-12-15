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
