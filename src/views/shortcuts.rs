//! Keyboard shortcut sheet (`F1` / `Ctrl+/`, or the command palette).

use crate::icons;
use crate::state::*;
use crate::theme::{a, c};
use gpui_kit::prelude::*;
use gpui_kit::*;

/// One row: the key combination on the left, what it does on the right.
pub(crate) struct ShortcutRow {
    pub keys: &'static str,
    pub label: &'static str,
    pub detail: &'static str,
}

pub(crate) struct ShortcutGroup {
    pub title: &'static str,
    pub rows: &'static [ShortcutRow],
}

pub(crate) const SHORTCUT_GROUPS: &[ShortcutGroup] = &[
    ShortcutGroup {
        title: "Global",
        rows: &[
            ShortcutRow {
                keys: "Ctrl + K",
                label: "Command palette",
                detail: "Search commands, then tasks, habits, lists, moods and structure.",
            },
            ShortcutRow {
                keys: "Ctrl + Shift + Space",
                label: "Quick capture",
                detail: "Turn one line into a task without leaving the page.",
            },
            ShortcutRow {
                keys: "F1  ·  Ctrl + /",
                label: "Keyboard shortcuts",
                detail: "Open this sheet. Esc or Enter closes it.",
            },
            ShortcutRow {
                keys: "Esc",
                label: "Close",
                detail: "Dismiss the top overlay, menu or editor without saving.",
            },
        ],
    },
    ShortcutGroup {
        title: "Pages",
        rows: &[
            ShortcutRow { keys: "Alt + 1", label: "Overview", detail: "Jump straight to the Overview page." },
            ShortcutRow { keys: "Alt + 2", label: "Today", detail: "Jump to Today and its agenda." },
            ShortcutRow { keys: "Alt + 3", label: "Tasks", detail: "Jump to the full task list." },
            ShortcutRow { keys: "Alt + 4", label: "Board", detail: "Jump to the kanban board." },
            ShortcutRow { keys: "Alt + 5", label: "Habits", detail: "Jump to Habits." },
            ShortcutRow { keys: "Alt + 6", label: "Mood", detail: "Jump to the mood journal." },
            ShortcutRow { keys: "Alt + 7", label: "Reading", detail: "Jump to the reading list." },
            ShortcutRow { keys: "Alt + 8", label: "Journeys", detail: "Jump to journeys." },
            ShortcutRow { keys: "Alt + 9", label: "Insights", detail: "Jump to Insights." },
        ],
    },
    ShortcutGroup {
        title: "Command palette",
        rows: &[
            ShortcutRow {
                keys: "↑  ↓",
                label: "Move selection",
                detail: "Wraps around the result list.",
            },
            ShortcutRow {
                keys: "Enter",
                label: "Run or open",
                detail: "Runs the selected command or opens the selected entity.",
            },
            ShortcutRow {
                keys: ">",
                label: "Commands only",
                detail: "Start the query with > to hide live entities.",
            },
        ],
    },
    ShortcutGroup {
        title: "Quick capture",
        rows: &[
            ShortcutRow {
                keys: "Enter",
                label: "Capture",
                detail: "Creates the task, closes the box and shows a toast.",
            },
            ShortcutRow {
                keys: "#tag",
                label: "Tag",
                detail: "Lower-cased, stripped from the title and attached to the task.",
            },
            ShortcutRow {
                keys: "!p0 … !p5",
                label: "Priority",
                detail: "Critical, high, medium, low, someday or unset.",
            },
            ShortcutRow {
                keys: "@project",
                label: "File under a project",
                detail: "Matches Deep Work as @deep-work, @deep_work or @deepwork.",
            },
        ],
    },
    ShortcutGroup {
        title: "Editors and fields",
        rows: &[
            ShortcutRow {
                keys: "Ctrl + V",
                label: "Paste",
                detail: "Pastes text, or an image from the clipboard where images are accepted.",
            },
            ShortcutRow {
                keys: "Enter",
                label: "Submit",
                detail: "Submits the focused single-line field or capture box.",
            },
            ShortcutRow {
                keys: "Click outside",
                label: "Dismiss overlays",
                detail: "The dimmed backdrop closes the command palette and quick capture.",
            },
        ],
    },
];

