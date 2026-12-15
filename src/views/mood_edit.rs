//! Mood editor: the full emotional vocabulary, a note, and an SVG mark.

use crate::icons;
use crate::model::*;
use crate::state::*;
use crate::text_input::{TextCallbacks, TextField};
use crate::theme::{a, c};
use gpui_kit::component::Icon;
use gpui_kit::prelude::*;
use gpui_kit::*;

impl Lattice {
    pub(crate) fn mood_editor_modal(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        let Some(editor) = self.mood_editor.as_ref() else {
            return div().into_any_element();
        };
        let (id, key, note, svg, search, ts) = (
            editor.id,
            editor.key.clone(),
            editor.note.clone(),
            editor.svg.clone(),
            editor.search.clone(),
            editor.ts.clone(),
        );
        let def = mood_def(&key);
        let focus = self.mood_editor_focus.clone();
        let query = search.trim().to_lowercase();
        let today = chrono::Local::now().format("%Y-%m-%d").to_string();
        let today_count = self.moods.iter().filter(|m| m.day == today).count();

        let mut body = div()
            .flex()
            .flex_col()
            .gap(px(12.))
            .id("mood-editor-scroll")
            .max_h(px(560.))
            .overflow_y_scroll()
            .pr(px(4.));

        body = body.child(
            div()
                .flex()
                .items_center()
                .gap(px(14.))
                .p(px(if brass { 10. } else { 12. }))
                .rounded(px(if brass { 1. } else { 14. }))
                .border_1()
                .border_color(c(pal.line))
                .bg(if brass {
                    a(0xFFFFFF, 0.012)
                } else {
                    c(pal.bg_soft)
                })
                .child(self.t(def.emoji, if brass { 42. } else { 44. }, c(pal.text)))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .flex_1()
                        .child(self.t(
                            format!("{} · {:.1}/6", def.label, def.score),
                            if brass { 16. } else { 15. },
                            c(pal.text),
                        ))
                        .child(self.t(def.line.to_string(), 11.5, c(pal.text_2)))
                        .child(self.mono(
                            format!("{} · {}", def.category.to_uppercase(), ts),
                            if brass { 6.5 } else { 7.5 },
                            c(pal.text_3),
                        )),
                ),
        );

        body = body.child(self.med_field(
            "SEARCH MOODS",
            MoodField::Search,
            &search,
            "try: tired, angry, hopeful…",
            11.0,
            1,
            window,
            cx,
        ));

        for category in MOOD_CATEGORIES {
            let defs: Vec<MoodDef> = MOODS
                .iter()
                .copied()
                .filter(|m| m.category == category)
                .filter(|m| {
                    query.is_empty()
                        || m.label.contains(&query)
                        || m.line.to_lowercase().contains(&query)
                        || m.category.to_lowercase().contains(&query)
                })
                .collect();
            if defs.is_empty() {
                continue;
            }
            let mut chips = div().flex().flex_wrap().gap(px(5.));
            for mood in defs {
                let active = mood.key == key;
                let mut chip = div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .px(px(8.))
                    .py(px(4.))
                    .rounded(px(if brass { 0. } else { 999. }))
                    .border_1()
                    .border_color(if active { c(pal.accent) } else { a(pal.line, 0.9) })
                    .bg(if active {
                        if brass {
                            a(pal.accent, 0.12)
                        } else {
                            c(pal.accent_bg)
                        }
                    } else {
                        a(0x000000, 0.0)
                    })
                    .cursor_pointer()
                    .child(self.t(
                        mood.emoji,
                        if brass { 14. } else { 15. },
                        c(pal.text),
                    ))
                    .child(self.t(
                        mood.label,
                        if brass { 9. } else { 9.5 },
                        if active { c(pal.accent) } else { c(pal.text_2) },
                    ));
                if !active {
                    chip = chip.hover(move |s| s.bg(a(pal.accent, 0.06)));
                }
                chips = chips.child(chip.on_mouse_down(MouseButton::Left, cx.listener(
                    move |this, _, _, cx| this.pick_mood_in_editor(mood.key, cx),
                )));
            }
            body = body.child(self.med_section(category.to_uppercase(), chips));
        }

        body = body.child(self.med_field(
            "NOTE",
            MoodField::Note,
            &note,
            "What is this feeling made of?",
            11.5,
            3,
            window,
            cx,
        ));

