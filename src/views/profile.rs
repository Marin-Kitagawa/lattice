//! Your corner: identity, security, snapshots and sync.

use crate::icons;
use crate::state::*;
use crate::text_input::{TextCallbacks, TextField};
use crate::theme::{a, c, ACCENTS};
use gpui_kit::prelude::*;
use gpui_kit::*;

impl Lattice {
    pub(crate) fn view_profile(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        let Some(account) = self.account.clone() else {
            return div().into_any_element();
        };
        let joined = self.db.account_joined(account.id).unwrap_or_default();
        let joined = joined.replace('T', " · ");
        let size = self.db.db_size();
        let initial = account
            .name
            .chars()
            .next()
            .unwrap_or('?')
            .to_uppercase()
            .to_string();

        let mut col = div().flex().flex_col().gap(px(16.));
        col = col.child(self.section_title(
            "the account",
            "Your corner",
            format!("{} · joined {}", account.email, joined),
        ));

        // identity
        let identity = self
            .panel()
            .p(px(if brass { 18. } else { 20. }))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(14.))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(5.))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .w(px(64.))
                                    .h(px(64.))
                                    .rounded(px(if self.avatar_shape == "circle" {
                                        32.
                                    } else if brass {
                                        0.
                                    } else {
                                        6.
                                    }))
                                    .overflow_hidden()
                                    .bg(c(pal.accent))
                                    .child(if let Some(path) = self.account_avatar.clone() {
                                        img(path)
                                            .w(px(64.))
                                            .h(px(64.))
                                            .rounded(px(if self.avatar_shape == "circle" {
                                                32.
                                            } else {
                                                6.
                                            }))
                                            .into_any_element()
                                    } else {
                                        self.t(initial, 24.0, c(pal.on_accent)).into_any_element()
                                    }),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(6.))
                                    .child(
                                        div()
                                            .cursor_pointer()
                                            .child(self.mono(
                                                if self.account_avatar.is_some() {
                                                    "CHANGE PHOTO"
                                                } else {
                                                    "ADD PHOTO"
                                                },
                                                if brass { 6. } else { 7. },
                                                c(pal.accent),
                                            ))
                                            .on_mouse_down(MouseButton::Left, cx.listener(
                                                |this, _, window, cx| this.pick_account_avatar(window, cx),
                                            )),
                                    )
                                    .child(if self.account_avatar.is_some() {
                                        div()
                                            .cursor_pointer()
                                            .child(self.mono(
                                                "REMOVE",
                                                if brass { 6. } else { 7. },
                                                c(pal.text_3),
                                            ))
                                            .on_mouse_down(MouseButton::Left, cx.listener(
                                                |this, _, _, cx| this.remove_account_avatar(cx),
                                            ))
                                            .into_any_element()
                                    } else {
                                        div().into_any_element()
                                    }),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(2.))
                            .child(self.t(account.name.clone(), 18.0, c(pal.text)))
                            .child(self.mono(
                                format!("ACCOUNT #{}", account.id),
                                if brass { 7. } else { 8. },
                                c(pal.text_3),
                            )),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_end()
                    .gap(px(10.))
                    .pt(px(14.))
                    .child(div().flex_1().child(self.profile_input(
                        ProfileField::Name,
                        "NAME",
                        &self.profile_name.clone(),
                        "Your name",
                        false,
                        window,
                        cx,
                    )))
                    .child(div().flex_1().child(self.profile_input(
                        ProfileField::Email,
                        "EMAIL",
                        &self.profile_email.clone(),
                        "you@lattice.local",
                        false,
                        window,
                        cx,
                    )))
                    .child(self.profile_action("SAVE", true, {
                        move |this: &mut Self, cx: &mut Context<Self>| this.save_profile_account(cx)
                    }, cx)),
            );

        // password
        let security = self
            .panel()
            .p(px(if brass { 18. } else { 20. }))
            .child(self.mono(
                "PASSWORD",
                if brass { 7. } else { 8. },
                c(pal.text_3),
            ))
            .child(
                div()
                    .flex()
                    .items_end()
                    .gap(px(10.))
                    .pt(px(10.))
                    .child(div().flex_1().child(self.profile_input(
                        ProfileField::OldPassword,
                        "CURRENT",
                        &self.profile_old.clone(),
                        "current password",
                        true,
                        window,
                        cx,
                    )))
                    .child(div().flex_1().child(self.profile_input(
                        ProfileField::NewPassword,
                        "NEW",
                        &self.profile_new.clone(),
                        "new password",
                        true,
                        window,
                        cx,
                    )))
                    .child(self.profile_action("CHANGE", false, {
                        move |this: &mut Self, cx: &mut Context<Self>| {
                            this.change_profile_password(cx)
                        }
                    }, cx)),
            );

        col = col.child(identity);
        col = col.child(security);

        if let Some(err) = &self.profile_error {
            col = col.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .child(icons::icon("alert", 10.0, c(pal.accent)))
                    .child(self.t(err.clone(), 10.5, c(pal.accent))),
            );
        }

        // stats
        let stats = [
            ("PROFILES", self.profiles.len()),
            ("WORKSPACES", self.workspaces.len()),
            ("PROJECTS", self.projects.len()),
            ("TASKS", self.tasks.len()),
            ("HABITS", self.root_habit_count()),
            ("MOODS", self.moods.len()),
        ];
        let mut stat_row = div().flex().gap(px(8.));
        for (label, value) in stats {
            stat_row = stat_row.child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .gap(px(3.))
                    .p(px(10.))
                    .rounded(px(if brass { 0. } else { 12. }))
                    .border_1()
                    .border_color(c(pal.line))
                    .bg(if brass {
                        a(0xFFFFFF, 0.012)
                    } else {
                        c(pal.surface)
                    })
                    .child(self.mono(
                        label,
                        if brass { 6.5 } else { 7.5 },
                        c(pal.text_3),
                    ))
                    .child(self.t(value.to_string(), 18.0, c(pal.text))),
            );
        }
        col = col.child(stat_row);
        col = col.child(self.mono(
            format!(
                "DATABASE · {} · {} SNAPSHOTS · {}",
                fmt_bytes(size),
                self.snapshots.len(),
                account.email
            ),
            if brass { 6.5 } else { 7.5 },
            c(pal.text_3),
        ));

        // accent
        let mut swatches = div().flex().flex_wrap().gap(px(8.));
        for choice in ACCENTS {
            let active = self.accent_key == choice.key;
            let color = if brass { choice.dark } else { choice.light };
            let key = choice.key;
            swatches = swatches.child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(3.))
                    .cursor_pointer()
                    .child(
                        div()
                            .w(px(26.))
                            .h(px(26.))
                            .rounded(px(if brass { 0. } else { 13. }))
                            .bg(c(color))
                            .border_2()
                            .border_color(if active {
                                c(pal.text)
                            } else {
                                a(0xFFFFFF, 0.0)
                            }),
                    )
                    .child(self.mono(
                        choice.label.to_uppercase(),
                        if brass { 6. } else { 6.8 },
                        if active { c(pal.text) } else { c(pal.text_3) },
                    ))
                    .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                        this.set_accent(key, cx)
                    })),
            );
        }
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
                                .child(self.t("Accent", 14.0, c(pal.text)))
                                .child(self.mono(
                                    "ONE COLOUR, APPLIED ACROSS BOTH SKINS",
                                    if brass { 6.5 } else { 7.5 },
                                    c(pal.text_3),
                                )),
                        )
                        .child(swatches),
                ),
        );

        // sign out
        col = col.child(
            div().flex().justify_end().child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .px(px(12.))
                    .py(px(6.))
                    .rounded(px(if brass { 0. } else { 999. }))
                    .border_1()
                    .border_color(a(pal.plum, 0.5))
                    .cursor_pointer()
                    .hover(move |s| s.bg(a(pal.plum, 0.09)))
                    .child(self.mono(
                        "SIGN OUT",
                        if brass { 7. } else { 8. },
                        c(pal.plum),
                    ))
                    .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                        this.sign_out(cx)
                    })),
            ),
        );

        col.into_any_element()
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn profile_input(
        &mut self,
        field: ProfileField,
        label: &str,
        value: &str,
        placeholder: &str,
        secret: bool,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        let handle = self.profile_focus(field).clone();
        let focused = handle.is_focused(window);
        let mut input = TextField::new(
            format!("profile.{field:?}"),
            value,
            placeholder,
            handle,
            focused,
            if secret { self.mono_font() } else { self.sans() },
            if brass { 10.5 } else { 11.5 },
            c(pal.text),
            c(pal.text_3),
            c(pal.accent),
            a(pal.accent, 0.22),
        )
        .max_chars(2048);
        if secret {
            input = input.secret();
        }
        let changed = move |this: &mut Self, text: String| {
            match field {
                ProfileField::Name => this.profile_name = text,
                ProfileField::Email => this.profile_email = text,
                ProfileField::OldPassword => this.profile_old = text,
                ProfileField::NewPassword => this.profile_new = text,
                ProfileField::CloudAccess => this.cloud_access = text,
                ProfileField::CloudRefresh => this.cloud_refresh = text,
                ProfileField::CloudClient => this.cloud_client = text,
                ProfileField::CloudSecret => this.cloud_secret = text,
                ProfileField::SyncFolder => this.sync_folder = text,
                ProfileField::DavUrl => this.sync_url = text,
                ProfileField::DavUser => this.sync_user = text,
                ProfileField::DavPass => this.sync_pass = text,
            }
        };
        let enter_field = field;
        let callbacks = TextCallbacks::change(changed)
            .on_enter(move |this, window, cx| {
                this.profile_field = enter_field;
                match enter_field {
                    ProfileField::Name => this.profile_goto(ProfileField::Email, window, cx),
                    ProfileField::Email => this.save_profile_account(cx),
                    ProfileField::OldPassword => {
                        this.profile_goto(ProfileField::NewPassword, window, cx)
                    }
                    ProfileField::NewPassword => this.change_profile_password(cx),
                    ProfileField::CloudAccess => {
                        this.profile_goto(ProfileField::CloudRefresh, window, cx)
                    }
                    ProfileField::CloudRefresh => {
                        this.profile_goto(ProfileField::CloudClient, window, cx)
                    }
                    ProfileField::CloudClient => {
                        this.profile_goto(ProfileField::CloudSecret, window, cx)
                    }
                    ProfileField::CloudSecret => this.save_cloud_tokens(cx),
                    ProfileField::SyncFolder => this.save_sync_config(cx),
                    ProfileField::DavUrl => this.profile_goto(ProfileField::DavUser, window, cx),
                    ProfileField::DavUser => this.profile_goto(ProfileField::DavPass, window, cx),
                    ProfileField::DavPass => this.save_sync_config(cx),
                }
            })
            .on_escape(|this, _, cx| {
                this.profile_error = None;
                cx.notify();
            });
        let field_view = self.text_input(input, callbacks, cx);

        div()
            .flex()
            .flex_col()
            .gap(px(4.))
            .child(self.mono(
                label.to_string(),
                if brass { 6.5 } else { 7.5 },
                c(pal.text_3),
            ))
            .child(
                div()
                    .flex()
                    .items_center()
                    .h(px(if brass { 34. } else { 38. }))
                    .px(px(if brass { 10. } else { 12. }))
                    .rounded(px(if brass { 0. } else { 10. }))
                    .border_1()
                    .border_color(if focused { c(pal.accent) } else { c(pal.line) })
                    .bg(if brass { a(0xFFFFFF, 0.015) } else { c(pal.bg_soft) })
                    .cursor_text()
                    .child(field_view),
            )
            .into_any_element()
    }

    pub(crate) fn profile_action(
        &self,
        label: &str,
        primary: bool,
        action: impl Fn(&mut Self, &mut Context<Self>) + 'static,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        div()
            .flex()
            .items_center()
            .justify_center()
            .h(px(if primary { 30. } else { 28. }))
            .px(px(if primary { 12. } else { 10. }))
            .rounded(px(if brass { 0. } else { 999. }))
            .border_1()
            .border_color(if primary {
                c(pal.accent)
            } else {
                c(pal.line_2)
            })
            .bg(if primary {
                c(pal.accent)
            } else {
                a(0x000000, 0.0)
            })
            .cursor_pointer()
            .hover(move |s| {
                if primary {
                    s.bg(c(pal.accent_2))
                } else {
                    s.bg(a(pal.text, 0.04))
                }
            })
            .child(self.mono(
                label.to_string(),
                if brass { 6.5 } else { 7.5 },
                if primary {
                    c(pal.on_accent)
                } else {
                    c(pal.text_2)
                },
            ))
            .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                action(this, cx)
            }))
            .into_any_element()
    }
}

pub(crate) fn fmt_bytes(bytes: u64) -> String {
    if bytes > 1024 * 1024 {
        format!("{:.1} MB", bytes as f64 / (1024.0 * 1024.0))
    } else if bytes > 1024 {
        format!("{:.0} KB", bytes as f64 / 1024.0)
    } else {
        format!("{bytes} B")
    }
}