impl Lattice {
    pub(crate) fn shortcuts_overlay(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        let focus = self.shortcuts_focus.clone();
        let focused = focus.is_focused(window);

        let mut list = div()
            .id("shortcuts-list")
            .flex()
            .flex_col()
            .gap(px(12.))
            .max_h(px(560.))
            .overflow_y_scroll()
            .pr(px(4.));
        for group in SHORTCUT_GROUPS {
            let mut block = div()
                .flex()
                .flex_col()
                .gap(px(2.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(7.))
                        .pb(px(3.))
                        .child(icons::icon("command", 11.0, c(pal.accent)))
                        .child(self.mono(
                            group.title.to_uppercase(),
                            if brass { 6.6 } else { 7.4 },
                            c(pal.accent),
                        )),
                );
            for row in group.rows {
                block = block.child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(12.))
                        .w_full()
                        .py(px(6.))
                        .border_t_1()
                        .border_color(a(pal.line, 0.55))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_center()
                                .flex_shrink_0()
                                .min_w(px(150.))
                                .px(px(8.))
                                .py(px(4.))
                                .rounded(px(if brass { 1. } else { 7. }))
                                .border_1()
                                .border_color(a(pal.line_2, 0.9))
                                .bg(if brass {
                                    c(pal.surface_2)
                                } else {
                                    c(pal.bg_soft)
                                })
                                .child(self.mono(
                                    row.keys,
                                    if brass { 7.4 } else { 8.0 },
                                    c(pal.text),
                                )),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .flex_1()
                                .min_w(px(0.))
                                .gap(px(1.))
                                .child(
                                    self.t(
                                        row.label,
                                        if brass { 12.0 } else { 12.5 },
                                        c(pal.text),
                                    )
                                    .font_weight(FontWeight::SEMIBOLD),
                                )
                                .child(
                                    self.t(
                                        row.detail,
                                        if brass { 10.6 } else { 11.2 },
                                        c(pal.text_3),
                                    ),
                                ),
                        ),
                );
            }
            list = list.child(block);
        }

        let card = div()
            .flex()
            .flex_col()
            .gap(px(10.))
            .w(px(660.))
            .p(px(if brass { 14. } else { 16. }))
            .rounded(px(if brass { 2. } else { 16. }))
            .border_1()
            .border_color(if focused {
                a(pal.accent, 0.65)
            } else if brass {
                c(pal.line)
            } else {
                c(pal.line_2)
            })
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
                                    .child(icons::icon("command", 13.0, c(pal.accent)))
                                    .child(self.t(
                                        "Keyboard shortcuts",
                                        if brass { 16. } else { 17. },
                                        c(pal.text),
                                    )),
                            )
                            .child(self.mono(
                                "EVERY SHORTCUT IN ONE PLACE",
                                if brass { 6.0 } else { 6.8 },
                                c(pal.text_3),
                            )),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_center()
                            .w(px(28.))
                            .h(px(28.))
                            .rounded(px(if brass { 1. } else { 8. }))
                            .border_1()
                            .border_color(c(pal.line))
                            .cursor_pointer()
                            .hover(move |s| s.bg(a(pal.accent, 0.1)).border_color(c(pal.accent)))
                            .child(icons::icon("x", 12.0, c(pal.text_2)))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _, _, cx| {
                                    cx.stop_propagation();
                                    this.close_shortcuts(cx);
                                }),
                            ),
                    ),
            )
            .child(list)
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .pt(px(4.))
                    .border_t_1()
                    .border_color(a(pal.line, 0.7))
                    .child(self.mono(
                        "ESC · ENTER · F1 TO CLOSE",
                        if brass { 6.0 } else { 6.8 },
                        c(pal.text_3),
                    ))
                    .child(self.mono(
                        "PATHS: COMMAND PALETTE → KEYBOARD SHORTCUTS",
                        if brass { 5.8 } else { 6.4 },
                        c(pal.text_3),
                    )),
            );

        div()
            .absolute()
            .top(px(0.))
            .left(px(0.))
            .size_full()
            .occlude()
            .track_focus(&self.shortcuts_focus)
            .on_key_down(cx.listener(|this, ev: &KeyDownEvent, _, cx| {
                match ev.keystroke.key.as_str() {
                    "escape" | "f1" | "enter" => {
                        cx.stop_propagation();
                        this.close_shortcuts(cx);
                    }
                    _ => {}
                }
            }))
            .flex()
            .justify_center()
            .items_start()
            .pt(px(if brass { 72. } else { 78. }))
            .bg(if brass {
                a(0x000000, 0.55)
            } else {
                a(0x2A1F1A, 0.22)
            })
            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                this.close_shortcuts(cx);
            }))
            .child(card)
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::SHORTCUT_GROUPS;
    use std::collections::HashSet;

    #[test]
    fn every_group_has_rows_with_keys_and_labels() {
        assert!(!SHORTCUT_GROUPS.is_empty());
        for group in SHORTCUT_GROUPS {
            assert!(!group.title.is_empty());
            assert!(!group.rows.is_empty(), "group {}", group.title);
            for row in group.rows {
                assert!(!row.keys.trim().is_empty(), "{}", row.label);
                assert!(!row.label.trim().is_empty());
                assert!(!row.detail.trim().is_empty(), "{}", row.label);
            }
        }
    }

    #[test]
    fn global_group_documents_the_three_global_chords() {
        let global = &SHORTCUT_GROUPS[0];
        assert_eq!(global.title, "Global");
        let keys: Vec<&str> = global.rows.iter().map(|row| row.keys).collect();
        assert!(keys.contains(&"Ctrl + K"));
        assert!(keys.contains(&"Ctrl + Shift + Space"));
        assert!(keys.iter().any(|key| key.contains("F1")));
        assert!(keys.iter().any(|key| key.contains("Ctrl + /")));
    }

    #[test]
    fn quick_capture_group_lists_all_grammar_tokens() {
        let capture = SHORTCUT_GROUPS
            .iter()
            .find(|group| group.title == "Quick capture")
            .expect("quick capture group");
        let keys: Vec<&str> = capture.rows.iter().map(|row| row.keys).collect();
        assert!(keys.contains(&"#tag"));
        assert!(keys.contains(&"!p0 … !p5"));
        assert!(keys.contains(&"@project"));
        assert!(keys.contains(&"Enter"));
    }

    #[test]
    fn rows_are_unique_by_label_within_each_group() {
        for group in SHORTCUT_GROUPS {
            let mut seen = HashSet::new();
            for row in group.rows {
                assert!(
                    seen.insert(row.label),
                    "duplicate shortcut label {} in {}",
                    row.label,
                    group.title
                );
            }
        }
    }
}
