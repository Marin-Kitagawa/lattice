//! "New status" modal: creates an account-defined status, which automatically
//! becomes a new board column. Existing custom statuses can be removed here.

use crate::app::group_color;
use crate::icons;
use crate::model::*;
use crate::state::*;
use crate::text_input::{TextCallbacks, TextField};
use crate::theme::{a, c, tone_color};
use gpui_kit::prelude::*;
use gpui_kit::*;

impl Lattice {
    pub(crate) fn status_modal(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        let Some(form) = self.status_form.clone() else {
            return div().into_any_element();
        };
        let editing = form.id.is_some();

        let label_color = c(pal.text_3);
        let label_size = if brass { 6.8 } else { 7.8 };
        let section_label = |this: &Self, text: &'static str| {
            this.mono(text, label_size, label_color)
        };

        let focused = form.focus.is_focused(window);
        let input = TextField::new(
            "status.name",
            form.name.clone(),
            "e.g. blocked, waiting, review",
            form.focus.clone(),
            focused,
            self.sans(),
            13.0,
            c(pal.text),
            c(pal.text_3),
            c(pal.accent),
            a(pal.accent, 0.22),
        );
        let name_input = self.text_input(
            input,
            TextCallbacks::change(|this, text| {
                if let Some(f) = this.status_form.as_mut() {
                    f.name = text;
                }
            })
            .on_enter(|this, _, cx| this.save_custom_status(cx))
            .on_escape(|this, _, cx| this.close_status_form(cx)),
            cx,
        );
        let name_box = div()
            .flex()
            .items_center()
            .gap(px(4.))
            .px(px(10.))
            .py(px(7.))
            .border_1()
            .border_color(if focused { c(pal.accent) } else { a(pal.line, 0.95) })
            .rounded(px(if brass { 1. } else { 9. }))
            .bg(if brass { a(0xFFFFFF, 0.015) } else { c(pal.bg_soft) })
            .cursor_text()
            .child(div().flex_1().min_w(px(0.)).child(name_input));

