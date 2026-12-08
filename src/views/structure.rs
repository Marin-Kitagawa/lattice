//! Structure — the atlas of profiles, workspaces and projects, and the
//! many-to-many threads between them.

use crate::icons;
use crate::state::*;
use crate::theme::{a, c};
use gpui_kit::prelude::*;
use gpui_kit::*;

impl Lattice {
    pub(crate) fn view_structure(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;

        let mut col = div().flex().flex_col().gap(px(if brass { 20. } else { 22. }));
        col = col.child(self.structure_header(cx));
        col = col.child(self.profile_panel(window, cx));
        col = col.child(self.workspace_panel(window, cx));
        col = col.child(self.project_panel(window, cx));
        col.into_any_element()
    }

    fn structure_header(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        let name = self
            .account
            .as_ref()
            .map(|a| a.name.clone())
            .unwrap_or_default();
        let email = self
            .account
            .as_ref()
            .map(|a| a.email.clone())
            .unwrap_or_default();

        let mut head = div()
            .flex()
            .items_end()
            .justify_between()
            .w_full()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(6.))
                    .child(self.section_title(
                        "the atlas",
                        "Structure",
                        format!(
                            "{} profiles · {} workspaces · {} projects",
                            self.profiles.len(),
                            self.workspaces.len(),
                            self.projects.len()
                        ),
                    ))
                    .child(self.t(
                        "A workspace can belong to several profiles; a project to several workspaces.",
                        11.5,
                        c(pal.text_3),
                    )),
            );

        let account = div()
            .flex()
            .items_center()
            .gap(px(10.))
            .px(px(if brass { 12. } else { 12. }))
            .py(px(if brass { 7. } else { 8. }))
            .rounded(px(if brass { 0. } else { 999. }))
            .border_1()
            .border_color(c(pal.line))
            .bg(if brass { a(0xFFFFFF, 0.015) } else { c(pal.surface) })
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .w(px(22.))
                    .h(px(22.))
                    .rounded(px(if brass { 0. } else { 11. }))
                    .bg(c(pal.accent))
                    .font_family(self.mono_font())
                    .text_size(px(9.))
                    .text_color(c(pal.on_accent))
                    .child(
                        name.chars()
                            .next()
                            .unwrap_or('?')
                            .to_uppercase()
                            .to_string(),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .child(self.t(name, 11.5, c(pal.text)))
                    .child(self.mono(email, 7.5, c(pal.text_3))),
            )
            .child(
                div()
                    .cursor_pointer()
                    .pl(px(4.))
                    .child(icons::icon("arrow-right", 11.0, c(pal.text_3)))
                    .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                        this.sign_out(cx)
                    })),
            );

        head = head.child(account);
        head.into_any_element()
    }

    // --------------------------------------------------------------- panels

    fn profile_panel(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        let mut rows = div().flex().flex_col().gap(px(if brass { 2. } else { 8. }));

        let creating = self
            .org_form
            .as_ref()
            .map(|(kind, _)| *kind == OrgKind::Profile)
            .unwrap_or(false);
        if creating {
            rows = rows.child(self.org_input(OrgKind::Profile, window, cx));
        }

        for profile in self.profiles.clone() {
            let count = self.profile_task_count(profile.id);
            let renaming = self
                .rename_form
                .as_ref()
                .map(|(kind, id, _)| *kind == OrgKind::Profile && *id == profile.id)
                .unwrap_or(false);

            if renaming {
                rows = rows.child(self.rename_input(OrgKind::Profile, profile.id, window, cx));
                continue;
            }

            let mut chips = div().flex().flex_wrap().items_center().gap(px(5.));
            chips = chips.child(self.chip_label("WORKSPACES"));
            for ws in self.workspaces.clone() {
                let on = ws.profile_ids.contains(&profile.id);
                chips = chips.child(self.link_chip(
                    ws.name.clone(),
                    on,
                    if brass { false } else { true },
                    {
                        let pid = profile.id;
                        let wid = ws.id;
                        move |this: &mut Self, cx: &mut Context<Self>| {
                            this.toggle_workspace_profile(wid, pid, cx)
                        }
                    },
                    cx,
                ));
            }

            rows = rows.child(self.entity_row(
                "profile",
                &profile.name,
                &profile.tone,
                format!("{count} tasks"),
                chips,
                OrgKind::Profile,
                profile.id,
                profile.is_default,
                window,
                cx,
            ));
        }

        let aside = format!("{}", self.profiles.len());
        self.org_panel(
            "profiles",
            "Profiles",
            aside,
            OrgKind::Profile,
            rows,
            cx,
        )
    }

    fn workspace_panel(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        let mut rows = div().flex().flex_col().gap(px(if brass { 2. } else { 8. }));

        let creating = self
            .org_form
            .as_ref()
            .map(|(kind, _)| *kind == OrgKind::Workspace)
            .unwrap_or(false);
        if creating {
            rows = rows.child(self.org_input(OrgKind::Workspace, window, cx));
        }

        for ws in self.workspaces.clone() {
            let renaming = self
                .rename_form
                .as_ref()
                .map(|(kind, id, _)| *kind == OrgKind::Workspace && *id == ws.id)
                .unwrap_or(false);
            if renaming {
                rows = rows.child(self.rename_input(OrgKind::Workspace, ws.id, window, cx));
                continue;
            }

            let mut chips = div().flex().flex_wrap().items_center().gap(px(5.));
            chips = chips.child(self.chip_label("IN"));
            for profile in self.profiles.clone() {
                let on = ws.profile_ids.contains(&profile.id);
                chips = chips.child(self.link_chip(
                    profile.name.clone(),
                    on,
                    if brass { false } else { true },
                    {
                        let wid = ws.id;
                        let pid = profile.id;
                        move |this: &mut Self, cx: &mut Context<Self>| {
                            this.toggle_workspace_profile(wid, pid, cx)
                        }
                    },
                    cx,
                ));
            }
            chips = chips.child(self.chip_label("PROJECTS"));
            for project in self.projects.clone() {
                let on = project.workspace_ids.contains(&ws.id);
                chips = chips.child(self.link_chip(
                    project.name.clone(),
                    on,
                    false,
                    {
                        let wid = ws.id;
                        let pid = project.id;
                        move |this: &mut Self, cx: &mut Context<Self>| {
                            this.toggle_project_workspace(pid, wid, cx)
                        }
                    },
                    cx,
                ));
            }

            rows = rows.child(self.entity_row(
                "workspace",
                &ws.name,
                "blue",
                format!("{} projects", self.projects.iter().filter(|p| p.workspace_ids.contains(&ws.id)).count()),
                chips,
                OrgKind::Workspace,
                ws.id,
                ws.is_default,
                window,
                cx,
            ));
        }

        let aside = format!("{}", self.workspaces.len());
        self.org_panel(
            "workspaces",
            "Workspaces",
            aside,
            OrgKind::Workspace,
            rows,
            cx,
        )
    }

    fn project_panel(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        let mut rows = div().flex().flex_col().gap(px(if brass { 2. } else { 8. }));

        let creating = self
            .org_form
            .as_ref()
            .map(|(kind, _)| *kind == OrgKind::Project)
            .unwrap_or(false);
        if creating {
            rows = rows.child(self.org_input(OrgKind::Project, window, cx));
        }

        for project in self.projects.clone() {
            let renaming = self
                .rename_form
                .as_ref()
                .map(|(kind, id, _)| *kind == OrgKind::Project && *id == project.id)
                .unwrap_or(false);
            if renaming {
                rows = rows.child(self.rename_input(OrgKind::Project, project.id, window, cx));
                continue;
            }

            let mut chips = div().flex().flex_wrap().items_center().gap(px(5.));
            chips = chips.child(self.chip_label("IN"));
            for ws in self.workspaces.clone() {
                let on = project.workspace_ids.contains(&ws.id);
                chips = chips.child(self.link_chip(
                    ws.name.clone(),
                    on,
                    false,
                    {
                        let pid = project.id;
                        let wid = ws.id;
                        move |this: &mut Self, cx: &mut Context<Self>| {
                            this.toggle_project_workspace(pid, wid, cx)
                        }
                    },
                    cx,
                ));
            }

            rows = rows.child(self.entity_row(
                "project",
                &project.name,
                &project.tone,
                format!("{} tasks", self.project_task_count(project.id)),
                chips,
                OrgKind::Project,
                project.id,
                project.is_default,
                window,
                cx,
            ));
        }

        let aside = format!("{}", self.projects.len());
        self.org_panel("projects", "Projects", aside, OrgKind::Project, rows, cx)
    }

    // --------------------------------------------------------------- pieces

    fn org_panel(
        &mut self,
        eyebrow: &str,
        title: &str,
        aside: String,
        kind: OrgKind,
        rows: Div,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;

        let add = div()
            .flex()
            .items_center()
            .gap(px(6.))
            .px(px(if brass { 10. } else { 11. }))
            .py(px(if brass { 5. } else { 6. }))
            .rounded(px(if brass { 0. } else { 999. }))
            .border_1()
            .border_color(c(pal.line_2))
            .cursor_pointer()
            .hover(move |s| s.border_color(c(pal.accent)))
            .child(icons::icon("plus", 10.0, c(pal.accent)))
            .child(self.mono(
                format!("NEW {}", kind.noun().to_uppercase()),
                if brass { 7. } else { 8. },
                c(pal.accent),
            ))
            .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, window, cx| {
                this.begin_create(kind, window, cx)
            }));

        let head = div()
            .flex()
            .flex_row()
            .items_center()
            .gap(px(14.))
            .w_full()
            .pb(px(if brass { 10. } else { 12. }))
            .child(div().flex_1().min_w(px(0.)).child(
                self.section_title(eyebrow, title, aside),
            ))
            .child(add);

        div()
            .flex()
            .flex_col()
            .w_full()
            .child(head)
            .child(rows)
            .into_any_element()
    }

    fn entity_row(
        &mut self,
        _icon: &'static str,
        name: &str,
        tone_name: &str,
        aside: String,
        chips: Div,
        kind: OrgKind,
        id: i64,
        is_default: bool,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        let tone = crate::theme::tone_color(&pal, tone_name);

        let mark = if brass {
            div()
                .relative()
                .flex_shrink_0()
                .w(px(8.))
                .h(px(8.))
                .child(crate::app::diamond(8.0, tone, tone))
        } else {
            div().flex_shrink_0().w(px(9.)).h(px(9.)).rounded(px(4.5)).bg(tone)
        };

        let rename = div()
            .flex()
            .items_center()
            .justify_center()
            .w(px(22.))
            .h(px(22.))
            .rounded(px(if brass { 0. } else { 6. }))
            .cursor_pointer()
            .hover(move |s| s.bg(a(pal.text, 0.06)))
            .child(icons::icon("pencil", 11.0, c(pal.text_3)))
            .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, window, cx| {
                this.begin_rename(kind, id, window, cx)
            }));

        let remove = if is_default {
            div()
                .flex()
                .items_center()
                .px(px(4.))
                .child(self.mono("DEFAULT", if brass { 6.5 } else { 7.5 }, c(pal.text_3)))
        } else {
            div()
                .flex()
                .items_center()
                .justify_center()
                .w(px(22.))
                .h(px(22.))
                .rounded(px(if brass { 0. } else { 6. }))
                .cursor_pointer()
                .hover(move |s| s.bg(a(pal.accent, 0.14)))
                .child(icons::icon("x", 11.0, c(pal.text_3)))
                .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                    this.remove_org(kind, id, cx)
                }))
        };

        let row = div()
            .flex()
            .items_center()
            .gap(px(if brass { 12. } else { 12. }))
            .px(px(if brass { 12. } else { 14. }))
            .py(px(if brass { 9. } else { 10. }))
            .rounded(px(if brass { 0. } else { 14. }))
            .border_1()
            .border_color(if brass { c(pal.line) } else { c(pal.line) })
            .bg(if brass { a(0xFFFFFF, 0.012) } else { c(pal.surface) })
            .hover(move |s| {
                if brass {
                    s.bg(a(pal.text, 0.02))
                } else {
                    s.bg(c(pal.surface_2))
                }
            })
            .child(mark)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .w(px(if brass { 148. } else { 148. }))
                    .flex_shrink_0()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .min_w(px(0.))
                            .child(self.t(name.to_string(), if brass { 12.5 } else { 12.5 }, c(pal.text)))
                            .child(self.mono(
                                format!("{} · {}", aside, kind.noun()),
                                if brass { 6.5 } else { 7.5 },
                                c(pal.text_3),
                            )),
                    ),
            )
            .child(div().flex_1().min_w(px(0.)).child(chips))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(2.))
                    .when(kind == OrgKind::Project, |d| {
                        d.child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(4.))
                                .px(px(5.))
                                .py(px(2.))
                                .rounded(px(if brass { 0. } else { 999. }))
                                .cursor_pointer()
                                .hover(move |s| s.bg(a(pal.teal, 0.10)))
                                .child(icons::icon("clock", 9.0, c(pal.text_3)))
                                .child(self.mono(
                                    fmt_duration(self.time_for_project(id)),
                                    if brass { 6.5 } else { 7.5 },
                                    c(pal.text_3),
                                ))
                                .on_mouse_down(MouseButton::Left, cx.listener(
                                    move |this, _, window, cx| {
                                        this.open_time(None, Some(id), window, cx)
                                    },
                                )),
                        )
                        .child(self.timer_button(None, Some(id), cx))
                    })
                    .child(rename)
                    .child(remove),
            );

        let mut stack = div().flex().flex_col();
        stack = stack.child(row);
        if kind == OrgKind::Project {
            if let Some(target) = self.time_edit {
                if target.project == Some(id) && target.task.is_none() {
                    stack = stack.child(
                        div()
                            .pt(px(4.))
                            .child(self.time_drawer(target, window, cx)),
                    );
                }
            }
        }
        stack.into_any_element()
    }

    fn chip_label(&mut self, text: &'static str) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        div()
            .flex()
            .items_center()
            .px(px(3.))
            .child(self.mono(
                text,
                if brass { 6.5 } else { 7.0 },
                a(pal.text_3, 0.72),
            ))
            .into_any_element()
    }

    fn link_chip(
        &mut self,
        label: String,
        on: bool,
        tone_fill: bool,
        action: impl Fn(&mut Self, &mut Context<Self>) + 'static,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        let mut chip = div()
            .flex()
            .items_center()
            .gap(px(5.))
            .px(px(if brass { 7. } else { 8. }))
            .py(px(if brass { 3. } else { 3.5 }))
            .rounded(px(if brass { 0. } else { 999. }))
            .border_1()
            .border_color(if on {
                if brass {
                    c(pal.accent_dim)
                } else {
                    a(pal.accent, 0.45)
                }
            } else {
                a(pal.line_2, 0.9)
            })
            .bg(if on {
                if brass {
                    a(pal.accent, 0.08)
                } else if tone_fill {
                    c(pal.accent_bg)
                } else {
                    a(pal.accent, 0.08)
                }
            } else {
                a(0x000000, 0.0)
            })
            .cursor_pointer()
            .child(
                div()
                    .w(px(4.))
                    .h(px(4.))
                    .rounded(px(2.))
                    .bg(if on { c(pal.accent) } else { a(pal.text_3, 0.5) }),
            )
            .child(
                div()
                    .font_family(if brass { self.mono_font() } else { self.sans() })
                    .text_size(px(if brass { 7.5 } else { 10.5 }))
                    .text_color(if on { c(pal.text) } else { c(pal.text_3) })
                    .child(if brass {
                        label.to_uppercase()
                    } else {
                        label
                    }),
            );
        if !on {
            chip = chip.hover(move |s| s.border_color(a(pal.accent, 0.4)));
        }
        chip.on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| action(this, cx)))
            .into_any_element()
    }

    // ----------------------------------------------------------------- forms

    fn org_input(&mut self, kind: OrgKind, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        let focused = self.org_focus.is_focused(window);
        let value = self
            .org_form
            .as_ref()
            .map(|(_, text)| text.clone())
            .unwrap_or_default();
        let accent = c(pal.accent);

        let placeholder = match kind {
            OrgKind::Profile => "New profile name",
            OrgKind::Workspace => {
                "New workspace name"
            }
            OrgKind::Project => "New project name",
        };

        let shown = if value.is_empty() {
            div()
                .text_size(px(12.5))
                .text_color(c(pal.text_3))
                .child(placeholder)
        } else {
            div().text_size(px(12.5)).text_color(c(pal.text)).child(value)
        };

        div()
            .flex()
            .items_center()
            .gap(px(8.))
            .h(px(if brass { 38. } else { 42. }))
            .px(px(12.))
            .mb(px(6.))
            .rounded(px(if brass { 0. } else { 12. }))
            .border_1()
            .border_color(if focused { accent } else { c(pal.line_2) })
            .bg(if brass { a(0xFFFFFF, 0.02) } else { c(pal.surface) })
            .cursor_text()
            .child(icons::icon("plus", 11.0, accent))
            .child(div().flex_1().child(shown))
            .child(
                div()
                    .cursor_pointer()
                    .p(px(3.))
                    .child(icons::icon("x", 10.0, c(pal.text_3)))
                    .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                        this.cancel_create(cx)
                    })),
            )
            .track_focus(&self.org_focus)
            .on_key_down(cx.listener(|this, ev: &KeyDownEvent, _, cx| {
                match ev.keystroke.key.as_str() {
                    "enter" => this.submit_create(cx),
                    "escape" => this.cancel_create(cx),
                    "backspace" => {
                        if let Some((_, text)) = this.org_form.as_mut() {
                            text.pop();
                        }
                        cx.notify();
                    }
                    _ => {
                        if let Some(ch) = &ev.keystroke.key_char {
                            if !ev.keystroke.modifiers.control
                                && !ev.keystroke.modifiers.platform
                                && !ch.chars().any(|c| c.is_control())
                            {
                                if let Some((_, text)) = this.org_form.as_mut() {
                                    if text.len() < 60 {
                                        text.push_str(ch);
                                    }
                                }
                                cx.notify();
                            }
                        }
                    }
                }
            }))
            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, window, cx| {
                this.org_focus.focus(window, cx);
                cx.notify();
            }))
            .into_any_element()
    }

    fn rename_input(&mut self, kind: OrgKind, _id: i64, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        let focused = self.rename_focus.is_focused(window);
        let value = self
            .rename_form
            .as_ref()
            .map(|(_, _, text)| text.clone())
            .unwrap_or_default();
        let accent = c(pal.accent);

        div()
            .flex()
            .items_center()
            .gap(px(8.))
            .h(px(if brass { 38. } else { 42. }))
            .px(px(12.))
            .rounded(px(if brass { 0. } else { 12. }))
            .border_1()
            .border_color(if focused { accent } else { c(pal.line_2) })
            .bg(if brass { a(0xFFFFFF, 0.02) } else { c(pal.surface) })
            .cursor_text()
            .child(
                div()
                    .flex_1()
                    .text_size(px(12.5))
                    .text_color(c(pal.text))
                    .child(value),
            )
            .child(self.mono(
                format!("{} {}", "RENAME", kind.noun().to_uppercase()),
                if brass { 6.5 } else { 7.5 },
                c(pal.text_3),
            ))
            .track_focus(&self.rename_focus)
            .on_key_down(cx.listener(|this, ev: &KeyDownEvent, _, cx| {
                match ev.keystroke.key.as_str() {
                    "enter" => this.submit_rename(cx),
                    "escape" => this.cancel_rename(cx),
                    "backspace" => {
                        if let Some((_, _, text)) = this.rename_form.as_mut() {
                            text.pop();
                        }
                        cx.notify();
                    }
                    _ => {
                        if let Some(ch) = &ev.keystroke.key_char {
                            if !ev.keystroke.modifiers.control
                                && !ev.keystroke.modifiers.platform
                                && !ch.chars().any(|c| c.is_control())
                            {
                                if let Some((_, _, text)) = this.rename_form.as_mut() {
                                    if text.len() < 60 {
                                        text.push_str(ch);
                                    }
                                }
                                cx.notify();
                            }
                        }
                    }
                }
            }))
            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, window, cx| {
                this.rename_focus.focus(window, cx);
                cx.notify();
            }))
            .into_any_element()
    }
}
