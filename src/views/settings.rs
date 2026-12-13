//! Settings: app behaviour that is not tied to one account's identity.

use crate::icons;
use crate::state::*;
use crate::theme::{a, c};
use gpui_kit::prelude::*;
use gpui_kit::*;

impl Lattice {
    pub(crate) fn view_settings(
        &mut self,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        let mut col = div().flex().flex_col().gap(px(16.));
        col = col.child(self.section_title(
            "settings",
            "How Lattice behaves.",
            "preferences for this copy of the app".to_string(),
        ));
        // preferences
        col = col.child(
            self.panel()
                .p(px(if brass { 16. } else { 18. }))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .child(self.t("Preferences", 14.0, c(pal.text)))
                                .child(self.mono(
                                    "PINNED TASKS RISE TO THE TOP OF LISTS",
                                    if brass { 6.5 } else { 7.5 },
                                    c(pal.text_3),
                                )),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(6.))
                                .px(px(10.))
                                .py(px(6.))
                                .rounded(px(if brass { 0. } else { 999. }))
                                .border_1()
                                .border_color(if self.pinned_first {
                                    c(pal.accent)
                                } else {
                                    c(pal.line_2)
                                })
                                .bg(if self.pinned_first {
                                    a(pal.accent, 0.08)
                                } else {
                                    a(0x000000, 0.0)
                                })
                                .cursor_pointer()
                                .child(icons::icon("pin", 10.0, if self.pinned_first {
                                    c(pal.accent)
                                } else {
                                    c(pal.text_3)
                                }))
                                .child(self.mono(
                                    if self.pinned_first { "PINNED FIRST · ON" } else { "PINNED FIRST · OFF" },
                                    if brass { 6.5 } else { 7.5 },
                                    if self.pinned_first {
                                        c(pal.accent)
                                    } else {
                                        c(pal.text_2)
                                    },
                                ))
                                .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                                    this.set_pinned_first(!this.pinned_first, cx)
                                })),
                        ),
                ),
        );
        col.into_any_element()
    }
}
