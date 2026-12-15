//! Categories: reusable, coloured labels with a glyph, shared by tasks and habits.

use crate::icons;
use crate::model::Category;
use crate::state::*;
use crate::theme::{a, c, category_color, CATEGORY_COLORS};
use gpui_kit::prelude::*;
use gpui_kit::*;

impl Lattice {
    /// A small read-only category pill used on task rows, habit cards and the page.
    pub(crate) fn category_badge(&self, category: &Category) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        let tone = c(category_color(&category.color, brass));
        div()
            .flex()
            .items_center()
            .gap(px(4.))
            .px(px(6.))
            .py(px(2.))
            .rounded(px(if brass { 0. } else { 999. }))
            .bg(tone.opacity(if brass { 0.12 } else { 0.12 }))
            .child(icons::icon(&category.icon, 9.0, tone))
            .child(self.mono(
                category.name.to_uppercase(),
                if brass { 6.2 } else { 7.2 },
                tone,
            ))
            .into_any_element()
    }

    pub(crate) fn view_categories(
        &mut self,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        let categories = self.categories.clone();
        let total = categories.len();
        let used_tasks = self
            .tasks
            .iter()
            .filter(|task| task.category_id.is_some())
            .count();
        let used_habits = self
            .habits
            .iter()
            .filter(|habit| habit.category_id.is_some())
            .count();

        let mut col = div().flex().flex_col().gap(px(if brass { 16. } else { 18. }));
        col = col.child(self.section_title(
            "categories",
            "Everything in its place.",
            format!("{total} categories · {used_tasks} tasks · {used_habits} habits"),
        ));

        if categories.is_empty() {
            col = col.child(
                self.panel()
                    .p(px(24.))
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(6.))
                    .child(icons::icon("shapes", 24.0, c(pal.text_3)))
                    .child(self.t("No categories yet.", 14.0, c(pal.text_2)))
                    .child(self.mono(
                        "CREATE ONE TO GROUP TASKS AND HABITS YOUR WAY",
                        if brass { 7. } else { 8. },
                        c(pal.text_3),
                    )),
            );
        } else {
            let mut grid = div().flex().flex_col().gap(px(if brass { 10. } else { 12. }));
            for pair in categories.chunks(3) {
                let mut row = div().flex().items_stretch().gap(px(if brass { 10. } else { 12. }));
                for category in pair {
                    let tasks = self
                        .tasks
                        .iter()
                        .filter(|task| task.category_id == Some(category.id))
                        .count();
                    let habits = self
                        .habits
                        .iter()
                        .filter(|habit| habit.category_id == Some(category.id))
                        .count();
                    row = row.child(self.category_card(category, tasks, habits, cx));
                }
                for _ in pair.len()..3 {
                    row = row.child(div().flex_1());
                }
                grid = grid.child(row);
            }
            col = col.child(grid);
        }

        // Add category tile
        col = col.child(
            div()
                .flex()
                .items_center()
                .gap(px(9.))
                .px(px(14.))
                .py(px(11.))
                .rounded(px(if brass { 1. } else { 12. }))
                .border_1()
                .border_color(a(pal.line, 0.95))
                .cursor_pointer()
                .hover(move |s| s.bg(a(pal.accent, 0.06)).border_color(a(pal.accent, 0.6)))
                .child(icons::icon("plus", 12.0, c(pal.accent)))
                .child(
                    self.t("New category", if brass { 11. } else { 12. }, c(pal.text))
                        .font_weight(FontWeight::MEDIUM),
                )
                .child(div().flex_1())
                .child(self.mono(
                    "NAME · ICON · COLOUR",
                    if brass { 6.5 } else { 7.5 },
                    c(pal.text_3),
                ))
                .on_mouse_down(MouseButton::Left, cx.listener(|this, _, window, cx| {
                    this.open_category_form(None, window, cx)
                })),
        );

        col.into_any_element()
    }

    fn category_card(
        &mut self,
        category: &Category,
        tasks: usize,
        habits: usize,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        let tone = c(category_color(&category.color, brass));
        let cat_edit = category.clone();
        let cat_del = category.clone();

        self.card()
            .flex_1()
            .min_w(px(0.))
            .p(px(if brass { 14. } else { 15. }))
            .flex()
            .flex_col()
            .gap(px(12.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(11.))
                    .child(
                        div()
                            .flex()
                            .flex_shrink_0()
                            .items_center()
                            .justify_center()
                            .w(px(40.))
                            .h(px(40.))
                            .rounded(px(if brass { 1. } else { 11. }))
                            .bg(tone.opacity(if brass { 0.13 } else { 0.14 }))
                            .border_1()
                            .border_color(tone.opacity(0.34))
                            .child(icons::icon(&category.icon, 19.0, tone)),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_w(px(0.))
                            .gap(px(3.))
                            .child(
                                self.t(category.name.clone(), if brass { 14. } else { 13.5 }, c(pal.text))
                                    .font_family(if brass { self.serif() } else { self.sans() })
                                    .font_weight(if brass {
                                        FontWeight::NORMAL
                                    } else {
                                        FontWeight::SEMIBOLD
                                    })
                                    .text_ellipsis(),
                            )
                            .child(self.mono(
                                category.color.to_uppercase(),
                                if brass { 6.2 } else { 7.2 },
                                tone,
                            )),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(8.))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(9.))
                            .child(self.mono(
                                format!("{tasks} TASK{}", if tasks == 1 { "" } else { "S" }),
                                if brass { 6.5 } else { 7.5 },
                                c(pal.text_3),
                            ))
                            .child(self.mono(
                                format!("{habits} HABIT{}", if habits == 1 { "" } else { "S" }),
                                if brass { 6.5 } else { 7.5 },
                                c(pal.text_3),
                            )),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(4.))
                            .child(
                                div()
                                    .id(format!("cat-edit-{}", category.id))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .w(px(24.))
                                    .h(px(24.))
                                    .rounded(px(if brass { 0. } else { 7. }))
                                    .cursor_pointer()
                                    .hover(move |s| s.bg(a(pal.accent, 0.10)))
                                    .child(icons::icon("pencil", 11.0, c(pal.text_2)))
                                    .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, window, cx| {
                                        cx.stop_propagation();
                                        this.open_category_form(Some(cat_edit.clone()), window, cx)
                                    })),
                            )
                            .child(
                                div()
                                    .id(format!("cat-del-{}", category.id))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .w(px(24.))
                                    .h(px(24.))
                                    .rounded(px(if brass { 0. } else { 7. }))
                                    .cursor_pointer()
                                    .hover(move |s| s.bg(a(pal.plum, 0.12)))
                                    .child(icons::icon("trash", 11.0, c(pal.text_3)))
                                    .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, window, cx| {
                                        cx.stop_propagation();
                                        this.open_category_form(Some(cat_del.clone()), window, cx);
                                        this.ask_delete_category(cx);
                                    })),
                            ),
                    ),
            )
            .into_any_element()
    }

    pub(crate) fn category_modal(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        let Some(form) = self.category_form.clone() else {
            return div().into_any_element();
        };
        let tone = c(category_color(&form.color, brass));
        let preview_name = if form.name.trim().is_empty() {
            "Category".to_string()
        } else {
            form.name.clone()
        };
        let editing = form.id.is_some();

        let header = div()
            .flex()
            .items_center()
            .justify_between()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_center()
                            .w(px(36.))
                            .h(px(36.))
                            .rounded(px(if brass { 1. } else { 10. }))
                            .bg(tone.opacity(if brass { 0.14 } else { 0.15 }))
                            .border_1()
                            .border_color(tone.opacity(0.4))
                            .child(icons::icon(&form.icon, 18.0, tone)),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .child(self.t(
                                if editing { "Edit category" } else { "New category" },
                                if brass { 18. } else { 17. },
                                c(pal.text),
                            ))
                            .child(self.mono(
                                if editing {
                                    format!("CATEGORY · #{}", form.id.unwrap_or(0))
                                } else {
                                    "NAME · ICON · COLOUR".to_string()
                                },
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
                        this.close_category_form(cx)
                    })),
            );

        let mut card = div()
            .flex()
            .flex_col()
            .gap(px(12.))
            .w(px(580.))
            .max_h(px(780.))
            .p(px(if brass { 22. } else { 24. }))
            .rounded(px(if brass { 2. } else { 20. }))
            .border_1()
            .border_color(c(pal.line_2))
            .bg(c(pal.surface))
            .shadow(vec![crate::app::bs(px(0.), px(24.), px(60.), px(-26.), a(pal.shadow, 0.45))])
            .child(header);

        if form.delete_confirm {
            let Some(id) = form.id else {
                return div().into_any_element();
            };
            let body = div()
                .flex()
                .flex_col()
                .gap(px(10.))
                .p(px(if brass { 14. } else { 16. }))
                .rounded(px(if brass { 1. } else { 12. }))
                .border_1()
                .border_color(a(pal.plum, 0.45))
                .bg(a(pal.plum, 0.07))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .child(icons::icon("alert", 15.0, c(pal.plum)))
                        .child(
                            self.t(
                                format!("Delete “{}”?", form.name),
                                if brass { 15. } else { 14. },
                                c(pal.text),
                            )
                            .font_weight(FontWeight::MEDIUM),
                        ),
                )
                .child(self.t(
                    "Tasks and habits in this category are kept exactly as they are — they simply become uncategorised. This cannot be undone.",
                    11.0,
                    c(pal.text_2),
                ));
            let footer = div()
                .flex()
                .items_center()
                .justify_end()
                .gap(px(8.))
                .pt(px(12.))
                .border_t_1()
                .border_color(a(pal.line, 0.8))
                .child(self.profile_action("CANCEL", false, {
                    move |this: &mut Self, cx: &mut Context<Self>| this.cancel_delete_category(cx)
                }, cx))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_center()
                        .h(px(28.))
                        .px(px(12.))
                        .rounded(px(if brass { 0. } else { 999. }))
                        .bg(c(pal.plum))
                        .cursor_pointer()
                        .hover(move |s| s.opacity(0.9))
                        .child(self.mono(
                            "DELETE CATEGORY",
                            if brass { 6.5 } else { 7.5 },
                            c(0xFFFFFF),
                        ))
                        .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                            this.delete_category_now(id, cx)
                        })),
                );
            card = card.child(body).child(footer);
        } else {
            let mut body = div()
                .flex()
                .flex_col()
                .gap(px(13.))
                .id("category-editor-scroll")
                .max_h(px(560.))
                .overflow_y_scroll()
                .pr(px(4.));

            // Name
            let focused = self.category_name_focus.is_focused(window);
            let empty = form.name.is_empty();
            let caret = || div().w(px(1.3)).h(px(15.)).bg(c(pal.accent));
            let name_field = div()
                .id("category-name-field")
                .flex()
                .items_center()
                .h(px(40.))
                .px(px(if brass { 12. } else { 13. }))
                .rounded(px(if brass { 1. } else { 10. }))
                .border_1()
                .border_color(if focused { c(pal.accent) } else { c(pal.line_2) })
                .bg(if brass {
                    a(0xFFFFFF, 0.015)
                } else {
                    c(pal.bg_soft)
                })
                .cursor_text()
                .track_focus(&self.category_name_focus)
                .child(
                    div()
                        .flex()
                        .items_center()
                        .flex_1()
                        .min_w(px(0.))
                        .text_size(px(if brass { 13. } else { 14. }))
                        .text_color(if empty { c(pal.text_3) } else { c(pal.text) })
                        .child(if empty && focused {
                            caret().into_any_element()
                        } else {
                            div().into_any_element()
                        })
                        .child(if empty {
                            "e.g. Deep work".to_string()
                        } else {
                            form.name.clone()
                        })
                        .child(if !empty && focused {
                            caret().ml(px(1.)).into_any_element()
                        } else {
                            div().into_any_element()
                        }),
                )
                .on_mouse_down(MouseButton::Left, cx.listener(|this, _, window, cx| {
                    this.category_name_focus.focus(window, cx);
                    cx.notify();
                }))
                .on_key_down(cx.listener(|this, ev: &KeyDownEvent, _, cx| {
                    this.category_name_key(ev, cx)
                }));
            body = body.child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(5.))
                    .child(self.mono(
                        "NAME",
                        if brass { 6.5 } else { 7.5 },
                        c(pal.text_3),
                    ))
                    .child(name_field),
            );

            // Icon picker: search by name, meaning, group, synonyms or fuzzy spelling.
            let hits = icons::search_icons(&form.icon_search, &form.icon_group);
            let hit_count = hits.len();
            let total_icons = icons::CATEGORY_ICONS.len();
            let search_focused = self.category_icon_focus.is_focused(window);
            let search_empty = form.icon_search.is_empty();
            let search_active = !form.icon_search.trim().is_empty() || !form.icon_group.is_empty();
            let status_text = if search_active {
                format!("{hit_count} OF {total_icons} GLYPHS · ENTER PICKS FIRST")
            } else {
                format!("{total_icons} GLYPHS · SEARCH BY NAME, MEANING OR GROUP")
            };

            let search_caret = || div().w(px(1.2)).h(px(12.)).bg(c(pal.accent));
            let mut search_field = div()
                .id("category-icon-search")
                .flex()
                .items_center()
                .gap(px(7.))
                .h(px(34.))
                .px(px(if brass { 9. } else { 10. }))
                .rounded(px(if brass { 0. } else { 9. }))
                .border_1()
                .border_color(if search_focused {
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
                .track_focus(&self.category_icon_focus)
                .child(icons::icon(
                    "search",
                    11.0,
                    if search_focused {
                        c(pal.accent)
                    } else {
                        c(pal.text_3)
                    },
                ))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .flex_1()
                        .min_w(px(0.))
                        .text_size(px(if brass { 10.5 } else { 11.5 }))
                        .text_color(if search_empty {
                            c(pal.text_3)
                        } else {
                            c(pal.text)
                        })
                        .child(if search_empty && search_focused {
                            search_caret().into_any_element()
                        } else {
                            div().into_any_element()
                        })
                        .child(if search_empty {
                            "Search icons — try “fitness”, “money”, “sleep”, “grduation”…".to_string()
                        } else {
                            form.icon_search.clone()
                        })
                        .child(if !search_empty && search_focused {
                            search_caret().ml(px(1.)).into_any_element()
                        } else {
                            div().into_any_element()
                        }),
                );
            if !search_empty {
                search_field = search_field.child(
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
                            this.clear_category_icon_search(cx);
                            this.category_icon_focus.focus(window, cx);
                        })),
                );
            }
            search_field = search_field
                .on_mouse_down(MouseButton::Left, cx.listener(|this, _, window, cx| {
                    this.category_icon_focus.focus(window, cx);
                    cx.notify();
                }))
                .on_key_down(cx.listener(|this, ev: &KeyDownEvent, _, cx| {
                    this.category_icon_key(ev, cx)
                }));

            // Group / family chips
            let mut group_row = div().flex().flex_wrap().items_center().gap(px(4.));
            let mut chip_specs: Vec<(String, String)> =
                vec![(String::new(), "All".to_string())];
            for (key, label) in icons::ICON_GROUPS.iter().copied() {
                chip_specs.push((key.to_string(), label.to_string()));
            }
            for (key, label) in chip_specs {
                let active = form.icon_group == key;
                let key_owned = key.clone();
                group_row = group_row.child(
                    div()
                        .flex()
                        .items_center()
                        .justify_center()
                        .h(px(22.))
                        .px(px(8.))
                        .rounded(px(if brass { 0. } else { 999. }))
                        .border_1()
                        .border_color(if active { tone } else { a(pal.line, 0.75) })
                        .bg(if active {
                            tone.opacity(if brass { 0.16 } else { 0.16 })
                        } else {
                            a(0x000000, 0.0)
                        })
                        .cursor_pointer()
                        .hover(move |s| s.border_color(tone))
                        .child(self.mono(
                            label.to_uppercase(),
                            if brass { 6. } else { 6.8 },
                            if active { tone } else { c(pal.text_2) },
                        ))
                        .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                            this.set_category_icon_group(&key_owned, cx)
                        })),
                );
            }

            let mut icon_grid = div().flex().flex_wrap().gap(px(5.));
            if hits.is_empty() {
                icon_grid = icon_grid.child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(4.))
                        .py(px(8.))
                        .child(self.t(
                            "No icons match that search.",
                            if brass { 11. } else { 11.5 },
                            c(pal.text_2),
                        ))
                        .child(self.mono(
                            "TRY A SYNONYM, ANOTHER GROUP CHIP OR FEWER LETTERS — FUZZY SPELLING IS FINE",
                            if brass { 6. } else { 7. },
                            c(pal.text_3),
                        )),
                );
            }
            for (index, name) in hits.iter().enumerate() {
                let active = form.icon.as_str() == *name;
                let name_owned = name.to_string();
                icon_grid = icon_grid.child(
                    div()
                        .id(("category-icon", index))
                        .flex()
                        .items_center()
                        .justify_center()
                        .w(px(36.))
                        .h(px(32.))
                        .rounded(px(if brass { 0. } else { 8. }))
                        .border_1()
                        .border_color(if active {
                            tone
                        } else {
                            a(pal.line, 0.7)
                        })
                        .bg(if active {
                            tone.opacity(if brass { 0.16 } else { 0.15 })
                        } else if brass {
                            a(0xFFFFFF, 0.015)
                        } else {
                            c(pal.bg_soft)
                        })
                        .cursor_pointer()
                        .hover(move |s| s.border_color(tone))
                        .child(icons::icon(
                            name,
                            15.0,
                            if active { tone } else { c(pal.text_2) },
                        ))
                        .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                            this.set_category_form_icon(&name_owned, cx)
                        })),
                );
            }
            body = body.child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(6.))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(self.mono(
                                "ICON",
                                if brass { 6.5 } else { 7.5 },
                                c(pal.text_3),
                            ))
                            .child(self.mono(
                                status_text,
                                if brass { 5.8 } else { 6.8 },
                                c(pal.text_3),
                            )),
                    )
                    .child(search_field)
                    .child(group_row)
                    .child(
                        div()
                            .id("category-icon-scroll")
                            .max_h(px(126.))
                            .overflow_y_scroll()
                            .pr(px(4.))
                            .child(icon_grid),
                    ),
            );

            // Colour picker
            let active_label = CATEGORY_COLORS
                .iter()
                .find(|(key, _)| *key == form.color)
                .map(|(_, label)| *label)
                .unwrap_or("Clay");
            let mut swatches = div().flex().items_center().flex_wrap().gap(px(8.));
            for (key, label) in CATEGORY_COLORS {
                let active = form.color == key;
                let swatch = c(category_color(key, brass));
                let key_owned = key.to_string();
                swatches = swatches.child(
                    div()
                        .relative()
                        .flex()
                        .items_center()
                        .justify_center()
                        .w(px(30.))
                        .h(px(30.))
                        .rounded(px(if brass { 1. } else { 999. }))
                        .border_1()
                        .border_color(if active {
                            c(pal.text)
                        } else {
                            a(0x000000, 0.0)
                        })
                        .cursor_pointer()
                        .child(
                            div()
                                .w(px(20.))
                                .h(px(20.))
                                .rounded(px(if brass { 0. } else { 999. }))
                                .bg(swatch),
                        )
                        .child(
                            div()
                                .absolute()
                                .bottom(px(-15.))
                                .left(px(-8.))
                                .right(px(-8.))
                                .flex()
                                .justify_center()
                                .when(active, |d| {
                                    d.child(self.mono(
                                        label.to_uppercase(),
                                        if brass { 5.5 } else { 6.2 },
                                        c(pal.text_2),
                                    ))
                                }),
                        )
                        .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                            this.set_category_form_color(&key_owned, cx)
                        })),
                );
            }
            body = body.child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(6.))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(self.mono(
                                "COLOUR",
                                if brass { 6.5 } else { 7.5 },
                                c(pal.text_3),
                            ))
                            .child(self.mono(
                                active_label.to_uppercase(),
                                if brass { 6.5 } else { 7.5 },
                                tone,
                            )),
                    )
                    .child(swatches.mb(px(15.))),
            );

            // Live preview
            let preview = div()
                .flex()
                .items_center()
                .gap(px(8.))
                .px(px(12.))
                .py(px(10.))
                .rounded(px(if brass { 1. } else { 11. }))
                .border_1()
                .border_color(a(pal.line, 0.8))
                .bg(if brass {
                    a(0xFFFFFF, 0.015)
                } else {
                    c(pal.bg_soft)
                })
                .child(self.mono(
                    "PREVIEW",
                    if brass { 6.2 } else { 7.2 },
                    c(pal.text_3),
                ))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .px(px(9.))
                        .py(px(4.))
                        .rounded(px(if brass { 0. } else { 999. }))
                        .bg(tone.opacity(if brass { 0.14 } else { 0.14 }))
                        .child(icons::icon(&form.icon, 12.0, tone))
                        .child(
                            self.t(preview_name, if brass { 10. } else { 11. }, tone)
                                .font_weight(FontWeight::MEDIUM),
                        ),
                );
            body = body.child(preview);

            let mut footer = div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(8.))
                .pt(px(12.))
                .border_t_1()
                .border_color(a(pal.line, 0.8));
            let left = if editing {
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(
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
                                "DELETE",
                                if brass { 6.5 } else { 7.5 },
                                c(pal.plum),
                            ))
                            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                                this.ask_delete_category(cx)
                            })),
                    )
                    .child(self.mono(
                        "TASKS & HABITS KEEP THEIR PLACE",
                        if brass { 6.2 } else { 7.2 },
                        c(pal.text_3),
                    ))
                    .into_any_element()
            } else {
                div()
                    .child(self.mono(
                        "SHARED BY TASKS AND HABITS",
                        if brass { 6.5 } else { 7.5 },
                        c(pal.text_3),
                    ))
                    .into_any_element()
            };
            footer = footer
                .child(left)
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .child(self.profile_action("CANCEL", false, {
                            move |this: &mut Self, cx: &mut Context<Self>| {
                                this.close_category_form(cx)
                            }
                        }, cx))
                        .child(self.profile_action(
                            if editing { "SAVE CATEGORY" } else { "CREATE CATEGORY" },
                            true,
                            move |this: &mut Self, cx: &mut Context<Self>| this.save_category_form(cx),
                            cx,
                        )),
                );
            card = card.child(body).child(footer);
        }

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
}