        let mut svg_row = div().flex().items_center().gap(px(8.));
        if let Some(bytes) = mood_mark_bytes(&svg) {
            svg_row = svg_row.child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .w(px(34.))
                    .h(px(34.))
                    .rounded(px(if brass { 0. } else { 8. }))
                    .border_1()
                    .border_color(c(pal.line_2))
                    .child(
                        Icon::default()
                            .data(bytes.as_slice())
                            .w(px(28.))
                            .h(px(28.))
                            .text_color(c(pal.teal)),
                    ),
            );
        }
        svg_row = svg_row.child(div().flex_1().child(self.med_field(
            "SVG MARK · PATH OR INLINE SVG",
            MoodField::Svg,
            &svg,
            "C:/marks/sun.svg or <svg …>",
            10.5,
            1,
            window,
            cx,
        )));
        body = body.child(svg_row);

        if let Some(mood_id) = id {
            let day = ts.get(0..10).unwrap_or(&today).to_string();
            body = body.child(self.attachment_section(
                "mood",
                mood_id,
                Some(&day),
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
                    .when(id.is_some(), |d| {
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
                                    "DELETE ENTRY",
                                    if brass { 7. } else { 8. },
                                    c(pal.plum),
                                ))
                                .on_mouse_down(MouseButton::Left, cx.listener(
                                    move |this, _, _, cx| {
                                        if let Some(id) = id {
                                            this.delete_mood_entry(id, cx)
                                        }
                                    },
                                )),
                        )
                    })
                    .child(self.mono(
                        format!("{} MOODS · ONE FEELING AT A TIME", MOODS.len()),
                        if brass { 6.5 } else { 7.5 },
                        c(pal.text_3),
                    )),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(self.med_button("Cancel", false, {
                        move |this: &mut Self, cx: &mut Context<Self>| this.close_mood_editor(cx)
                    }, cx))
                    .child(self.med_button("Save mood", true, {
                        move |this: &mut Self, cx: &mut Context<Self>| this.save_mood_editor(cx)
                    }, cx)),
            );

        let card = div()
            .flex()
            .flex_col()
            .gap(px(12.))
            .w(px(780.))
            .max_h(px(780.))
            .p(px(if brass { 22. } else { 24. }))
            .rounded(px(if brass { 2. } else { 20. }))
            .border_1()
            .border_color(c(pal.line_2))
            .bg(c(pal.surface))
            .shadow(vec![crate::app::bs(px(0.), px(24.), px(60.), px(-26.), a(pal.shadow, 0.45))])
            .track_focus(&focus)
            .on_key_down(cx.listener(|this, ev: &KeyDownEvent, _, cx| {
                if ev.keystroke.key == "escape" {
                    this.close_mood_editor(cx);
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
                            .child(icons::icon("smile", 18.0, c(pal.accent)))
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .child(self.t(
                                        if id.is_some() {
                                            "Edit mood".to_string()
                                        } else {
                                            "Log a mood".to_string()
                                        },
                                        if brass { 18. } else { 17. },
                                        c(pal.text),
                                    ))
                                    .child(self.mono(
                                        format!(
                                            "{} · {} TRACKED TODAY",
                                            def.label.to_uppercase(),
                                            today_count
                                        ),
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
                                this.close_mood_editor(cx)
                            })),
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

    fn med_section(&self, label: String, content: impl IntoElement) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        div()
            .flex()
            .flex_col()
            .gap(px(5.))
            .child(self.mono(
                label,
                if brass { 6.5 } else { 7.5 },
                c(pal.text_3),
            ))
            .child(content)
            .into_any_element()
    }

    #[allow(clippy::too_many_arguments)]
    fn med_field(
        &mut self,
        label: &str,
        field: MoodField,
        value: &str,
        placeholder: &str,
        size: f32,
        rows: usize,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        let handle = self.mood_editor_focus(field).clone();
        let focused = handle.is_focused(window);
        let mut input = TextField::new(
            format!("mood.{field:?}"),
            value,
            placeholder,
            handle,
            focused,
            if field == MoodField::Svg { self.mono_font() } else { self.sans() },
            size,
            c(pal.text),
            c(pal.text_3),
            c(pal.accent),
            a(pal.accent, 0.22),
        );
        if rows > 1 {
            input = input.multiline(rows);
        }
        let changed = move |this: &mut Self, text: String| {
            if let Some(editor) = this.mood_editor.as_mut() {
                match field {
                    MoodField::Search => editor.search = text,
                    MoodField::Note => editor.note = text,
                    MoodField::Svg => editor.svg = text,
                }
            }
        };
        let enter_field = field;
        let tab_field = field;
        let callbacks = TextCallbacks::change(changed)
            .on_enter(move |this, window, cx| {
                this.mood_field = enter_field;
                match enter_field {
                    MoodField::Search => this.mood_goto(MoodField::Note, window, cx),
                    MoodField::Note => this.mood_goto(MoodField::Svg, window, cx),
                    MoodField::Svg => this.save_mood_editor(cx),
                }
            })
            .on_escape(move |this, _, cx| this.close_mood_editor(cx))
            .on_tab(move |this, backward, window, cx| {
                let order = [MoodField::Search, MoodField::Note, MoodField::Svg];
                let Some(index) = order.iter().position(|f| *f == tab_field) else { return; };
                let next = if backward {
                    order[(index + order.len() - 1) % order.len()]
                } else {
                    order[(index + 1) % order.len()]
                };
                this.mood_field = next;
                this.mood_goto(next, window, cx);
            });
        let field_view = self.text_input(input, callbacks, cx);

        let mut boxed = div()
            .flex()
            .flex_col()
            .px(px(if brass { 9. } else { 10. }))
            .py(px(if brass { 6. } else { 7. }))
            .rounded(px(if brass { 1. } else { 9. }))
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

    fn med_button(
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

/// Raw SVG bytes for preview: inline `<svg>` or a local file path / file:// URL.
fn mood_mark_bytes(raw: &str) -> Option<Vec<u8>> {
    let value = raw.trim();
    if value.is_empty() {
        return None;
    }
    if value.starts_with("<svg") || value.starts_with("<?xml") {
        return Some(value.as_bytes().to_vec());
    }
    let path = value.strip_prefix("file://").unwrap_or(value);
    let path = if cfg!(windows) {
        path.trim_start_matches('/').replace('/', "\\")
    } else {
        path.to_string()
    };
    std::fs::read(path).ok()
}
