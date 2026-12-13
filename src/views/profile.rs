//! Your corner: identity, security, snapshots and sync.

use crate::cloud;
use crate::icons;
use crate::state::*;
use crate::theme::{a, c};
use crate::update;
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
                            .items_center()
                            .justify_center()
                            .w(px(54.))
                            .h(px(54.))
                            .rounded(px(if brass { 0. } else { 27. }))
                            .bg(c(pal.accent))
                            .child(self.t(initial, 22.0, c(pal.on_accent))),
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
                    .items_center()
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
            ("HABITS", self.habits.len()),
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

        // updates
        let mut update_body = div().flex().flex_col().gap(px(8.));
        if let Some(update) = self.available_update.clone() {
            let notes = update
                .notes
                .replace(['\r', '\n'], " ")
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ");
            let notes = if notes.chars().count() > 260 {
                format!("{}…", notes.chars().take(260).collect::<String>())
            } else {
                notes
            };
            update_body = update_body
                .child(self.t(
                    format!("v{} is available", update.version),
                    15.0,
                    c(pal.text),
                ))
                .child(self.mono(
                    format!(
                        "{} · {}",
                        update.asset,
                        fmt_bytes(update.size)
                    ),
                    if brass { 6.5 } else { 7.5 },
                    c(pal.text_3),
                ));
            if !notes.is_empty() {
                update_body = update_body.child(self.t(notes, 10.5, c(pal.text_2)));
            }
            update_body = update_body.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(self.profile_action(
                        if self.update_busy {
                            "DOWNLOADING…"
                        } else {
                            "INSTALL UPDATE"
                        },
                        true,
                        {
                            move |this: &mut Self, cx: &mut Context<Self>| this.install_update(cx)
                        },
                        cx,
                    ))
                    .child(self.profile_action("CHECK AGAIN", false, {
                        move |this: &mut Self, cx: &mut Context<Self>| {
                            this.check_for_updates(cx)
                        }
                    }, cx)),
            );
        } else {
            update_body = update_body
                .child(self.t(
                    format!("Lattice v{}", update::VERSION),
                    15.0,
                    c(pal.text),
                ))
                .child(self.mono(
                    "STABLE RELEASES · GITHUB.COM/MARIN-KITAGAWA/LATTICE",
                    if brass { 6.5 } else { 7.5 },
                    c(pal.text_3),
                ))
                .child(
                    div().flex().child(self.profile_action(
                        if self.update_busy {
                            "CHECKING…"
                        } else {
                            "CHECK FOR UPDATES"
                        },
                        true,
                        {
                            move |this: &mut Self, cx: &mut Context<Self>| {
                                this.check_for_updates(cx)
                            }
                        },
                        cx,
                    )),
                )
        }
        if let Some(note) = &self.update_note {
            update_body = update_body.child(self.mono(
                note.clone(),
                if brass { 6.5 } else { 7.5 },
                c(pal.text_3),
            ));
        }
        col = col.child(
            self.panel()
                .p(px(if brass { 18. } else { 20. }))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .child(self.t("Updates", 15.0, c(pal.text)))
                        .child(self.mono(
                            "FROM GITHUB RELEASES · CHECKS ONCE A DAY",
                            if brass { 6.5 } else { 7.5 },
                            c(pal.text_3),
                        )),
                )
                .child(div().pt(px(10.)).child(update_body)),
        );

        // direct cloud
        let mut providers = div().flex().flex_wrap().gap(px(5.));
        for provider in cloud::PROVIDERS {
            let active = self.cloud.provider == provider;
            providers = providers.child(
                div()
                    .px(px(8.))
                    .py(px(4.))
                    .rounded(px(if brass { 0. } else { 999. }))
                    .border_1()
                    .border_color(if active { c(pal.accent) } else { a(pal.line, 0.9) })
                    .bg(if active {
                        if brass {
                            a(pal.accent, 0.10)
                        } else {
                            c(pal.accent_bg)
                        }
                    } else {
                        a(0x000000, 0.0)
                    })
                    .cursor_pointer()
                    .child(self.mono(
                        provider,
                        if brass { 7. } else { 8. },
                        if active { c(pal.accent) } else { c(pal.text_2) },
                    ))
                    .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                        this.select_cloud_provider(provider, cx)
                    })),
            );
        }

        let connected = self.cloud.connected();
        let status = if connected {
            let label = if self.cloud.account_label.is_empty() {
                self.cloud.provider.clone()
            } else {
                self.cloud.account_label.clone()
            };
            format!("CONNECTED · {label}")
        } else {
            "NOT CONNECTED · PASTE A TOKEN BELOW".to_string()
        };
        let help = match self.cloud.provider.as_str() {
            "OneDrive" => {
                "GRAPH EXPLORER TOKEN (1 H) · REFRESH TOKEN + PUBLIC CLIENT ID FOR RENEWAL"
            }
            "Dropbox" => "APP CONSOLE → GENERATED ACCESS TOKEN · LONG-LIVED UNTIL REVOKED",
            _ => "OAUTH 2.0 PLAYGROUND → DRIVE.FILE SCOPE · OR A DESKTOP OAUTH CLIENT",
        };

        let mut cloud_body = div().flex().flex_col().gap(px(8.)).child(providers);
        cloud_body = cloud_body
            .child(self.profile_input(
                ProfileField::CloudAccess,
                "ACCESS TOKEN",
                &self.cloud_access.clone(),
                "paste the provider access token (Ctrl+V works)",
                true,
                window,
                cx,
            ))
            .child(self.profile_input(
                ProfileField::CloudRefresh,
                "REFRESH TOKEN · OPTIONAL",
                &self.cloud_refresh.clone(),
                "for automatic renewal",
                true,
                window,
                cx,
            ))
            .child(
                div()
                    .flex()
                    .gap(px(8.))
                    .child(div().flex_1().child(self.profile_input(
                        ProfileField::CloudClient,
                        "OAUTH CLIENT ID · OPTIONAL",
                        &self.cloud_client.clone(),
                        "needed to renew Google / OneDrive",
                        false,
                        window,
                        cx,
                    )))
                    .child(div().flex_1().child(self.profile_input(
                        ProfileField::CloudSecret,
                        "OAUTH CLIENT SECRET · OPTIONAL",
                        &self.cloud_secret.clone(),
                        "Google renewal needs this",
                        true,
                        window,
                        cx,
                    ))),
            );

        let mut cloud_actions = div().flex().items_center().gap(px(8.)).flex_wrap();
        cloud_actions = cloud_actions
            .child(self.profile_action(if connected { "UPDATE TOKENS" } else { "SAVE TOKENS" }, true, {
                move |this: &mut Self, cx: &mut Context<Self>| this.save_cloud_tokens(cx)
            }, cx))
            .child(self.profile_action("DISCONNECT", false, {
                move |this: &mut Self, cx: &mut Context<Self>| this.disconnect_cloud(cx)
            }, cx));
        if connected {
            cloud_actions = cloud_actions
                .child(self.profile_action("BACK UP TO CLOUD", true, {
                    move |this: &mut Self, cx: &mut Context<Self>| this.cloud_backup_now(cx)
                }, cx))
                .child(self.profile_action("RESTORE FROM CLOUD", false, {
                    move |this: &mut Self, cx: &mut Context<Self>| this.cloud_restore_latest(cx)
                }, cx));
        }
        cloud_body = cloud_body
            .child(cloud_actions)
            .child(self.mono(
                status,
                if brass { 6.5 } else { 7.5 },
                if connected { c(pal.teal) } else { c(pal.text_3) },
            ))
            .child(self.mono(help, if brass { 6. } else { 7. }, c(pal.text_3)));
        if let Some(note) = &self.cloud_note {
            cloud_body = cloud_body.child(self.mono(
                note.clone(),
                if brass { 6.5 } else { 7.5 },
                c(pal.accent),
            ));
        }

        let cloud_card = self
            .panel()
            .p(px(if brass { 18. } else { 20. }))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .child(self.t("Cloud", 15.0, c(pal.text)))
                    .child(self.mono(
                        "DIRECT API SYNC · TOKEN PASTE · NO FOLDER MIRRORING",
                        if brass { 6.5 } else { 7.5 },
                        c(pal.text_3),
                    )),
            )
            .child(div().pt(px(10.)).child(cloud_body));
        col = col.child(cloud_card);

        // backups
        let mut backup_list = div().flex().flex_col().gap(px(5.));
        let snaps = self.snapshots.clone();
        for snapshot in snaps.iter().take(8) {
            let path = snapshot.path.clone();
            backup_list = backup_list.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .px(px(8.))
                    .py(px(6.))
                    .rounded(px(if brass { 0. } else { 8. }))
                    .border_1()
                    .border_color(a(pal.line, 0.85))
                    .child(icons::icon("clock", 11.0, c(pal.text_3)))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .child(self.mono(
                                snapshot.name.clone(),
                                if brass { 7. } else { 8. },
                                c(pal.text),
                            ))
                            .child(self.mono(
                                format!("{} · {}", snapshot.modified, fmt_bytes(snapshot.size)),
                                if brass { 6.5 } else { 7.5 },
                                c(pal.text_3),
                            )),
                    )
                    .child(self.profile_action("RESTORE", false, {
                        let path = path.clone();
                        move |this: &mut Self, cx: &mut Context<Self>| {
                            this.restore_snapshot(path.clone(), cx)
                        }
                    }, cx))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_center()
                            .w(px(22.))
                            .h(px(22.))
                            .rounded(px(if brass { 0. } else { 6. }))
                            .cursor_pointer()
                            .hover(move |s| s.bg(a(pal.plum, 0.12)))
                            .child(icons::icon("x", 9.0, c(pal.text_3)))
                            .on_mouse_down(MouseButton::Left, cx.listener({
                                let path = path.clone();
                                move |this, _, _, cx| this.remove_snapshot(path.clone(), cx)
                            })),
                    ),
            );
        }
        if snaps.is_empty() {
            backup_list = backup_list.child(self.mono(
                "NO SNAPSHOTS YET · MAKE ONE BEFORE THE FIRST RESTORE",
                if brass { 6.5 } else { 7.5 },
                c(pal.text_3),
            ));
        }
        let backups = self
            .panel()
            .p(px(if brass { 18. } else { 20. }))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .child(self.t("Backups", 15.0, c(pal.text)))
                            .child(self.mono(
                                format!(
                                    "{} SNAPSHOTS · {} ON DISK",
                                    self.snapshots.len(),
                                    fmt_bytes(size)
                                ),
                                if brass { 6.5 } else { 7.5 },
                                c(pal.text_3),
                            )),
                    )
                    .child(self.profile_action("SNAPSHOT NOW", true, {
                        move |this: &mut Self, cx: &mut Context<Self>| this.backup_now(cx)
                    }, cx)),
            )
            .child(div().pt(px(10.)).child(backup_list));
        col = col.child(backups);

        // sync
        let mut providers = div().flex().flex_wrap().gap(px(5.));
        for provider in ["Google Drive", "OneDrive", "Dropbox", "WebDAV", "Folder"] {
            let active = self.sync.provider == provider;
            providers = providers.child(
                div()
                    .px(px(8.))
                    .py(px(4.))
                    .rounded(px(if brass { 0. } else { 999. }))
                    .border_1()
                    .border_color(if active { c(pal.accent) } else { a(pal.line, 0.9) })
                    .bg(if active {
                        if brass {
                            a(pal.accent, 0.10)
                        } else {
                            c(pal.accent_bg)
                        }
                    } else {
                        a(0x000000, 0.0)
                    })
                    .cursor_pointer()
                    .child(self.mono(
                        provider,
                        if brass { 7. } else { 8. },
                        if active { c(pal.accent) } else { c(pal.text_2) },
                    ))
                    .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                        this.set_sync_provider(provider, cx)
                    })),
            );
        }

        let mut sync_body = div().flex().flex_col().gap(px(8.)).child(providers);
        if self.sync.provider == "WebDAV" {
            sync_body = sync_body
                .child(self.profile_input(
                    ProfileField::DavUrl,
                    "WEBDAV URL",
                    &self.sync_url.clone(),
                    "https://dav.example.com/lattice",
                    false,
                    window,
                    cx,
                ))
                .child(
                    div()
                        .flex()
                        .gap(px(8.))
                        .child(div().flex_1().child(self.profile_input(
                            ProfileField::DavUser,
                            "USER",
                            &self.sync_user.clone(),
                            "dav user",
                            false,
                            window,
                            cx,
                        )))
                        .child(div().flex_1().child(self.profile_input(
                            ProfileField::DavPass,
                            "PASSWORD",
                            &self.sync_pass.clone(),
                            "dav password",
                            true,
                            window,
                            cx,
                        ))),
                );
        } else {
            sync_body = sync_body
                .child(self.profile_input(
                    ProfileField::SyncFolder,
                    "SYNC FOLDER",
                    &self.sync_folder.clone(),
                    "the provider's desktop folder",
                    false,
                    window,
                    cx,
                ))
                .child(self.mono(
                    "POINT THIS AT THE CLOUD CLIENT'S LOCAL FOLDER",
                    if brass { 6.5 } else { 7.5 },
                    c(pal.text_3),
                ));
        }

        let mut sync_actions = div().flex().items_center().gap(px(8.));
        sync_actions = sync_actions
            .child(self.profile_action("SAVE SETTINGS", false, {
                move |this: &mut Self, cx: &mut Context<Self>| this.save_sync_config(cx)
            }, cx))
            .child(self.profile_action("BACK UP NOW", true, {
                move |this: &mut Self, cx: &mut Context<Self>| this.sync_backup_now(cx)
            }, cx))
            .child(self.profile_action("RESTORE FROM SYNC", false, {
                move |this: &mut Self, cx: &mut Context<Self>| this.sync_restore_latest(cx)
            }, cx));
        sync_body = sync_body.child(sync_actions);
        if let Some(note) = &self.sync_note {
            sync_body = sync_body.child(self.mono(
                note.clone(),
                if brass { 6.5 } else { 7.5 },
                c(pal.teal),
            ));
        }
        if !self.sync.remote_name.is_empty() {
            sync_body = sync_body.child(self.mono(
                format!("LAST REMOTE · {}", self.sync.remote_name),
                if brass { 6.5 } else { 7.5 },
                c(pal.text_3),
            ));
        }

        let sync = self
            .panel()
            .p(px(if brass { 18. } else { 20. }))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .child(self.t("Folder sync", 15.0, c(pal.text)))
                    .child(self.mono(
                        "NO-ACCOUNT FALLBACK · DESKTOP SYNC FOLDERS OR WEBDAV",
                        if brass { 6.5 } else { 7.5 },
                        c(pal.text_3),
                    )),
            )
            .child(div().pt(px(10.)).child(sync_body));
        col = col.child(sync);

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

    fn profile_input(
        &self,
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
        let shown = if secret {
            let chars: Vec<char> = value.chars().collect();
            if chars.len() > 28 {
                let head: String = chars[..6].iter().collect();
                let tail: String = chars[chars.len() - 4..].iter().collect();
                format!("{head}…{tail}")
            } else {
                "•".repeat(chars.len())
            }
        } else {
            value.to_string()
        };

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
                    .track_focus(&handle)
                    .child(
                        div()
                            .flex_1()
                            .overflow_hidden()
                            .text_size(px(if brass { 10.5 } else { 11.5 }))
                            .text_color(if shown.is_empty() {
                                c(pal.text_3)
                            } else {
                                c(pal.text)
                            })
                            .child(if shown.is_empty() {
                                placeholder.to_string()
                            } else {
                                shown
                            }),
                    )
                    .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, window, cx| {
                        this.profile_goto(field, window, cx)
                    }))
                    .on_key_down(cx.listener(move |this, ev: &KeyDownEvent, window, cx| {
                        this.profile_key(field, ev, window, cx)
                    })),
            )
            .into_any_element()
    }

    fn profile_action(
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

fn fmt_bytes(bytes: u64) -> String {
    if bytes > 1024 * 1024 {
        format!("{:.1} MB", bytes as f64 / (1024.0 * 1024.0))
    } else if bytes > 1024 {
        format!("{:.0} KB", bytes as f64 / 1024.0)
    } else {
        format!("{bytes} B")
    }
}
