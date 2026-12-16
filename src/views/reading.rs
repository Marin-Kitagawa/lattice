//! The reading list: a quiet queue of pages worth coming back to.

use crate::icons;
use crate::state::*;
use crate::text_input::{TextCallbacks, TextField};
use crate::theme::{a, c};
use gpui_kit::prelude::*;
use gpui_kit::*;

/// Reading progress always stays a whole percentage in 0..=100.
pub(crate) fn step_progress(current: i64, delta: i64) -> i64 {
    (current.clamp(0, 100) + delta).clamp(0, 100)
}

impl Lattice {
    pub(crate) fn view_reading(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        let selected = self.reading_list;
        let unread = self.reading_items.iter().filter(|item| !item.read).count();

        let mut col = div().flex().flex_col().gap(px(16.));
        col = col.child(self.section_title(
            "the reading list",
            "Keep what deserves a second look.",
            format!(
                "{} saved · {} unread · {} lists",
                self.reading_items.len(),
                unread,
                self.reading_lists.len()
            ),
        ));

        if self.reading_open {
            col = col.child(self.reading_composer(window, cx));
        }

        let mut lists = div().flex().flex_col().gap(px(4.)).w(px(210.));
        for list in self.reading_lists.clone() {
            let active = selected == Some(list.id);
            let id = list.id;
            lists = lists.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(7.))
                    .px(px(9.))
                    .py(px(7.))
                    .rounded(px(if brass { 0. } else { 9. }))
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
                    .child(icons::icon("book", 11.0, if active {
                        c(pal.accent)
                    } else {
                        c(pal.text_3)
                    }))
                    .child(
                        div()
                            .flex_1()
                            .text_size(px(if brass { 10.5 } else { 11.5 }))
                            .text_color(if active { c(pal.text) } else { c(pal.text_2) })
                            .child(list.name.clone()),
                    )
                    .child(
                        div()
                            .cursor_pointer()
                            .p(px(2.))
                            .child(icons::icon("x", 8.0, c(pal.text_3)))
                            .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                                this.remove_reading_list(id, cx)
                            })),
                    )
                    .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                        this.select_reading_list(id, cx)
                    })),
            );
        }
        lists = lists.child(
            div()
                .flex()
                .items_center()
                .gap(px(5.))
                .px(px(9.))
                .py(px(6.))
                .cursor_pointer()
                .child(icons::icon("plus", 9.0, c(pal.accent)))
                .child(self.mono("NEW LIST", if brass { 6.5 } else { 7.5 }, c(pal.accent)))
                .on_mouse_down(MouseButton::Left, cx.listener(|this, _, window, cx| {
                    this.open_reading_list_form(window, cx)
                })),
        );
        if let Some(form) = &self.reading_list_form {
            let focused = self.reading_list_focus.is_focused(window);
            let value = form.clone();
            let input = TextField::new(
                "reading.list_name",
                value,
                "list name",
                self.reading_list_focus.clone(),
                focused,
                self.sans(),
                10.5,
                c(pal.text),
                c(pal.text_3),
                c(pal.accent),
                a(pal.accent, 0.22),
            );
            lists = lists.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(4.))
                    .px(px(8.))
                    .py(px(5.))
                    .border_1()
                    .border_color(if focused { c(pal.accent) } else { c(pal.line) })
                    .rounded(px(if brass { 0. } else { 8. }))
                    .cursor_text()
                    .child(
                        div().flex_1().min_w(px(0.)).child(self.text_input(
                            input,
                            TextCallbacks::change(|this, text| {
                                this.reading_list_form = Some(text);
                            })
                            .on_enter(|this, _, cx| {
                                let name = this
                                    .reading_list_form
                                    .as_deref()
                                    .unwrap_or("")
                                    .trim()
                                    .to_string();
                                if !name.is_empty() {
                                    if let Some(account) = this.account.as_ref().map(|a| a.id) {
                                        if let Ok(id) = this.db.create_reading_list(account, &name) {
                                            this.reading_list = Some(id);
                                        }
                                    }
                                    this.reading_list_form = None;
                                    this.reload_reading();
                                    this.flash("Reading list created", cx);
                                }
                                cx.notify();
                            })
                            .on_escape(|this, _, cx| {
                                this.reading_list_form = None;
                                cx.notify();
                            }),
                            cx,
                        )),
                    ),
            );
        }

        let mut items = div().flex().flex_col().gap(px(6.));
        if self.reading_items.is_empty() {
            let mut empty = div()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap(px(6.))
                .py(px(44.))
                .child(icons::icon("book", 20.0, c(pal.text_3)))
                .child(self.t("Nothing queued here yet.", 13.0, c(pal.text_2)))
                .child(self.mono(
                    "SAVE A PAGE FROM THE APP OR THE BROWSER EXTENSION",
                    if brass { 6.5 } else { 7.5 },
                    c(pal.text_3),
                ));
            if !self.reading_open {
                empty = empty.child(
                    div()
                        .mt(px(6.))
                        .px(px(12.))
                        .py(px(6.))
                        .rounded(px(if brass { 0. } else { 999. }))
                        .bg(c(pal.accent))
                        .cursor_pointer()
                        .child(self.mono(
                            "SAVE THE FIRST LINK",
                            if brass { 6.5 } else { 7.5 },
                            c(pal.on_accent),
                        ))
                        .on_mouse_down(MouseButton::Left, cx.listener(|this, _, window, cx| {
                            this.open_reading_form(window, cx)
                        })),
                );
            }
            items = items.child(empty);
        }
        for item in self.reading_items.clone() {
            let id = item.id;
            let url = item.url.clone();
            let read = item.read;
            let progress = item.progress.clamp(0, 100);
            let highlights = item.highlights.clone();
            let editing_highlight = self
                .reading_note_edit
                .as_ref()
                .is_some_and(|(edit_id, _)| *edit_id == id);
            let host = item
                .url
                .split("://")
                .nth(1)
                .unwrap_or(&item.url)
                .split('/')
                .next()
                .unwrap_or("")
                .to_string();
            items = items.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .px(px(if brass { 10. } else { 12. }))
                    .py(px(9.))
                    .rounded(px(if brass { 0. } else { 10. }))
                    .border_1()
                    .border_color(a(pal.line, 0.8))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_center()
                            .w(px(20.))
                            .h(px(20.))
                            .rounded(px(if brass { 0. } else { 10. }))
                            .border_1()
                            .border_color(if read { c(pal.olive) } else { c(pal.line_2) })
                            .cursor_pointer()
                            .child(if read {
                                icons::icon("check", 10.0, c(pal.olive))
                            } else {
                                icons::icon("book", 9.0, c(pal.text_3))
                            })
                            .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                                this.toggle_reading_read(id, !read, cx)
                            })),
                    )
                    .child({
                        let bar_color = if read { c(pal.olive) } else { c(pal.accent) };
                        let mut main_col = div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_w(px(0.))
                            .gap(px(3.))
                            .child(
                                div()
                                    .text_size(px(if brass { 12. } else { 13. }))
                                    .text_color(if read { c(pal.text_3) } else { c(pal.text) })
                                    .child(item.title.clone()),
                            )
                            .child(self.mono(
                                if host.is_empty() {
                                    item.url.clone()
                                } else {
                                    host
                                },
                                if brass { 6.5 } else { 7.5 },
                                c(pal.text_3),
                            ))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(5.))
                                    .child(
                                        div()
                                            .w(px(110.))
                                            .h(px(4.))
                                            .rounded(px(999.))
                                            .bg(a(pal.line, 0.5))
                                            .child(
                                                div()
                                                    .w(px(110.0 * progress as f32 / 100.0))
                                                    .h(px(4.))
                                                    .rounded(px(999.))
                                                    .bg(bar_color),
                                            ),
                                    )
                                    .child(self.mono(
                                        format!("{progress}%"),
                                        if brass { 6.4 } else { 7.2 },
                                        c(pal.text_2),
                                    ))
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .w(px(17.))
                                            .h(px(17.))
                                            .rounded(px(if brass { 0. } else { 4. }))
                                            .border_1()
                                            .border_color(a(pal.line_2, 0.9))
                                            .cursor_pointer()
                                            .hover(move |s| s.bg(a(pal.accent, 0.1)))
                                            .child(self.mono(
                                                "−",
                                                if brass { 7.5 } else { 8.5 },
                                                c(pal.text_2),
                                            ))
                                            .on_mouse_down(
                                                MouseButton::Left,
                                                cx.listener(move |this, _, _, cx| {
                                                    cx.stop_propagation();
                                                    this.adjust_reading_progress(id, -10, cx)
                                                }),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .w(px(17.))
                                            .h(px(17.))
                                            .rounded(px(if brass { 0. } else { 4. }))
                                            .border_1()
                                            .border_color(a(pal.line_2, 0.9))
                                            .cursor_pointer()
                                            .hover(move |s| s.bg(a(pal.accent, 0.1)))
                                            .child(self.mono(
                                                "+",
                                                if brass { 7.5 } else { 8.5 },
                                                c(pal.text_2),
                                            ))
                                            .on_mouse_down(
                                                MouseButton::Left,
                                                cx.listener(move |this, _, _, cx| {
                                                    cx.stop_propagation();
                                                    this.adjust_reading_progress(id, 10, cx)
                                                }),
                                            ),
                                    ),
                            );
                        if editing_highlight {
                            let draft = self
                                .reading_note_edit
                                .as_ref()
                                .map(|(_, text)| text.clone())
                                .unwrap_or_default();
                            let focused = self.reading_note_edit_focus.is_focused(window);
                            let input = TextField::new(
                                format!("reading.highlight.{id}"),
                                draft,
                                "Quote or highlight that matters…",
                                self.reading_note_edit_focus.clone(),
                                focused,
                                self.sans(),
                                11.0,
                                c(pal.text),
                                c(pal.text_3),
                                c(pal.accent),
                                a(pal.accent, 0.22),
                            );
                            let field = self.text_input(
                                input,
                                TextCallbacks::change(|this, text| {
                                    if let Some((_, draft)) = this.reading_note_edit.as_mut() {
                                        *draft = text;
                                    }
                                })
                                .on_enter(|this, _, cx| this.save_reading_highlight_edit(cx))
                                .on_escape(|this, _, cx| {
                                    this.cancel_reading_highlight_edit(cx)
                                }),
                                cx,
                            );
                            main_col = main_col.child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(5.))
                                    .w_full()
                                    .child(div().flex_1().min_w(px(0.)).child(field))
                                    .child(self.mono(
                                        "ENTER SAVE · ESC CANCEL",
                                        if brass { 5.4 } else { 6.2 },
                                        c(pal.text_3),
                                    )),
                            );
                        } else if !highlights.trim().is_empty() {
                            main_col = main_col.child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(5.))
                                    .w_full()
                                    .child(icons::icon("star", 9.0, c(pal.accent)))
                                    .child(
                                        div()
                                            .flex_1()
                                            .min_w(px(0.))
                                            .child(self.t(
                                                highlights.clone(),
                                                if brass { 10.4 } else { 11.0 },
                                                c(pal.text_2),
                                            )),
                                    )
                                    .child(
                                        div()
                                            .cursor_pointer()
                                            .p(px(2.))
                                            .child(icons::icon("pencil", 9.0, c(pal.text_3)))
                                            .on_mouse_down(
                                                MouseButton::Left,
                                                cx.listener(move |this, _, window, cx| {
                                                    cx.stop_propagation();
                                                    this.open_reading_highlight_edit(
                                                        id, window, cx,
                                                    )
                                                }),
                                            ),
                                    ),
                            );
                        } else {
                            main_col = main_col.child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(4.))
                                    .cursor_pointer()
                                    .hover(move |s| s.opacity(0.8))
                                    .child(icons::icon("pencil", 8.0, c(pal.text_3)))
                                    .child(self.mono(
                                        "ADD HIGHLIGHT",
                                        if brass { 5.6 } else { 6.4 },
                                        c(pal.text_3),
                                    ))
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(move |this, _, window, cx| {
                                            cx.stop_propagation();
                                            this.open_reading_highlight_edit(id, window, cx)
                                        }),
                                    ),
                            );
                        }
                        main_col
                    })
                    .child(self.mono(
                        item.created_at.get(0..10).unwrap_or(""),
                        if brass { 6.5 } else { 7.5 },
                        c(pal.text_3),
                    ))
                    .child(self.mention_copy_button("reading-item", id, cx))
                    .child(
                        div()
                            .cursor_pointer()
                            .child(self.mono("OPEN", if brass { 6.5 } else { 7.5 }, c(pal.teal)))
                            .on_mouse_down(MouseButton::Left, cx.listener(move |_, _, _, _| {
                                crate::files::open_url(&url)
                            })),
                    )
                    .child(
                        div()
                            .cursor_pointer()
                            .p(px(3.))
                            .child(icons::icon("x", 9.0, c(pal.text_3)))
                            .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                                this.remove_reading_item(id, cx)
                            })),
                    ),
            );
        }

        let mut main = self
            .panel()
            .p(px(if brass { 14. } else { 16. }));
        if let Some(list_id) = selected {
            main = main.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .mb(px(10.))
                    .child(self.mono(
                        "READING LIST",
                        if brass { 6.5 } else { 7.5 },
                        c(pal.text_3),
                    ))
                    .child(self.mention_copy_button("reading", list_id, cx)),
            );
        }
        let main = main.child(items);

        col = col.child(
            div()
                .flex()
                .items_start()
                .gap(px(14.))
                .child(lists)
                .child(div().flex_1().min_w(px(0.)).child(main)),
        );

        let token = self.bridge_token.clone();
        let port = self
            .bridge_port
            .map(|port| port.to_string())
            .unwrap_or_else(|| "offline".into());
        let mut bridge_body = div()
            .flex()
            .flex_col()
            .gap(px(5.))
            .child(self.mono(
                format!("LOCAL BRIDGE · 127.0.0.1:{port}"),
                if brass { 7. } else { 8. },
                if self.bridge_port.is_some() {
                    c(pal.teal)
                } else {
                    c(pal.plum)
                },
            ))
            .child(self.mono(
                "THE CHROME / FIREFOX EXTENSIONS LIVE IN extensions/ · PASTE THIS TOKEN IN THEIR OPTIONS",
                if brass { 6. } else { 7. },
                c(pal.text_3),
            ))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(
                        div()
                            .px(px(8.))
                            .py(px(5.))
                            .rounded(px(if brass { 0. } else { 7. }))
                            .bg(if brass { a(0xFFFFFF, 0.02) } else { c(pal.bg_soft) })
                            .child(self.mono(
                                token.chars().take(18).collect::<String>() + "…",
                                if brass { 6.5 } else { 7.5 },
                                c(pal.text_2),
                            )),
                    )
                    .child(
                        div()
                            .cursor_pointer()
                            .child(self.mono("COPY TOKEN", if brass { 6.5 } else { 7.5 }, c(pal.accent)))
                            .on_mouse_down(MouseButton::Left, cx.listener(move |_, _, _, cx| {
                                cx.write_to_clipboard(ClipboardItem::new_string(token.clone()));
                            })),
                    ),
            );
        if let Some(note) = &self.bridge_note {
            bridge_body = bridge_body.child(self.mono(
                note.clone(),
                if brass { 6. } else { 7. },
                c(pal.text_3),
            ));
        }
        col = col.child(
            self.panel()
                .p(px(if brass { 14. } else { 16. }))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .child(self.t("Browser extension", 13.0, c(pal.text)))
                        .child(bridge_body),
                ),
        );
        col.into_any_element()
    }

    fn reading_composer(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        let mut row = div()
            .flex()
            .flex_col()
            .gap(px(7.))
            .child(
                div()
                    .flex()
                    .gap(px(7.))
                    .child(div().flex_1().child(self.reading_input(
                        ReadingField::Title,
                        "TITLE",
                        &self.reading_title.clone(),
                        "What did you save?",
                        window,
                        cx,
                    )))
                    .child(div().flex_1().child(self.reading_input(
                        ReadingField::Url,
                        "URL",
                        &self.reading_url.clone(),
                        "https://…",
                        window,
                        cx,
                    ))),
            )
            .child(self.reading_input(
                ReadingField::Note,
                "NOTE · OPTIONAL",
                &self.reading_note.clone(),
                "Why it is worth keeping",
                window,
                cx,
            ));
        row = row.child(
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
                            "SAVE LINK",
                            if brass { 6.5 } else { 7.5 },
                            c(pal.on_accent),
                        ))
                        .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                            this.submit_reading(cx)
                        })),
                )
                .child(
                    div()
                        .cursor_pointer()
                        .child(self.mono("CANCEL", if brass { 6.5 } else { 7.5 }, c(pal.text_3)))
                        .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                            this.reading_open = false;
                            cx.notify();
                        })),
                )
                .child(self.mono(
                    "ENTER MOVES THROUGH THE FIELDS",
                    if brass { 6. } else { 7. },
                    c(pal.text_3),
                )),
        );
        self.panel()
            .p(px(if brass { 14. } else { 16. }))
            .child(row)
            .into_any_element()
    }

    fn reading_input(
        &mut self,
        field: ReadingField,
        label: &str,
        value: &str,
        placeholder: &str,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        let handle = self.reading_focus(field).clone();
        let focused = handle.is_focused(window);
        let input = TextField::new(
            format!("reading.{field:?}"),
            value,
            placeholder,
            handle,
            focused,
            self.sans(),
            if brass { 10.5 } else { 11.5 },
            c(pal.text),
            c(pal.text_3),
            c(pal.accent),
            a(pal.accent, 0.22),
        );
        let callbacks = TextCallbacks::change(move |this, text| {
            match field {
                ReadingField::Title => this.reading_title = text,
                ReadingField::Url => this.reading_url = text,
                ReadingField::Note => this.reading_note = text,
            }
        })
        .on_enter(move |this, window, cx| {
            this.reading_field = field;
            match field {
                ReadingField::Title => this.reading_goto(ReadingField::Url, window, cx),
                ReadingField::Url => this.reading_goto(ReadingField::Note, window, cx),
                ReadingField::Note => this.submit_reading(cx),
            }
        })
        .on_escape(|this, _, cx| {
            this.reading_open = false;
            cx.notify();
        });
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
                    .cursor_text()
                    .child(self.text_input(input, callbacks, cx)),
            )
            .into_any_element()
    }

}

#[cfg(test)]
mod tests {
    use super::step_progress;

    #[test]
    fn progress_steps_up_and_down_by_ten() {
        assert_eq!(step_progress(0, 10), 10);
        assert_eq!(step_progress(40, 10), 50);
        assert_eq!(step_progress(40, -10), 30);
    }

    #[test]
    fn progress_clamps_to_zero_and_one_hundred() {
        assert_eq!(step_progress(0, -10), 0);
        assert_eq!(step_progress(5, -10), 0);
        assert_eq!(step_progress(95, 10), 100);
        assert_eq!(step_progress(100, 10), 100);
    }

    #[test]
    fn out_of_range_stored_values_are_clamped_first() {
        assert_eq!(step_progress(-50, 10), 10);
        assert_eq!(step_progress(250, -10), 90);
        assert_eq!(step_progress(100, 0), 100);
    }
}
