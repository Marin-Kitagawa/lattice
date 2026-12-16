//! Notification center: bell button with unread red dot and a scrollable log
//! of every toast and reminder the app has fired.

use crate::app::{bs, RAIL_BRASS, RAIL_ORGANICO};
use crate::icons;
use crate::state::*;
use crate::theme::{a, c};
use gpui_kit::prelude::*;
use gpui_kit::*;

const ALERT_RED: u32 = 0xE5484D;

impl Lattice {
    pub(crate) fn notification_bell(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        let unread = self.unread_notifications();
        let open = self.notifications_open;
        let size = if brass { 32.0 } else { 36.0 };
        let mut bell = div()
            .relative()
            .flex()
            .flex_shrink_0()
            .items_center()
            .justify_center()
            .w(px(size))
            .h(px(size))
            .rounded(px(if brass { 1. } else { 999. }))
            .border_1()
            .border_color(if open {
                c(pal.accent)
            } else if unread > 0 {
                a(ALERT_RED, 0.45)
            } else {
                c(pal.line)
            })
            .bg(if open {
                a(pal.accent, 0.10)
            } else if brass {
                a(0x000000, 0.0)
            } else {
                c(pal.surface)
            })
            .cursor_pointer()
            .hover(move |s| {
                s.border_color(if unread > 0 {
                    a(ALERT_RED, 0.8)
                } else {
                    c(pal.line_2)
                })
            })
            .child(icons::icon(
                "bell",
                15.0,
                if open {
                    c(pal.accent)
                } else if unread > 0 {
                    c(pal.text)
                } else {
                    c(pal.text_2)
                },
            ))
            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                cx.stop_propagation();
                if this.notifications_open {
                    this.close_notifications(cx);
                } else {
                    this.open_notifications(cx);
                }
            }));
        if unread > 0 {
            bell = bell.child(
                div()
                    .absolute()
                    .top(px(if brass { 4. } else { 5. }))
                    .right(px(if brass { 4. } else { 5. }))
                    .w(px(9.))
                    .h(px(9.))
                    .rounded(px(4.5))
                    .bg(c(ALERT_RED))
                    .border_1()
                    .border_color(if brass { c(pal.bg) } else { c(pal.surface) }),
            );
        }
        bell.into_any_element()
    }

    pub(crate) fn notifications_overlay(
        &mut self,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        let unread = self.unread_notifications();
        let total = self.notifications.len();
        let entries = self.notifications.clone();

        let mut list = div().flex().flex_col().gap(px(5.)).w_full();
        if entries.is_empty() {
            list = list.child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap(px(7.))
                    .py(px(34.))
                    .w_full()
                    .child(icons::icon("bell", 22.0, a(pal.text_3, 0.6)))
                    .child(self.t(
                        "Nothing here yet.",
                        if brass { 12. } else { 12.5 },
                        c(pal.text_2),
                    ))
                    .child(self.mono(
                        "REMINDERS AND TOASTS WILL BE COLLECTED HERE",
                        if brass { 6.2 } else { 7.0 },
                        c(pal.text_3),
                    )),
            );
        }
        for note in entries {
            let is_reminder = note.kind == "reminder";
            let tone = if is_reminder {
                c(ALERT_RED)
            } else {
                c(pal.accent)
            };
            let kind_label = if is_reminder { "REMINDER" } else { "NOTIFICATION" };
            let mut row = div()
                .flex()
                .items_start()
                .gap(px(9.))
                .w_full()
                .px(px(9.))
                .py(px(8.))
                .rounded(px(if brass { 1. } else { 9. }))
                .border_1()
                .border_color(if !note.read {
                    tone.opacity(0.35)
                } else {
                    a(pal.line, 0.78)
                })
                .bg(if !note.read {
                    tone.opacity(if brass { 0.09 } else { 0.055 })
                } else if brass {
                    a(0xFFFFFF, 0.012)
                } else {
                    c(pal.bg_soft)
                })
                .child(
                    div()
                        .flex()
                        .flex_shrink_0()
                        .items_center()
                        .justify_center()
                        .w(px(26.))
                        .h(px(26.))
                        .rounded(px(if brass { 1. } else { 8. }))
                        .bg(tone.opacity(0.14))
                        .child(icons::icon(
                            if is_reminder { "bell" } else { "sparkles" },
                            12.0,
                            tone,
                        )),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .flex_1()
                        .min_w(px(0.))
                        .gap(px(3.))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(6.))
                                .child(self.mono(kind_label, if brass { 5.8 } else { 6.6 }, tone))
                                .child(div().flex_1())
                                .child(self.mono(
                                    note.at.clone(),
                                    if brass { 5.8 } else { 6.6 },
                                    c(pal.text_3),
                                )),
                        )
                        .child(
                            self.t(
                                note.text.clone(),
                                if brass { 11.6 } else { 12.2 },
                                c(pal.text),
                            )
                            .line_height(px(17.5)),
                        ),
                );
            if !note.read {
                row = row.child(
                    div()
                        .flex_shrink_0()
                        .mt(px(3.))
                        .w(px(7.))
                        .h(px(7.))
                        .rounded(px(3.5))
                        .bg(c(ALERT_RED)),
                );
            }
            list = list.child(row);
        }

        let mut footer_actions = div().flex().items_center().gap(px(6.));
        if unread > 0 {
            footer_actions = footer_actions.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(5.))
                    .px(px(9.))
                    .py(px(5.))
                    .rounded(px(if brass { 1. } else { 999. }))
                    .border_1()
                    .border_color(a(pal.accent, 0.45))
                    .cursor_pointer()
                    .hover(move |s| s.bg(a(pal.accent, 0.10)))
                    .child(self.mono("MARK READ", if brass { 6.4 } else { 7.2 }, c(pal.accent)))
                    .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                        cx.stop_propagation();
                        this.mark_notifications_read(cx);
                    })),
            );
        }
        if total > 0 {
            footer_actions = footer_actions.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(5.))
                    .px(px(9.))
                    .py(px(5.))
                    .rounded(px(if brass { 1. } else { 999. }))
                    .border_1()
                    .border_color(a(pal.line, 0.95))
                    .cursor_pointer()
                    .hover(move |s| s.bg(a(pal.plum, 0.10)))
                    .child(self.mono("CLEAR ALL", if brass { 6.4 } else { 7.2 }, c(pal.text_2)))
                    .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                        cx.stop_propagation();
                        this.clear_notifications(cx);
                    })),
            );
        }

        let card = div()
            .flex()
            .flex_col()
            .gap(px(10.))
            .w(px(392.))
            .p(px(if brass { 16. } else { 18. }))
            .rounded(px(if brass { 2. } else { 16. }))
            .border_1()
            .border_color(if brass { c(pal.line) } else { c(pal.line_2) })
            .bg(c(pal.surface))
            .shadow(vec![bs(
                px(0.),
                px(18.),
                px(44.),
                px(-20.),
                a(pal.shadow, 0.42),
            )])
            .on_mouse_down(MouseButton::Left, cx.listener(|_, _, _, cx| {
                cx.stop_propagation();
            }))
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
                            .w(px(32.))
                            .h(px(32.))
                            .rounded(px(if brass { 1. } else { 10. }))
                            .bg(a(pal.accent, 0.12))
                            .child(icons::icon("bell", 15.0, c(pal.accent))),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_w(px(0.))
                            .child(
                                self.t(
                                    "Notifications",
                                    if brass { 17. } else { 15.5 },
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
                                format!(
                                    "{unread} UNREAD · {total} COLLECTED · TOASTS + REMINDERS",
                                ),
                                if brass { 5.8 } else { 6.6 },
                                c(pal.text_3),
                            )),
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
                            .hover(move |s| s.bg(a(pal.accent, 0.10)))
                            .child(icons::icon("x", 11.0, c(pal.text_3)))
                            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                                cx.stop_propagation();
                                this.close_notifications(cx);
                            })),
                    ),
            )
            .child(
                div()
                    .id("notifications-scroll")
                    .max_h(px(430.))
                    .w_full()
                    .overflow_y_scroll()
                    .pr(px(4.))
                    .child(list),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(8.))
                    .pt(px(7.))
                    .border_t_1()
                    .border_color(a(pal.line, 0.7))
                    .child(self.mono(
                        "NEWEST FIRST · LAST 300 KEPT",
                        if brass { 5.8 } else { 6.6 },
                        c(pal.text_3),
                    ))
                    .child(footer_actions),
            );

        let rail_w = if brass { RAIL_BRASS } else { RAIL_ORGANICO };
        div()
            .absolute()
            .top(px(0.))
            .left(px(0.))
            .size_full()
            .occlude()
            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                this.close_notifications(cx);
            }))
            .on_key_down(cx.listener(|this, ev: &KeyDownEvent, _, cx| {
                if ev.keystroke.key == "escape" {
                    this.close_notifications(cx);
                }
            }))
            .child(
                div()
                    .absolute()
                    .right(px(rail_w + 34.))
                    .top(px(if brass { 90. } else { 92. }))
                    .child(card),
            )
            .into_any_element()
    }
}
