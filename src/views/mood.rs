//! Mood: emojis, SVG marks, and the month's weather.

use gpui_kit::prelude::*;
use crate::charts;
use crate::icons;
use crate::model::*;
use crate::state::*;
use crate::views::short;
use crate::theme::{a, c};
use gpui_kit::*;

impl Lattice {
    pub(crate) fn view_mood(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        let today = self.mood_today().cloned();
        let series = self.mood_series(30);
        let avg = self.mood_avg(30);
        let streak = self.mood_streak();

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
                        "Mood · timestamped, private",
                        if brass { 7.5 } else { 9.0 },
                        c(pal.text_3),
                    ))
                    .child(
                        self.t(
                            if brass {
                                "The weather inside."
                            } else {
                                "How does today feel, honestly?"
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
                        self.t(format!("{avg:.1}"), if brass { 26. } else { 24. }, c(pal.text))
                            .font_family(if brass { self.serif() } else { self.sans() })
                            .line_height(px(26.)),
                    )
                    .child(self.mono(
                        format!("/ 6 · {}d streak", streak),
                        if brass { 8. } else { 9. },
                        c(pal.text_3),
                    )),
            );

        // picker
        let mut picker = div().flex().gap(px(if brass { 6. } else { 8. }));
        for key in QUICK_MOODS {
            let def = mood_def(key);
            let active = today.as_ref().map(|m| m.key == def.key).unwrap_or(false);
            let tone = c(pal.accent);
            let mut cell = div()
                .id(format!("mood-pick-{}", def.key))
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap(px(4.))
                .flex_1()
                .py(px(if brass { 14. } else { 15. }))
                .rounded(px(if brass { 1. } else { 18. }))
                .border_1()
                .border_color(if active {
                    tone
                } else {
                    c(pal.line)
                })
                .bg(if active {
                    if brass {
                        a(pal.accent, 0.10)
                    } else {
                        c(pal.accent_bg)
                    }
                } else if brass {
                    a(0xFFFFFF, 0.012)
                } else {
                    c(pal.surface)
                })
                .cursor_pointer()
                .child(self.t(
                    def.emoji,
                    if brass { 25. } else { 27. },
                    c(pal.text),
                ))
                .child(self.t(
                    def.label,
                    if brass { 10. } else { 11. },
                    if active {
                        c(pal.accent)
                    } else {
                        c(pal.text_2)
                    },
                ))
                .child(self.mono(
                    def.line,
                    if brass { 6.5 } else { 7.5 },
                    if active {
                        c(pal.text_2)
                    } else {
                        c(pal.text_3)
                    },
                ));

            if active {
                cell = cell.shadow(vec![crate::app::bs(
                    px(0.),
                    px(10.),
                    px(24.),
                    px(-14.),
                    a(pal.accent, 0.42),
                )]);
            } else {
                cell = cell.hover(move |s| {
                    s.border_color(tone)
                        .bg(if brass {
                            a(pal.accent, 0.05)
                        } else {
                            c(pal.accent_bg)
                        })
                });
            }

            picker = picker.child(cell.on_mouse_down(MouseButton::Left, cx.listener(
                move |this, _, _, cx| this.log_mood(def.key, cx),
            )));
        }

        // note + svg fields
        let mood_note_text = self.mood_note.clone();
        let note_field = self.text_field(
            "note",
            "mood-note",
            &mood_note_text,
            "A sentence you'd want to remember…",
            &self.mood_focus.clone(),
            window,
            cx,
        );
        let mood_svg_text = self.mood_svg.clone();
        let svg_field = self.text_field(
            "svg",
            "mood-svg",
            &mood_svg_text,
            "SVG mark · path or file:///C:/marks/sun.svg",
            &self.svg_focus.clone(),
            window,
            cx,
        );

        let mut note_row = div()
            .flex()
            .items_center()
            .gap(px(8.))
            .mt(px(if brass { 12. } else { 13. }))
            .child(div().flex_1().child(note_field))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .h(px(if brass { 36. } else { 40. }))
                    .px(px(if brass { 12. } else { 14. }))
                    .rounded(px(if brass { 1. } else { 12. }))
                    .border_1()
                    .border_color(c(pal.accent))
                    .cursor_pointer()
                    .child(
                        self.t("Attach mark", if brass { 9.5 } else { 10.5 }, c(pal.accent))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .hover(move |s| s.bg(a(pal.accent, 0.08)))
                    .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| this.apply_svg(cx))),
            );

        if today.as_ref().and_then(|m| m.svg.clone()).is_some() {
            let name = today
                .as_ref()
                .and_then(|m| m.svg.clone())
                .map(|s| short(&s, 28))
                .unwrap_or_default();
            note_row = note_row.child(self.mono(
                format!("mark attached · {name}"),
                if brass { 7. } else { 8. },
                c(pal.teal),
            ));
        }

        let picker_card = self
            .panel()
            .p(px(if brass { 18. } else { 20. }))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .mb(px(if brass { 13. } else { 14. }))
                    .child(
                        self.t(
                            if brass {
                                "Log today"
                            } else {
                                "Pick a mood — it timestamps itself"
                            },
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
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(10.))
                            .child(self.mono(
                                today
                                    .as_ref()
                                    .map(|m| {
                                        format!(
                                            "LOGGED {}",
                                            m.ts.split('T').nth(1).unwrap_or("").to_string()
                                        )
                                    })
                                    .unwrap_or_else(|| "NOT YET TODAY".into()),
                                if brass { 7.5 } else { 8.5 },
                                c(pal.text_3),
                            ))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(5.))
                                    .px(px(8.))
                                    .py(px(3.))
                                    .rounded(px(if brass { 0. } else { 999. }))
                                    .border_1()
                                    .border_color(a(pal.accent, 0.4))
                                    .cursor_pointer()
                                    .hover(move |s| s.bg(a(pal.accent, 0.08)))
                                    .child(self.mono(
                                        format!("ALL {} MOODS", MOODS.len()),
                                        if brass { 7. } else { 8. },
                                        c(pal.accent),
                                    ))
                                    .on_mouse_down(MouseButton::Left, cx.listener(
                                        |this, _, window, cx| {
                                            this.open_mood_editor(None, window, cx)
                                        },
                                    )),
                            ),
                    ),
            )
            .child(picker)
            .child(note_row)
            .child(div().mt(px(8.)).w_full().child(svg_field));

        // 30-day curve
        let curve_card = self
            .card()
            .p(px(if brass { 16. } else { 18. }))
            .child(
                div()
                    .flex()
                    .items_baseline()
                    .justify_between()
                    .mb(px(if brass { 10. } else { 12. }))
                    .child(
                        self.t(
                            if brass {
                                "Thirty days, felt"
                            } else {
                                "The month's weather"
                            },
                            if brass { 16. } else { 14. },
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
                        format!("avg {avg:.1} / 6"),
                        if brass { 8. } else { 9. },
                        c(pal.text_3),
                    )),
            )
            .child(charts::area(
                series.clone(),
                if brass { 96. } else { 104. },
                c(pal.accent),
                a(pal.accent, if brass { 0.16 } else { 0.14 }),
                a(pal.line, 0.8),
                Some(series.len() - 1),
                c(pal.accent),
            ));

        // distribution
        let counts = self.mood_counts();
        let total: usize = counts.iter().map(|(_, n)| n).sum::<usize>().max(1);
        let mut dist = div().flex().flex_col().gap(px(if brass { 8. } else { 9. }));
        for (def, count) in counts {
            let pct = count as f32 / total as f32;
            dist = dist.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(9.))
                    .child(self.t(def.emoji, 14.0, c(pal.text)))
                    .child(
                        div()
                            .w(px(52.))
                            .child(self.t(def.label, 10.5, c(pal.text_2))),
                    )
                    .child(
                        div()
                            .flex_1()
                            .child(self.progress_bar(
                                pct,
                                150.0,
                                if brass { 3. } else { 7. },
                                if def.score >= 4.0 {
                                    c(pal.olive)
                                } else if def.score >= 3.0 {
                                    c(pal.blue)
                                } else {
                                    c(pal.plum)
                                },
                            )),
                    )
                    .child(
                        div()
                            .w(px(34.))
                            .child(
                                self.mono(count.to_string(), 9.0, c(pal.text))
                                    .text_align(TextAlign::Right),
                            ),
                    ),
            );
        }

        // history
        let mut history = div().flex().flex_col();
        for (index, entry) in self.moods.iter().take(6).enumerate() {
            let def = mood_def(&entry.key);
            let time = entry.ts.replace('T', " · ");
            history = history.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .py(px(if brass { 8. } else { 9. }))
                    .when(index + 1 < self.moods.len().min(6), |d| {
                        d.border_b_1().border_color(a(pal.line, 0.7))
                    })
                    .child(self.t(def.emoji, 16.0, c(pal.text)))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .child(self.t(
                                if entry.note.trim().is_empty() {
                                    def.line.to_string()
                                } else {
                                    entry.note.clone()
                                },
                                11.5,
                                c(pal.text),
                            ))
                            .child(self.mono(
                                time,
                                if brass { 7. } else { 8. },
                                c(pal.text_3),
                            )),
                    )
                    .child(self.mono(
                        format!("{:.1}", def.score),
                        if brass { 9. } else { 10. },
                        c(pal.text_3),
                    ))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_center()
                            .w(px(22.))
                            .h(px(22.))
                            .rounded(px(if brass { 0. } else { 6. }))
                            .cursor_pointer()
                            .hover(move |s| s.bg(a(pal.accent, 0.09)))
                            .child(icons::icon("pencil", 10.0, c(pal.text_3)))
                            .on_mouse_down(MouseButton::Left, cx.listener({
                                let entry = entry.clone();
                                move |this, _, window, cx| {
                                    this.open_mood_editor(Some(entry.clone()), window, cx)
                                }
                            })),
                    ),
            );
        }
        if self.moods.is_empty() {
            history = history.child(self.t("No entries yet.", 12.0, c(pal.text_3)));
        }

        let side = div()
            .flex()
            .flex_col()
            .gap(px(if brass { 16. } else { 16. }))
            .child(curve_card)
            .child(
                self.card()
                    .p(px(if brass { 16. } else { 18. }))
                    .child(
                        self.mono("DISTRIBUTION", if brass { 7.5 } else { 8.5 }, c(pal.text_3))
                            .mb(px(10.)),
                    )
                    .child(dist),
            );

        let recent = self
            .card()
            .p(px(if brass { 16. } else { 18. }))
            .child(
                div()
                    .flex()
                    .items_baseline()
                    .justify_between()
                    .mb(px(6.))
                    .child(
                        self.t("Recent entries", 14.0, c(pal.text))
                            .font_family(if brass { self.serif() } else { self.sans() })
                            .font_weight(if brass {
                                FontWeight::NORMAL
                            } else {
                                FontWeight::SEMIBOLD
                            }),
                    )
                    .child(self.mono(
                        format!("{} TOTAL", self.moods.len()),
                        if brass { 7.5 } else { 8.5 },
                        c(pal.text_3),
                    )),
            )
            .child(history);

        div()
            .flex()
            .flex_col()
            .gap(px(16.))
            .child(head)
            .child(picker_card)
            .child(side)
            .child(recent)
            .into_any_element()
    }

    #[allow(clippy::too_many_arguments)]
    fn text_field(
        &mut self,
        kind: &'static str,
        id: &'static str,
        value: &str,
        placeholder: &str,
        focus: &FocusHandle,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        let focused = focus.is_focused(window);
        let empty = value.is_empty();
        let accent = c(pal.accent);
        let value = value.to_string();
        let target = focus.clone();
        let is_note = kind == "note";

        div()
            .id(id)
            .flex()
            .items_center()
            .gap(px(8.))
            .h(px(if brass { 36. } else { 40. }))
            .px(px(if brass { 11. } else { 13. }))
            .rounded(px(if brass { 1. } else { 12. }))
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
            .track_focus(focus)
            .child(icons::icon(
                if is_note { "pencil" } else { "star" },
                12.0,
                c(pal.text_3),
            ))
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_w(px(0.))
                    .items_center()
                    .text_size(px(if brass { 11. } else { 12. }))
                    .text_color(if empty { c(pal.text_3) } else { c(pal.text) })
                    .child(if empty && focused {
                        div().w(px(1.2)).h(px(13.)).bg(accent).ml(px(1.))
                    } else {
                        div()
                    })
                    .child(if empty {
                        placeholder.into()
                    } else {
                        value
                    })
                    .child(if !empty && focused {
                        div().w(px(1.2)).h(px(13.)).bg(accent).ml(px(1.))
                    } else {
                        div()
                    }),
            )
            .on_key_down(cx.listener(move |this, ev: &KeyDownEvent, _, cx| {
                let buffer = if is_note {
                    &mut this.mood_note
                } else {
                    &mut this.mood_svg
                };
                match ev.keystroke.key.as_str() {
                    "enter" => {
                        if is_note {
                            if let Some(def) = this.mood_today().map(|m| mood_def(&m.key)) {
                                let key = def.key;
                                this.log_mood(key, cx);
                            }
                        } else {
                            this.apply_svg(cx);
                        }
                    }
                    "backspace" => {
                        buffer.pop();
                        cx.notify();
                    }
                    _ => {
                        if let Some(ch) = &ev.keystroke.key_char {
                            if !ev.keystroke.modifiers.control
                                && !ev.keystroke.modifiers.platform
                            {
                                buffer.push_str(ch);
                                cx.notify();
                            }
                        }
                    }
                }
            }))
            .on_mouse_down(MouseButton::Left, cx.listener(move |_, _, window, cx| {
                target.focus(window, cx);
                cx.notify();
            }))
            .into_any_element()
    }
}
