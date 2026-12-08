//! Trash — where removed things wait, with the exact place they came from.

use crate::icons;
use crate::model::*;
use crate::state::*;
use crate::theme::{a, c};
use gpui_kit::prelude::*;
use gpui_kit::*;

impl Lattice {
    pub(crate) fn view_trash(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;

        let mut col = div().flex().flex_col().gap(px(if brass { 16. } else { 18. }));
        col = col.child(self.trash_header(cx));

        if self.trash.is_empty() {
            col = col.child(self.trash_empty());
            return col.into_any_element();
        }

        let mut rows = div().flex().flex_col().gap(px(if brass { 2. } else { 8. }));
        for item in self.trash.clone() {
            rows = rows.child(self.trash_row(item, cx));
        }
        col = col.child(rows);
        col.into_any_element()
    }

    fn trash_header(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        let empty = self.trash.is_empty();

        let mut empty_btn = div()
            .flex()
            .items_center()
            .gap(px(7.))
            .px(px(if brass { 12. } else { 13. }))
            .py(px(if brass { 6. } else { 7. }))
            .rounded(px(if brass { 0. } else { 999. }))
            .border_1()
            .border_color(if empty { c(pal.line) } else { c(pal.accent) })
            .child(icons::icon(
                "trash",
                11.0,
                if empty { c(pal.text_3) } else { c(pal.accent) },
            ))
            .child(self.mono(
                "EMPTY TRASH",
                if brass { 7. } else { 8. },
                if empty { c(pal.text_3) } else { c(pal.accent) },
            ));

        if !empty {
            empty_btn = empty_btn
                .cursor_pointer()
                .hover(move |s| s.bg(a(pal.accent, 0.10)))
                .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                    this.empty_trash(cx)
                }));
        }

        div()
            .flex()
            .flex_col()
            .gap(px(8.))
            .w_full()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(14.))
                    .w_full()
                    .child(
                        div().flex_1().min_w(px(0.)).child(self.section_title(
                            "recovery",
                            "Trash",
                            format!(
                                "{} {}",
                                self.trash.len(),
                                if self.trash.len() == 1 { "item" } else { "items" }
                            ),
                        )),
                    )
                    .child(empty_btn),
            )
            .child(self.t(
                "Deleting a profile, workspace or project moves its tasks to the default one; deleting a task takes its whole subtree here. Restoring puts everything back where it was.",
                11.5,
                c(pal.text_3),
            ))
            .into_any_element()
    }

    fn trash_row(&mut self, item: TrashItem, cx: &mut Context<Self>) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        let id = item.id;
        let kind = item.kind;
        let label = item.label.clone();
        let detail = item.detail.clone();
        let when = item.when();
        let account = self.account.as_ref().map(|a| a.id);

        let restore = div()
            .flex()
            .items_center()
            .gap(px(6.))
            .px(px(if brass { 9. } else { 10. }))
            .py(px(if brass { 4. } else { 5. }))
            .rounded(px(if brass { 0. } else { 999. }))
            .border_1()
            .border_color(a(pal.accent, 0.5))
            .cursor_pointer()
            .hover(move |s| s.bg(a(pal.accent, 0.10)))
            .child(icons::icon("arrow-left", 10.0, c(pal.accent)))
            .child(self.mono(
                "RESTORE",
                if brass { 6.5 } else { 7.5 },
                c(pal.accent),
            ))
            .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                this.restore_trash(id, cx)
            }));

        let purge = div()
            .flex()
            .items_center()
            .justify_center()
            .w(px(24.))
            .h(px(24.))
            .cursor_pointer()
            .hover(move |s| s.bg(a(pal.accent, 0.12)))
            .child(icons::icon("x", 10.0, c(pal.text_3)))
            .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                let _ = account;
                this.purge_trash(id, cx)
            }));

        let tone = match kind {
            TrashKind::Profile => c(pal.plum),
            TrashKind::Workspace => c(pal.blue),
            TrashKind::Project => c(pal.olive),
            TrashKind::Task => c(pal.accent),
        };

        div()
            .flex()
            .items_center()
            .gap(px(12.))
            .px(px(if brass { 12. } else { 14. }))
            .py(px(if brass { 10. } else { 11. }))
            .rounded(px(if brass { 0. } else { 14. }))
            .border_1()
            .border_color(c(pal.line))
            .bg(if brass { a(0xFFFFFF, 0.012) } else { c(pal.surface) })
            .hover(move |s| {
                if brass {
                    s.bg(a(pal.text, 0.02))
                } else {
                    s.bg(c(pal.surface_2))
                }
            })
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .flex_shrink_0()
                    .w(px(28.))
                    .h(px(28.))
                    .rounded(px(if brass { 0. } else { 9. }))
                    .bg(a(pal.surface_3, if brass { 0.6 } else { 0.9 }))
                    .child(icons::icon(kind.icon(), 13.0, tone)),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w(px(0.))
                    .gap(px(1.))
                    .child(
                        self.t(label, if brass { 12.5 } else { 12.5 }, c(pal.text)),
                    )
                    .child(self.mono(
                        if detail.is_empty() {
                            format!("{} · {}", kind.label().to_uppercase(), when)
                        } else {
                            format!(
                                "{} · {} · {}",
                                kind.label().to_uppercase(),
                                detail.to_uppercase(),
                                when
                            )
                        },
                        if brass { 6.5 } else { 7.5 },
                        c(pal.text_3),
                    )),
            )
            .child(restore)
            .child(purge)
            .into_any_element()
    }

    fn trash_empty(&mut self) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;

        div()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(12.))
            .w_full()
            .py(px(56.))
            .rounded(px(if brass { 0. } else { 18. }))
            .border_1()
            .border_color(c(pal.line))
            .child(icons::icon("trash", 20.0, a(pal.text_3, 0.6)))
            .child(
                div()
                    .font_family(if brass { self.serif() } else { self.sans() })
                    .text_size(px(if brass { 18. } else { 14. }))
                    .text_color(c(pal.text_2))
                    .child("Nothing in the trash"),
            )
            .child(self.mono(
                "DELETIONS REST HERE, REVERSIBLE",
                if brass { 7. } else { 8. },
                c(pal.text_3),
            ))
            .into_any_element()
    }
}
