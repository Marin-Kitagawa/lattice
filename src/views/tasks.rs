//! Tasks: the whole lattice, with filters and the 22-mark dictionary.

use gpui_kit::prelude::*;
use crate::icons;
use crate::model::TaskPriority;
use crate::state::*;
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
        let composer = self.composer(window, cx);

        let list_card = self
            .panel()
            .p(px(if brass { 18. } else { 20. }))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .pb(px(if brass { 10. } else { 12. }))
                    .child(filters)
                    .child(self.mono(
                        format!("{} visible", self.tree_rows().len()),
                        if brass { 8. } else { 9. },
                        c(pal.text_3),
                    )),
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
                    .pt(px(4.))
                    .border_t_1()
                    .border_color(a(pal.line, 0.7))
                    .child(tree),
            )
            .child(
                div()
                    .mt(px(if brass { 12. } else { 14. }))
                    .pt(px(if brass { 12. } else { 14. }))
                    .border_t_1()
                    .border_color(a(pal.line, 0.8))
                    .child(composer),
            );

        let palette = self.status_panel(None, cx);

        div()
            .flex()
            .flex_col()
            .gap(px(if brass { 16. } else { 16. }))
            .child(head)
            .child(list_card)
            .child(palette)
            .into_any_element()
    }
}
