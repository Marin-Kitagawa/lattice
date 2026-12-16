//! Tasks: the whole lattice, with filters and the 22-mark dictionary.

use gpui_kit::prelude::*;
use crate::icons;
use crate::model::TaskPriority;
use crate::state::*;
use crate::text_input::{TextCallbacks, TextField};
use crate::theme::{a, c, tone_color};
use gpui_kit::*;

impl Lattice {
    pub(crate) fn view_tasks(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        let (total, open, settled) = self.facet_counts();

        let title = if brass {
            "The whole lattice."
        } else {
            "Every task, tenderly kept."
        };

        let mut head = div()
            .flex()
            .items_end()
            .justify_between()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(5.))
                    .child(self.mono(
                        "Tasks · nesting without end",
                        if brass { 7.5 } else { 9.0 },
                        c(pal.text_3),
                    ))
                    .child(
                        self.t(title, if brass { 34. } else { 30. }, c(pal.text))
                            .font_family(if brass { self.serif() } else { self.sans() })
                            .font_weight(if brass {
                                FontWeight::LIGHT
                            } else {
                                FontWeight::BOLD
                            })
                            .line_height(px(if brass { 38. } else { 34. })),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(if brass { 14. } else { 16. }))
                    .pb(px(4.))
                    .child(self.mono(
                        format!("{open} OPEN"),
                        if brass { 8. } else { 9. },
                        c(pal.accent),
                    ))
                    .child(self.mono(
                        format!("{settled} SETTLED"),
                        if brass { 8. } else { 9. },
                        c(pal.olive),
                    ))
                    .child(self.mono(
                        format!("{} TOTAL", total),
                        if brass { 8. } else { 9. },
                        c(pal.text_3),
                    )),
            );

        if !brass {
            head = head.child(div());
        }

        // filter bar
        let mut filters = div().flex().items_center().gap(px(6.));
        for filter in [TaskFilter::All, TaskFilter::Open, TaskFilter::Settled] {
            let active = self.filter == filter;
            let label = match filter {
                TaskFilter::All => format!("All {}", total),
                TaskFilter::Open => format!("Open {open}"),
                TaskFilter::Settled => format!("Settled {settled}"),
            };
            let mut chip = div()
                .px(px(if brass { 10. } else { 12. }))
                .py(px(if brass { 5. } else { 6. }))
                .rounded(px(if brass { 0. } else { 999. }))
                .border_1()
                .border_color(if active {
                    if brass {
                        c(pal.accent)
                    } else {
                        c(pal.text)
                    }
                } else {
                    c(pal.line)
                })
                .bg(if active {
                    if brass {
                        a(pal.accent, 0.08)
                    } else {
                        c(pal.text)
                    }
                } else if brass {
                    a(0x000000, 0.0)
                } else {
                    a(pal.surface, 0.7)
                })
                .text_size(px(if brass { 9. } else { 10.5 }))
                .font_family(if brass { self.mono_font() } else { self.sans() })
                .text_color(if active {
                    if brass {
                        c(pal.accent_2)
                    } else {
                        c(pal.bg)
                    }
                } else {
                    c(pal.text_2)
                })
                .child(label)
                .cursor_pointer();
            if !active {
                chip = chip.hover(move |s| s.border_color(c(pal.line_2)));
            }
            filters = filters.child(chip.on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                this.filter = filter;
                cx.notify();
            })));
        }

        if let Some(project) = self
            .project_filter
            .and_then(|id| self.projects.iter().find(|p| p.id == id).cloned())
        {
            let tone = tone_color(&pal, &project.tone);
            filters = filters.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .px(px(9.))
                    .py(px(5.))
                    .rounded(px(if brass { 0. } else { 999. }))
                    .bg(tone)
                    .child(self.mono(
                        project.name.to_uppercase(),
                        if brass { 7. } else { 8. },
                        c(pal.bg),
                    ))
                    .child(
                        div()
                            .cursor_pointer()
                            .child(icons::icon("x", 9.0, c(pal.bg)))
                            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                                this.filter_project(None, cx);
                            })),
                    ),
            );
        }

        // facets: priorities on one line, every tag in play on the next
        let mut prio_row = div()
            .flex()
            .items_center()
            .gap(px(if brass { 5. } else { 6. }))
            .child(
                self.mono(
                    "PRIORITY".to_string(),
                    if brass { 7.0 } else { 8.0 },
                    c(pal.text_3),
                )
                .w(px(58.))
                .flex_shrink_0(),
            );
        for priority in TaskPriority::ALL {
            let active = self.priority_filter == Some(priority);
            let tone = priority_color(&pal, priority);
            let label = if priority == TaskPriority::Unset {
                "P5".to_string()
            } else {
                format!("{} {}", priority.code(), priority.label())
            };
            prio_row = prio_row.child(self.facet_chip(label, active, tone).on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, _, _, cx| {
                    let next = if this.priority_filter == Some(priority) {
                        None
                    } else {
                        Some(priority)
                    };
                    this.set_priority_filter(next, cx);
                }),
            ));
        }

        let tags = self.tag_counts();
        let has_tags = !tags.is_empty();
        let tag_total = tags.len();
        // Selected tags bubble to the front so they stay visible when the list is long.
        let mut ordered = tags;
        ordered.sort_by_key(|(tag, _)| !self.tag_filter.contains(tag));

        let mut tag_row = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(if brass { 5. } else { 6. }));
        if has_tags {
            tag_row = tag_row.child(
                self.mono(
                    format!("TAGS {tag_total}"),
                    if brass { 7.0 } else { 8.0 },
                    c(pal.text_3),
                )
                .w(px(58.))
                .flex_shrink_0(),
            );
        }
        for (tag, count) in ordered {
            let active = self.tag_filter.contains(&tag);
            let label = format!("#{tag} {count}");
            tag_row = tag_row.child(self.facet_chip(label, active, c(pal.blue)).on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, _, _, cx| this.toggle_tag(&tag, cx)),
            ));
        }
        if !self.tag_filter.is_empty() {
            tag_row = tag_row.child(
                self.facet_chip("clear tags ×".to_string(), false, c(pal.text_3))
                    .cursor_pointer()
                    .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                        this.tag_filter.clear();
                        cx.notify();
                    })),
            );
        }

        let mut facets = div()
            .flex()
            .flex_col()
            .gap(px(if brass { 5. } else { 6. }))
            .child(prio_row);
        if has_tags {
            facets = facets.child(tag_row);
        }

        // tree
        let tree = self.task_tree(window, cx);

        // project time strip, only while a project is settled on
        let mut tracker = div().flex().flex_col().gap(px(6.));
        if let Some(pid) = self.project_filter {
            if let Some(project) = self.projects.iter().find(|p| p.id == pid).cloned() {
                let tone = crate::theme::tone_color(&pal, &project.tone);
                let total = self.time_for_project(pid);
                let running = self
                    .running_entry()
                    .map(|e| e.project_id == Some(pid) && e.task_id.is_none())
                    .unwrap_or(false);
                let log = div()
                    .flex()
                    .items_center()
                    .gap(px(5.))
                    .px(px(8.))
                    .py(px(4.))
                    .rounded(px(if brass { 0. } else { 999. }))
                    .border_1()
                    .border_color(a(pal.line, 0.9))
                    .cursor_pointer()
                    .hover(move |s| s.bg(a(pal.teal, 0.08)))
                    .child(icons::icon("clock", 10.0, c(pal.text_3)))
                    .child(self.mono(
                        "LOG TIME",
                        if brass { 7. } else { 8. },
                        c(pal.text_2),
                    ))
                    .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, window, cx| {
                        this.open_time(None, Some(pid), window, cx)
                    }));
                tracker = tracker.child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(10.))
                        .px(px(if brass { 12. } else { 14. }))
                        .py(px(if brass { 8. } else { 9. }))
                        .rounded(px(if brass { 1. } else { 14. }))
                        .border_1()
                        .border_color(c(pal.line))
                        .bg(if brass {
                            a(0xFFFFFF, 0.015)
                        } else {
                            c(pal.surface)
                        })
                        .child(
                            div()
                                .w(px(6.))
                                .h(px(6.))
                                .rounded(px(3.))
                                .bg(tone),
                        )
                        .child(self.mono(
                            format!("PROJECT · {}", project.name.to_uppercase()),
                            if brass { 7. } else { 8. },
                            c(pal.text_3),
                        ))
                        .child(self.t(
                            fmt_duration(total),
                            if brass { 11.5 } else { 12. },
                            c(pal.text),
                        ))
                        .child(self.timer_button(None, Some(pid), cx))
                        .child(log)
                        .child(div().flex_1())
                        .child(self.mono(
                            if running { "TRACKING" } else { "TRACK ON THIS PROJECT" },
                            if brass { 6.5 } else { 7.5 },
                            if running { c(pal.accent) } else { c(pal.text_3) },
                        )),
                );
                if let Some(target) = self.time_edit {
                    if target.project == Some(pid) && target.task.is_none() {
                        tracker = tracker.child(self.time_drawer(target, window, cx));
                    }
                }
            }
        }

        let select_toggle = div()
            .flex()
            .items_center()
            .gap(px(5.))
            .px(px(9.))
            .py(px(5.))
            .rounded(px(if brass { 0. } else { 999. }))
            .border_1()
            .border_color(if self.bulk_mode {
                c(pal.accent)
            } else {
                c(pal.line)
            })
            .bg(if self.bulk_mode {
                a(pal.accent, 0.10)
            } else {
                a(0x000000, 0.0)
            })
            .cursor_pointer()
            .hover(move |s| s.bg(a(pal.accent, 0.08)))
            .child(icons::icon("check", 9.0, c(pal.accent)))
            .child(self.mono(
                if self.bulk_mode { "DONE SELECTING" } else { "SELECT" },
                if brass { 6.6 } else { 7.4 },
                if self.bulk_mode {
                    c(pal.accent)
                } else {
                    c(pal.text_2)
                },
            ))
            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                this.toggle_bulk_mode(cx)
            }));

        let mut saved_strip = div()
            .flex()
            .items_center()
            .flex_wrap()
            .gap(px(6.))
            .pt(px(8.));
        saved_strip = saved_strip.child(self.mono(
            "SMART LISTS",
            if brass { 6.4 } else { 7.2 },
            c(pal.text_3),
        ));
        for view in self.saved_views.clone() {
            let view_id = view.id;
            saved_strip = saved_strip.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(4.))
                    .h(px(23.))
                    .px(px(8.))
                    .rounded(px(if brass { 0. } else { 999. }))
                    .border_1()
                    .border_color(a(pal.line_2, 0.9))
                    .cursor_pointer()
                    .hover(move |s| s.bg(a(pal.accent, 0.08)).border_color(c(pal.accent)))
                    .child(icons::icon("layers", 8.5, c(pal.accent)))
                    .child(self.mono(
                        view.name.to_uppercase(),
                        if brass { 6.2 } else { 7.0 },
                        c(pal.text_2),
                    ))
                    .child(
                        div()
                            .cursor_pointer()
                            .p(px(1.))
                            .child(icons::icon("x", 7.0, c(pal.text_3)))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |this, _, _, cx| {
                                    cx.stop_propagation();
                                    this.delete_saved_view(view_id, cx)
                                }),
                            ),
                    )
                    .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                        this.apply_saved_view(view_id, cx)
                    })),
            );
        }
        if let Some(form) = self.saved_view_form.clone() {
            let focused = self.saved_view_focus.is_focused(window);
            let input = TextField::new(
                "tasks.saved_view",
                form,
                "Name this smart list",
                self.saved_view_focus.clone(),
                focused,
                self.sans(),
                10.5,
                c(pal.text),
                c(pal.text_3),
                c(pal.accent),
                a(pal.accent, 0.22),
            );
            let field = self.text_input(
                input,
                TextCallbacks::change(|this, text| {
                    this.saved_view_form = Some(text);
                })
                .on_enter(|this, _, cx| this.submit_saved_view(cx))
                .on_escape(|this, _, cx| this.cancel_saved_view(cx)),
                cx,
            );
            saved_strip = saved_strip.child(
                div()
                    .flex()
                    .items_center()
                    .w(px(230.))
                    .px(px(8.))
                    .py(px(3.))
                    .rounded(px(if brass { 0. } else { 7. }))
                    .border_1()
                    .border_color(if focused { c(pal.accent) } else { c(pal.line_2) })
                    .bg(if brass { a(0xFFFFFF, 0.02) } else { c(pal.bg_soft) })
                    .child(field),
            );
        } else {
            saved_strip = saved_strip.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(4.))
                    .h(px(23.))
                    .px(px(8.))
                    .rounded(px(if brass { 0. } else { 999. }))
                    .border_1()
                    .border_color(c(pal.line_2))
                    .cursor_pointer()
                    .hover(move |s| s.bg(a(pal.accent, 0.08)).border_color(c(pal.accent)))
                    .child(icons::icon("plus", 8.0, c(pal.accent)))
                    .child(self.mono(
                        if self.saved_views.is_empty() {
                            "SAVE THIS VIEW AS A SMART LIST"
                        } else {
                            "SAVE VIEW"
                        },
                        if brass { 6.2 } else { 7.0 },
                        c(pal.accent),
                    ))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, _, window, cx| {
                            this.open_saved_view_form(window, cx)
                        }),
                    ),
            );
        }

        let mut list_card = self
            .panel()
            .p(px(if brass { 18. } else { 20. }))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .pb(px(if brass { 10. } else { 12. }))
                    .child(filters)
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .child(select_toggle)
                            .child(self.mono(
                                format!("{} visible", self.tree_rows().len()),
                                if brass { 8. } else { 9. },
                                c(pal.text_3),
                            )),
                    ),
            )
            .child(
                div()
                    .pt(px(if brass { 9. } else { 11. }))
                    .pb(px(if brass { 8. } else { 10. }))
                    .border_t_1()
                    .border_color(a(pal.line, 0.7))
                    .child(facets),
            )
            .child(
                div()
                    .pb(px(6.))
                    .border_t_1()
                    .border_color(a(pal.line, 0.7))
                    .child(saved_strip),
            );
        if self.bulk_mode {
            let mut bulk_bar = div()
                .flex()
                .items_center()
                .flex_wrap()
                .gap(px(6.))
                .px(px(10.))
                .py(px(8.))
                .border_t_1()
                .border_color(a(pal.line, 0.7))
                .child(self.mono(
                    format!("{} SELECTED", self.bulk_selected.len()),
                    if brass { 7.0 } else { 7.8 },
                    c(pal.accent),
                ));
            for (label, action) in [
                ("COMPLETE", BulkAction::Done),
                ("REOPEN", BulkAction::Reopen),
                ("SNOOZE 1D", BulkAction::Snooze),
                ("HIGH PRIORITY", BulkAction::High),
            ] {
                bulk_bar = bulk_bar.child(
                    div()
                        .flex()
                        .items_center()
                        .h(px(23.))
                        .px(px(9.))
                        .rounded(px(if brass { 0. } else { 999. }))
                        .border_1()
                        .border_color(c(pal.line_2))
                        .cursor_pointer()
                        .hover(move |s| s.bg(a(pal.accent, 0.1)).border_color(c(pal.accent)))
                        .child(self.mono(
                            label,
                            if brass { 6.2 } else { 7.0 },
                            c(pal.text_2),
                        ))
                        .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                            this.bulk_apply(action, cx)
                        })),
                );
            }
            if self.bulk_undo.is_some() {
                bulk_bar = bulk_bar.child(
                    div()
                        .flex()
                        .items_center()
                        .h(px(23.))
                        .px(px(9.))
                        .rounded(px(if brass { 0. } else { 999. }))
                        .border_1()
                        .border_color(c(pal.plum))
                        .cursor_pointer()
                        .hover(move |s| s.bg(a(pal.plum, 0.1)))
                        .child(self.mono(
                            "UNDO",
                            if brass { 6.2 } else { 7.0 },
                            c(pal.plum),
                        ))
                        .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                            this.bulk_undo_last(cx)
                        })),
                );
            }
            bulk_bar = bulk_bar.child(div().flex_1()).child(
                div()
                    .cursor_pointer()
                    .child(self.mono(
                        "CLEAR SELECTION",
                        if brass { 6.2 } else { 7.0 },
                        c(pal.text_3),
                    ))
                    .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                        this.clear_bulk_selection(cx)
                    })),
            );
            list_card = list_card.child(bulk_bar);
        }
        let list_card = list_card.child(
            div()
                .pt(px(4.))
                .border_t_1()
                .border_color(a(pal.line, 0.7))
                .child(tree),
        );

        let palette = self.status_panel(None, cx);

        let mut out = div()
            .flex()
            .flex_col()
            .gap(px(if brass { 16. } else { 16. }))
            .child(head);
        if self.project_filter.is_some() {
            out = out.child(tracker);
        }
        out.child(list_card)
            .child(palette)
            .into_any_element()
    }
}
