//! Built-in automation rules and their overlay.

use crate::icons;
use crate::state::*;
use crate::theme::{a, c};
use gpui_kit::prelude::*;
use gpui_kit::*;

pub(crate) struct AutomationRule {
    pub key: &'static str,
    pub label: &'static str,
    pub detail: &'static str,
}

pub(crate) const AUTOMATION_RULES: &[AutomationRule] = &[
    AutomationRule {
        key: "high_focus",
        label: "Tag high-priority tasks #focus",
        detail: "Saving a task at P0 or P1 adds the focus tag for fast filtering.",
    },
    AutomationRule {
        key: "due_soon",
        label: "Tag due-soon tasks #due-soon",
        detail: "Tasks due yesterday, today or tomorrow get a due-soon tag.",
    },
    AutomationRule {
        key: "critical_pin",
        label: "Pin critical (P0) tasks",
        detail: "Saving a P0 task pins it to the top of its list.",
    },
];

impl Lattice {
    pub(crate) fn automations_overlay(
        &mut self,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        let mut rows = div().flex().flex_col().gap(px(6.));
        for rule in AUTOMATION_RULES {
            let enabled = self
                .automation_rules
                .get(rule.key)
                .copied()
                .unwrap_or(false);
            let key = rule.key;
            rows = rows.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .px(px(10.))
                    .py(px(8.))
                    .rounded(px(if brass { 1. } else { 10. }))
                    .border_1()
                    .border_color(if enabled {
                        a(pal.accent, 0.6)
                    } else {
                        a(pal.line, 0.8)
                    })
                    .bg(if enabled {
                        a(pal.accent, 0.06)
                    } else {
                        a(0x000000, 0.0)
                    })
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_center()
                            .w(px(34.))
                            .h(px(20.))
                            .rounded(px(999.))
                            .bg(if enabled {
                                c(pal.accent)
                            } else {
                                a(pal.line, 0.9)
                            })
                            .cursor_pointer()
                            .child(
                                div()
                                    .w(px(14.))
                                    .h(px(14.))
                                    .rounded(px(999.))
                                    .bg(c(pal.surface)),
                            )
                            .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                                cx.stop_propagation();
                                this.toggle_automation(key, cx);
                            })),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_w(px(0.))
                            .gap(px(2.))
                            .child(self.t(
                                rule.label,
                                if brass { 12.0 } else { 12.6 },
                                c(pal.text),
                            ))
                            .child(self.t(rule.detail, 10.8, c(pal.text_3))),
                    )
                    .child(self.mono(
                        if enabled { "ON" } else { "OFF" },
                        if brass { 6.4 } else { 7.2 },
                        if enabled {
                            c(pal.accent)
                        } else {
                            c(pal.text_3)
                        },
                    )),
            );
        }
        let card = div()
            .flex()
            .flex_col()
            .gap(px(10.))
            .w(px(600.))
            .p(px(if brass { 14. } else { 16. }))
            .rounded(px(if brass { 2. } else { 16. }))
            .border_1()
            .border_color(if brass { c(pal.line) } else { c(pal.line_2) })
            .bg(c(pal.surface))
            .shadow(vec![crate::app::bs(
                px(0.),
                px(22.),
                px(54.),
                px(-24.),
                a(pal.shadow, 0.45),
            )])
            .on_mouse_down(MouseButton::Left, cx.listener(|_, _, _, cx| {
                cx.stop_propagation();
            }))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(2.))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(7.))
                                    .child(icons::icon("settings", 13.0, c(pal.accent)))
                                    .child(self.t(
                                        "Automations",
                                        if brass { 16. } else { 17. },
                                        c(pal.text),
                                    )),
                            )
                            .child(self.mono(
                                "RULES RUN WHEN A TASK EDITOR SAVES · PER ACCOUNT",
                                if brass { 6.0 } else { 6.8 },
                                c(pal.text_3),
                            )),
                    )
                    .child(
                        div()
                            .cursor_pointer()
                            .p(px(5.))
                            .child(icons::icon("x", 11.0, c(pal.text_3)))
                            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                                cx.stop_propagation();
                                this.close_automations(cx)
                            })),
                    ),
            )
            .child(rows)
            .child(self.mono(
                "ESC OR BACKDROP CLOSES",
                if brass { 5.8 } else { 6.6 },
                c(pal.text_3),
            ));
        div()
            .absolute()
            .top(px(0.))
            .left(px(0.))
            .size_full()
            .occlude()
            .flex()
            .justify_center()
            .items_start()
            .pt(px(if brass { 96. } else { 104. }))
            .bg(if brass {
                a(0x000000, 0.55)
            } else {
                a(0x2A1F1A, 0.22)
            })
            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                this.close_automations(cx);
            }))
            .child(card)
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::AUTOMATION_RULES;
    use std::collections::HashSet;

    #[test]
    fn rules_have_unique_keys_and_copy() {
        let mut keys = HashSet::new();
        for rule in AUTOMATION_RULES {
            assert!(keys.insert(rule.key), "duplicate {}", rule.key);
            assert!(!rule.label.is_empty());
            assert!(!rule.detail.is_empty());
        }
        assert_eq!(keys.len(), 3);
    }
}
