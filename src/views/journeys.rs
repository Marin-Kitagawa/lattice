//! Journeys: timelines of things done, kept as collections.

use crate::icons;
use crate::state::*;
use crate::theme::{a, c};
use gpui_kit::prelude::*;
use gpui_kit::*;

impl Lattice {
    pub(crate) fn view_journeys(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        let selected = self.journey;
        let current = self
            .journeys
            .iter()
            .find(|journey| Some(journey.id) == selected)
            .cloned();

        let mut col = div().flex().flex_col().gap(px(16.));
        col = col.child(self.section_title(
            "journeys",
            "A life, in order.",
            format!(
                "{} journeys · {} moments",
                self.journeys.len(),
                self.journey_entries.len()
            ),
        ));

        let mut list = div().flex().flex_col().gap(px(4.)).w(px(220.));
        for journey in self.journeys.clone() {
            let active = selected == Some(journey.id);
            let id = journey.id;
            list = list.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .px(px(9.))
                    .py(px(8.))
                    .rounded(px(if brass { 0. } else { 10. }))
                    .bg(if active {
                        if brass {
                            a(pal.accent, 0.10)
                        } else {
                            c(pal.accent_bg)
                        }
                    } else {
                        a(0x000000, 0.0)
                    })
                    .border_1()
                    .border_color(if active { c(pal.accent) } else { a(pal.line, 0.75) })
                    .cursor_pointer()
                    .child(
                        div()
                            .w(px(7.))
                            .h(px(7.))
                            .rounded(px(99.))
                            .bg(c(pal.olive)),
                    )
                    .child(
                        div()
                            .flex_1()
                            .text_size(px(if brass { 10.5 } else { 11.5 }))
                            .text_color(if active { c(pal.text) } else { c(pal.text_2) })
                            .child(journey.name.clone()),
                    )
                    .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                        this.select_journey(id, cx)
                    })),
            );
        }
        list = list.child(
            div()
                .flex()
                .items_center()
                .gap(px(5.))
                .px(px(9.))
                .py(px(6.))
                .cursor_pointer()
                .child(icons::icon("plus", 9.0, c(pal.accent)))
                .child(self.mono("NEW JOURNEY", if brass { 6.5 } else { 7.5 }, c(pal.accent)))
                .on_mouse_down(MouseButton::Left, cx.listener(|this, _, window, cx| {
                    this.open_journey_form(window, cx)
                })),
        );
        if let Some(form) = &self.journey_form {
            let focused = self.journey_form_focus.is_focused(window);
            list = list.child(
                div()
                    .flex()
                    .items_center()
                    .px(px(8.))
                    .py(px(5.))
                    .border_1()
                    .border_color(if focused { c(pal.accent) } else { c(pal.line) })
                    .rounded(px(if brass { 0. } else { 8. }))
                    .track_focus(&self.journey_form_focus)
                    .child(
                        div()
                            .flex_1()
                            .text_size(px(10.5))
                            .text_color(if form.is_empty() {
                                c(pal.text_3)
                            } else {
                                c(pal.text)
                            })
                            .child(if form.is_empty() {
                                "journey name".to_string()
                            } else {
                                form.clone()
                            }),
                    )
                    .on_mouse_down(MouseButton::Left, cx.listener(|this, _, window, cx| {
                        this.journey_form_focus.clone().focus(window, cx);
                        cx.notify();
                    }))
                    .on_key_down(cx.listener(|this, ev, window, cx| {
                        this.journey_form_key(ev, window, cx)
                    })),
            );
        }

        let mut main = div().flex().flex_col().gap(px(10.));
        if let Some(journey) = &current {
            let id = journey.id;
            main = main.child(
                div()
                    .flex()
                    .items_start()
                    .justify_between()
                    .gap(px(12.))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .child(self.t(journey.name.clone(), 18.0, c(pal.text)))
                            .child(self.mono(
                                format!("STARTED {}", journey.created_at.get(0..10).unwrap_or("")),
                                if brass { 6.5 } else { 7.5 },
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
                                    .px(px(11.))
                                    .py(px(6.))
                                    .rounded(px(if brass { 0. } else { 999. }))
                                    .bg(c(pal.accent))
                                    .cursor_pointer()
                                    .child(self.mono(
                                        "ADD MOMENT",
                                        if brass { 6.5 } else { 7.5 },
                                        c(pal.on_accent),
                                    ))
                                    .on_mouse_down(MouseButton::Left, cx.listener(|this, _, window, cx| {
                                        this.open_entry_form(window, cx)
                                    })),
                            )
                            .child(
                                div()
                                    .cursor_pointer()
                                    .p(px(4.))
                                    .child(icons::icon("x", 9.0, c(pal.text_3)))
                                    .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                                        this.remove_journey(id, cx)
                                    })),
                            ),
                    ),
            );
        }

        if self.entry_open {
            main = main.child(self.entry_composer(window, cx));
        }

        let mut entries = div().flex().flex_col();
        if self.journey_entries.is_empty() {
            entries = entries.child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(6.))
                    .py(px(42.))
                    .child(icons::icon("route", 20.0, c(pal.text_3)))
                    .child(self.t("No moments yet.", 13.0, c(pal.text_2)))
                    .child(self.mono(
                        "ADD WHAT HAPPENED, AND WHEN",
                        if brass { 6.5 } else { 7.5 },
                        c(pal.text_3),
                    )),
            );
        }
        for entry in self.journey_entries.clone() {
            let id = entry.id;
            let url = entry.url.clone();
            entries = entries.child(
                div()
                    .flex()
                    .items_start()
                    .gap(px(12.))
                    .py(px(9.))
                    .border_t_1()
                    .border_color(a(pal.line, 0.7))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .items_center()
                            .w(px(58.))
                            .child(self.mono(
                                entry.happened_on.get(0..10).unwrap_or(""),
                                if brass { 6.5 } else { 7.5 },
                                c(pal.accent),
                            )),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_w(px(0.))
                            .gap(px(2.))
                            .child(
                                div()
                                    .text_size(px(if brass { 12. } else { 13. }))
                                    .text_color(c(pal.text))
                                    .child(entry.title.clone()),
                            )
                            .child(
                                div()
                                    .text_size(px(10.5))
                                    .text_color(c(pal.text_2))
                                    .child(entry.note.clone()),
                            ),
                    )
                    .child(if url.is_empty() {
                        div().into_any_element()
                    } else {
                        div()
                            .cursor_pointer()
                            .child(self.mono("OPEN", if brass { 6.5 } else { 7.5 }, c(pal.teal)))
                            .on_mouse_down(MouseButton::Left, cx.listener(move |_, _, _, _| {
                                crate::files::open_url(&url)
                            }))
                            .into_any_element()
                    })
                    .child(
                        div()
                            .cursor_pointer()
                            .p(px(3.))
                            .child(icons::icon("x", 9.0, c(pal.text_3)))
                            .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                                this.remove_entry(id, cx)
                            })),
                    ),
            );
        }

        main = main.child(entries);
        let main = self
            .panel()
            .p(px(if brass { 16. } else { 18. }))
            .child(if current.is_some() {
                main
            } else {
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(6.))
                    .py(px(48.))
                    .child(icons::icon("route", 22.0, c(pal.text_3)))
                    .child(self.t("Start a journey to keep its moments.", 13.0, c(pal.text_2)))
            });

        col = col.child(
            div()
                .flex()
                .items_start()
                .gap(px(14.))
                .child(list)
                .child(div().flex_1().min_w(px(0.)).child(main)),
        );
        col.into_any_element()
    }

    fn entry_composer(&self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        let mut row = div().flex().flex_col().gap(px(7.));
        row = row
            .child(
                div()
                    .flex()
                    .gap(px(7.))
                    .child(div().flex_1().child(self.entry_input(
                        JourneyField::Title,
                        "WHAT HAPPENED",
                        &self.entry_title.clone(),
                        "A sentence",
                        window,
                        cx,
                    )))
                    .child(div().w(px(130.)).child(self.entry_input(
                        JourneyField::Day,
                        "DAY",
                        &self.entry_day.clone(),
                        "2026-12-13",
                        window,
                        cx,
                    ))),
            )
            .child(
                div()
                    .flex()
                    .gap(px(7.))
                    .child(div().flex_1().child(self.entry_input(
                        JourneyField::Note,
                        "NOTE · OPTIONAL",
                        &self.entry_note.clone(),
                        "What it meant",
                        window,
                        cx,
                    )))
                    .child(div().flex_1().child(self.entry_input(
                        JourneyField::Url,
                        "LINK · OPTIONAL",
                        &self.entry_url.clone(),
                        "https://…",
                        window,
                        cx,
                    ))),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(7.))
                    .child(
                        div()
                            .px(px(12.))
                            .py(px(6.))
                            .rounded(px(if brass { 0. } else { 999. }))
                            .bg(c(pal.accent))
                            .cursor_pointer()
                            .child(self.mono(
                                "ADD TO JOURNEY",
                                if brass { 6.5 } else { 7.5 },
                                c(pal.on_accent),
                            ))
                            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                                this.submit_entry(cx)
                            })),
                    )
                    .child(
                        div()
                            .cursor_pointer()
                            .child(self.mono("CANCEL", if brass { 6.5 } else { 7.5 }, c(pal.text_3)))
                            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                                this.entry_open = false;
                                cx.notify();
                            })),
                    ),
            );
        row.into_any_element()
    }

    fn entry_input(
        &self,
        field: JourneyField,
        label: &str,
        value: &str,
        placeholder: &str,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        let handle = self.entry_focus(field).clone();
        let focused = handle.is_focused(window);
        let caret = || div().w(px(1.2)).h(px(12.)).bg(c(pal.accent));
        div()
            .flex()
            .flex_col()
            .gap(px(3.))
            .child(self.mono(label, if brass { 6. } else { 7. }, c(pal.text_3)))
            .child(
                div()
                    .flex()
                    .items_center()
                    .h(px(if brass { 34. } else { 38. }))
                    .px(px(10.))
                    .rounded(px(if brass { 0. } else { 9. }))
                    .border_1()
                    .border_color(if focused { c(pal.accent) } else { c(pal.line) })
                    .bg(if brass { a(0xFFFFFF, 0.015) } else { c(pal.bg_soft) })
                    .track_focus(&handle)
                    .child(if value.is_empty() && focused { caret() } else { div() })
                    .child(
                        div()
                            .flex_1()
                            .overflow_hidden()
                            .text_size(px(if brass { 10.5 } else { 11.5 }))
                            .text_color(if value.is_empty() { c(pal.text_3) } else { c(pal.text) })
                            .child(if value.is_empty() {
                                placeholder.to_string()
                            } else {
                                value.to_string()
                            }),
                    )
                    .child(if !value.is_empty() && focused { caret() } else { div() })
                    .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, window, cx| {
                        this.entry_goto(field, window, cx)
                    }))
                    .on_key_down(cx.listener(move |this, ev, window, cx| {
                        this.entry_key(field, ev, window, cx)
                    })),
            )
            .into_any_element()
    }
}