        // icon library picker (same searchable vector icons as categories)
        let hits = icons::search_icons(&form.icon_search, &form.icon_group);
        let hit_count = hits.len();
        let total_icons = icons::CATEGORY_ICONS.len();
        let icon_search_focused = form.icon_focus.is_focused(window);
        let icon_search_active =
            !form.icon_search.trim().is_empty() || !form.icon_group.is_empty();
        let icon_status_text = if icon_search_active {
            format!("{hit_count} OF {total_icons} ICONS · ENTER PICKS FIRST")
        } else {
            format!("{total_icons} ICONS · SEARCH BY NAME, MEANING OR GROUP")
        };
        let icon_input = TextField::new(
            "status.icon_search",
            form.icon_search.clone(),
            "Search icons - try blocked, clock, flag, star, pause...",
            form.icon_focus.clone(),
            icon_search_focused,
            self.sans(),
            if brass { 10.5 } else { 11.5 },
            c(pal.text),
            c(pal.text_3),
            c(pal.accent),
            a(pal.accent, 0.22),
        );
        let mut icon_search_field = div()
            .flex()
            .items_center()
            .gap(px(7.))
            .h(px(32.))
            .px(px(9.))
            .rounded(px(if brass { 0. } else { 8. }))
            .border_1()
            .border_color(if icon_search_focused {
                c(pal.accent)
            } else {
                c(pal.line_2)
            })
            .bg(if brass {
                a(0xFFFFFF, 0.015)
            } else {
                c(pal.bg_soft)
            })
            .cursor_text()
            .child(icons::icon(
                "search",
                11.0,
                if icon_search_focused {
                    c(pal.accent)
                } else {
                    c(pal.text_3)
                },
            ))
            .child(
                div().flex_1().min_w(px(0.)).child(self.text_input(
                    icon_input,
                    TextCallbacks::change(|this, text| {
                        if let Some(f) = this.status_form.as_mut() {
                            f.icon_search = text;
                        }
                    })
                    .on_enter(|this, _, cx| {
                        let picked = this.status_form.as_ref().and_then(|f| {
                            icons::search_icons(&f.icon_search, &f.icon_group)
                                .first()
                                .map(|name| (*name).to_string())
                        });
                        if let (Some(f), Some(name)) = (this.status_form.as_mut(), picked) {
                            f.icon = name;
                        }
                        cx.notify();
                    })
                    .on_escape(|this, _, cx| this.close_status_form(cx)),
                    cx,
                )),
            );
        if !form.icon_search.is_empty() {
            icon_search_field = icon_search_field.child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .w(px(18.))
                    .h(px(18.))
                    .rounded(px(if brass { 0. } else { 999. }))
                    .cursor_pointer()
                    .hover(move |s| s.bg(a(pal.accent, 0.10)))
                    .child(icons::icon("x", 9.0, c(pal.text_3)))
                    .on_mouse_down(MouseButton::Left, cx.listener(|this, _, window, cx| {
                        cx.stop_propagation();
                        let focus = if let Some(f) = this.status_form.as_mut() {
                            f.icon_search.clear();
                            Some(f.icon_focus.clone())
                        } else {
                            None
                        };
                        if let Some(focus) = focus {
                            focus.focus(window, cx);
                        }
                        cx.notify();
                    })),
            );
        }

        let mut icon_group_row = div().flex().flex_wrap().items_center().gap(px(4.));
        let mut icon_group_specs: Vec<(String, String)> =
            vec![(String::new(), "All".to_string())];
        for (key, label) in icons::ICON_GROUPS.iter().copied() {
            icon_group_specs.push((key.to_string(), label.to_string()));
        }
        for (key, label) in icon_group_specs {
            let active = form.icon_group == key;
            let key_owned = key.clone();
            icon_group_row = icon_group_row.child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .h(px(21.))
                    .px(px(7.))
                    .rounded(px(if brass { 0. } else { 999. }))
                    .border_1()
                    .border_color(if active {
                        c(pal.accent)
                    } else {
                        a(pal.line, 0.75)
                    })
                    .bg(if active {
                        a(pal.accent, 0.13)
                    } else {
                        a(0x000000, 0.0)
                    })
                    .cursor_pointer()
                    .hover(move |s| s.border_color(a(pal.accent, 0.6)))
                    .child(self.mono(
                        label.to_uppercase(),
                        if brass { 5.8 } else { 6.6 },
                        if active { c(pal.accent) } else { c(pal.text_2) },
                    ))
                    .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                        if let Some(f) = this.status_form.as_mut() {
                            f.icon_group = key_owned.clone();
                        }
                        cx.notify();
                    })),
            );
        }

        let mut icon_grid = div().flex().flex_wrap().gap(px(4.));
        let no_icon_active = form.icon.trim().is_empty();
        icon_grid = icon_grid.child(
            div()
                .flex()
                .items_center()
                .justify_center()
                .h(px(30.))
                .px(px(8.))
                .rounded(px(if brass { 0. } else { 7. }))
                .border_1()
                .border_color(if no_icon_active {
                    c(pal.accent)
                } else {
                    a(pal.line, 0.7)
                })
                .bg(if no_icon_active {
                    a(pal.accent, 0.12)
                } else if brass {
                    a(0xFFFFFF, 0.015)
                } else {
                    c(pal.bg_soft)
                })
                .cursor_pointer()
                .hover(move |s| s.border_color(a(pal.accent, 0.55)))
                .child(self.mono(
                    "NO ICON",
                    if brass { 5.8 } else { 6.6 },
                    if no_icon_active {
                        c(pal.accent)
                    } else {
                        c(pal.text_3)
                    },
                ))
                .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                    if let Some(f) = this.status_form.as_mut() {
                        f.icon.clear();
                    }
                    cx.notify();
                })),
        );
        for (index, name) in hits.iter().enumerate() {
            let active = form.icon.as_str() == *name;
            let name_owned = name.to_string();
            icon_grid = icon_grid.child(
                div()
                    .id(("status-icon", index))
                    .flex()
                    .items_center()
                    .justify_center()
                    .w(px(34.))
                    .h(px(30.))
                    .rounded(px(if brass { 0. } else { 7. }))
                    .border_1()
                    .border_color(if active {
                        c(pal.accent)
                    } else {
                        a(pal.line, 0.7)
                    })
                    .bg(if active {
                        a(pal.accent, 0.14)
                    } else if brass {
                        a(0xFFFFFF, 0.015)
                    } else {
                        c(pal.bg_soft)
                    })
                    .cursor_pointer()
                    .hover(move |s| s.border_color(a(pal.accent, 0.55)))
                    .child(icons::icon(
                        name,
                        15.0,
                        if active { c(pal.accent) } else { c(pal.text_2) },
                    ))
                    .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                        if let Some(f) = this.status_form.as_mut() {
                            f.icon = name_owned.clone();
                        }
                        cx.notify();
                    })),
            );
        }
        if hits.is_empty() {
            icon_grid = icon_grid.child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(3.))
                    .py(px(6.))
                    .child(self.t(
                        "No icons match that search.",
                        if brass { 11. } else { 11.5 },
                        c(pal.text_2),
                    ))
                    .child(self.mono(
                        "TRY A SYNONYM, ANOTHER GROUP CHIP OR FEWER LETTERS",
                        if brass { 6. } else { 7. },
                        c(pal.text_3),
                    )),
            );
        }
        let icon_section = div()
            .flex()
            .flex_col()
            .gap(px(6.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(section_label(self, "ICON"))
                    .child(self.mono(
                        icon_status_text,
                        if brass { 5.8 } else { 6.8 },
                        c(pal.text_3),
                    )),
            )
            .child(icon_search_field)
            .child(icon_group_row)
            .child(
                div()
                    .id("status-icon-scroll")
                    .max_h(px(104.))
                    .overflow_y_scroll()
                    .pr(px(4.))
                    .child(icon_grid),
            );

        // glyph picker
        let mut glyph_row = div().flex().flex_wrap().items_center().gap(px(5.));
        for glyph in ["◆", "●", "▲", "■", "★", "✦", "⚑", "✓", "◐", "→", "♦", "☐"] {
            let active = form.glyph == glyph;
            let glyph_value = glyph.to_string();
            glyph_row = glyph_row.child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .w(px(30.))
                    .h(px(28.))
                    .rounded(px(if brass { 1. } else { 7. }))
                    .border_1()
                    .border_color(if active { c(pal.accent) } else { a(pal.line, 0.9) })
                    .bg(if active {
                        a(pal.accent, 0.13)
                    } else if brass {
                        a(0xFFFFFF, 0.012)
                    } else {
                        c(pal.bg_soft)
                    })
                    .cursor_pointer()
                    .hover(move |s| s.border_color(a(pal.accent, 0.6)))
                    .child(self.mono(
                        glyph,
                        13.0,
                        if active { c(pal.accent) } else { c(pal.text_2) },
                    ))
                    .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                        if let Some(f) = this.status_form.as_mut() {
                            f.glyph = glyph_value.clone();
                        }
                        cx.notify();
                    })),
            );
        }

        // tone picker
        let mut tone_row = div().flex().flex_wrap().items_center().gap(px(6.));
        for (key, name) in [
            ("accent", "Accent"),
            ("olive", "Olive"),
            ("blue", "Blue"),
            ("plum", "Plum"),
            ("teal", "Teal"),
            ("rose", "Rose"),
        ] {
            let active = form.tone == key;
            let tone = tone_color(&pal, key);
            let key_value = key.to_string();
            tone_row = tone_row.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .px(px(9.))
                    .py(px(5.))
                    .rounded(px(if brass { 1. } else { 999. }))
                    .border_1()
                    .border_color(if active { tone } else { a(pal.line, 0.9) })
                    .bg(if active {
                        tone.opacity(if brass { 0.18 } else { 0.14 })
                    } else {
                        a(0x000000, 0.0)
                    })
                    .cursor_pointer()
                    .hover(move |s| s.border_color(a(pal.accent, 0.55)))
                    .child(div().w(px(7.)).h(px(7.)).rounded(px(3.5)).bg(tone))
                    .child(self.t(
                        name,
                        if brass { 10.5 } else { 11. },
                        if active { c(pal.text) } else { c(pal.text_2) },
                    ))
                    .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                        if let Some(f) = this.status_form.as_mut() {
                            f.tone = key_value.clone();
                        }
                        cx.notify();
                    })),
            );
        }

        // group picker
        let mut group_row = div().flex().flex_wrap().items_center().gap(px(6.));
        for group in StatusGroup::ALL {
            let active = form.group == group;
            let tone = group_color(&pal, group);
            group_row = group_row.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .px(px(9.))
                    .py(px(5.))
                    .rounded(px(if brass { 1. } else { 999. }))
                    .border_1()
                    .border_color(if active { tone } else { a(pal.line, 0.9) })
                    .bg(if active {
                        tone.opacity(0.14)
                    } else {
                        a(0x000000, 0.0)
                    })
                    .cursor_pointer()
                    .hover(move |s| s.border_color(a(pal.accent, 0.55)))
                    .child(div().w(px(6.)).h(px(6.)).rounded(px(3.)).bg(tone))
                    .child(self.t(
                        group.name(),
                        if brass { 10.5 } else { 11. },
                        if active { c(pal.text) } else { c(pal.text_2) },
                    ))
                    .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                        if let Some(f) = this.status_form.as_mut() {
                            f.group = group;
                        }
                        cx.notify();
                    })),
            );
        }

        // settled toggle
        let settled = form.settled;
        let settled_toggle = div()
            .flex()
            .items_center()
            .gap(px(8.))
            .cursor_pointer()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .w(px(16.))
                    .h(px(16.))
                    .rounded(px(if brass { 1. } else { 5. }))
                    .border_1()
                    .border_color(if settled { c(pal.accent) } else { a(pal.text_3, 0.6) })
                    .bg(if settled {
                        c(pal.accent)
                    } else {
                        a(0x000000, 0.0)
                    })
                    .when(settled, |d| d.child(icons::icon("check", 9.0, c(pal.bg)))),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .child(self.t(
                        "Counts as settled",
                        if brass { 11. } else { 11.5 },
                        c(pal.text),
                    ))
                    .child(self.mono(
                        "STOPS COUNTING TOWARD OPEN, LIKE DONE OR CANCELED",
                        if brass { 6.2 } else { 7.0 },
                        c(pal.text_3),
                    )),
            )
            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                if let Some(f) = this.status_form.as_mut() {
                    f.settled = !f.settled;
                }
                cx.notify();
            }));

        // existing custom statuses
        let existing = self.custom_statuses.clone();
        let mut list = div().flex().flex_col().gap(px(5.)).w_full();
        if existing.is_empty() {
            list = list.child(self.t(
                "No custom statuses yet. The first one will get its own board column.",
                if brass { 11. } else { 11.5 },
                c(pal.text_3),
            ));
        }
        for def in existing {
            let status = Status::Custom(def.id);
            let id = def.id;
            let tone = tone_color(&pal, &def.tone);
            list = list.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .w_full()
                    .px(px(9.))
                    .py(px(6.))
                    .rounded(px(if brass { 1. } else { 8. }))
                    .border_1()
                    .border_color(a(pal.line, 0.85))
                    .bg(if brass {
                        a(0xFFFFFF, 0.015)
                    } else {
                        c(pal.bg_soft)
                    })
                    .child(self.status_badge(status, 17.0))
                    .child(self.mono(status.code(), if brass { 8. } else { 9. }, c(pal.text_3)))
                    .child(self.t(
                        def.name.clone(),
                        if brass { 12. } else { 12.5 },
                        c(pal.text),
                    ))
                    .child(self.mono(
                        format!(
                            "{} · {}",
                            def.group.name().to_uppercase(),
                            if def.settled { "SETTLED" } else { "OPEN" }
                        ),
                        if brass { 6.4 } else { 7.2 },
                        tone,
                    ))
                    .child(div().flex_1())
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_center()
                            .w(px(24.))
                            .h(px(24.))
                            .rounded(px(if brass { 1. } else { 6. }))
                            .cursor_pointer()
                            .hover(move |s| s.bg(a(pal.accent, 0.12)))
                            .child(icons::icon("pencil", 11.0, c(pal.text_3)))
                            .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, window, cx| {
                                cx.stop_propagation();
                                this.open_status_edit_form(id, window, cx);
                            })),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_center()
                            .w(px(24.))
                            .h(px(24.))
                            .rounded(px(if brass { 1. } else { 6. }))
                            .cursor_pointer()
                            .hover(move |s| s.bg(a(pal.plum, 0.12)))
                            .child(icons::icon("trash", 11.0, c(pal.text_3)))
                            .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                                cx.stop_propagation();
                                this.delete_custom_status(id, cx);
                            })),
                    ),
            );
        }

        let card = div()
            .flex()
            .flex_col()
            .gap(px(12.))
            .w(px(620.))
            .max_h(px(780.))
            .p(px(if brass { 22. } else { 24. }))
            .rounded(px(if brass { 2. } else { 20. }))
            .border_1()
            .border_color(if brass { c(pal.line) } else { c(pal.line_2) })
            .bg(c(pal.surface))
            .shadow(vec![crate::app::bs(
                px(0.),
                px(24.),
                px(60.),
                px(-26.),
                a(pal.shadow, 0.45),
            )])
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(3.))
                            .child(self.mono("the board", if brass { 7. } else { 8. }, c(pal.accent)))
                            .child(
                                self.t(
                                    if editing { "Edit status" } else { "New status" },
                                    if brass { 21. } else { 19. },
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
                                if editing {
                                    "CUSTOM STATUS · EDIT NAME, ICON, COLOUR, GROUP OR SETTLED"
                                } else {
                                    "CUSTOM STATUS · ITS BOARD COLUMN IS CREATED AUTOMATICALLY"
                                },
                                if brass { 6.5 } else { 7.5 },
                                c(pal.text_3),
                            )),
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
                                this.close_status_form(cx)
                            })),
                    ),
            )
            .child(
                div()
                    .id("status-modal-scroll")
                    .flex()
                    .flex_col()
                    .gap(px(11.))
                    .max_h(px(560.))
                    .overflow_y_scroll()
                    .pr(px(4.))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(5.))
                            .child(section_label(self, "NAME"))
                            .child(name_box),
                    )
                    .child(icon_section)
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(5.))
                            .child(section_label(self, "GLYPH · FALLBACK WHEN NO ICON"))
                            .child(glyph_row),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(5.))
                            .child(section_label(self, "COLOUR"))
                            .child(tone_row),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(5.))
                            .child(section_label(self, "GROUP"))
                            .child(group_row),
                    )
                    .child(settled_toggle)
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(6.))
                            .pt(px(6.))
                            .border_t_1()
                            .border_color(a(pal.line, 0.7))
                            .child(self.mono(
                                format!("EXISTING CUSTOM STATUSES · {}", self.custom_statuses.len()),
                                label_size,
                                label_color,
                            ))
                            .child(list),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(self.mono(
                        "REMOVING A STATUS MOVES ITS TASKS TO TO-DO",
                        if brass { 6.2 } else { 7.2 },
                        c(pal.text_3),
                    ))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .child(
                                div()
                                    .px(px(12.))
                                    .py(px(6.))
                                    .rounded(px(if brass { 1. } else { 999. }))
                                    .border_1()
                                    .border_color(a(pal.line, 0.95))
                                    .cursor_pointer()
                                    .hover(move |s| s.bg(a(pal.text, 0.05)))
                                    .child(self.mono("CANCEL", if brass { 7. } else { 8. }, c(pal.text_2)))
                                    .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                                        this.close_status_form(cx)
                                    })),
                            )
                            .child(
                                div()
                                    .px(px(14.))
                                    .py(px(7.))
                                    .rounded(px(if brass { 1. } else { 999. }))
                                    .bg(c(pal.accent))
                                    .cursor_pointer()
                                    .hover(move |s| s.bg(c(pal.accent_2)))
                                    .child(self.mono(
                                        if editing {
                                            "SAVE STATUS"
                                        } else {
                                            "ADD STATUS & COLUMN"
                                        },
                                        if brass { 7. } else { 8. },
                                        c(pal.on_accent),
                                    ))
                                    .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                                        this.save_custom_status(cx)
                                    })),
                            ),
                    ),
            );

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
                a(0x2A1F1A, 0.28)
            })
            .on_key_down(cx.listener(|this, ev: &KeyDownEvent, _, cx| {
                if ev.keystroke.key == "escape" {
                    this.close_status_form(cx);
                }
            }))
            .child(card)
            .into_any_element()
    }
}
