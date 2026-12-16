//! Sync: cloud accounts, snapshots and the no-account folder fallback.

use crate::cloud;
use crate::icons;
use crate::state::*;
use crate::theme::{a, c};
use crate::views::profile::fmt_bytes;
use gpui_kit::prelude::*;
use gpui_kit::*;

impl Lattice {
    pub(crate) fn view_sync(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        if self.account.is_none() {
            return div().into_any_element();
        }
        let size = self.db.db_size();
        let mut col = div().flex().flex_col().gap(px(16.));
        col = col.child(self.section_title(
            "the sync",
            "A copy, wherever you keep it.",
            "direct cloud · snapshots · folder and WebDAV fallback".to_string(),
        ));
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
                    .child(self.profile_action("CHECK", false, {
                        let path = path.clone();
                        move |this: &mut Self, cx: &mut Context<Self>| {
                            this.verify_snapshot_at(path.clone(), cx)
                        }
                    }, cx))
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
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .flex_wrap()
                            .gap(px(6.))
                            .child(self.profile_action("CHECK LIVE", false, {
                                move |this: &mut Self, cx: &mut Context<Self>| {
                                    this.verify_live_database(cx)
                                }
                            }, cx))
                            .child(self.profile_action("VERIFY LATEST", false, {
                                move |this: &mut Self, cx: &mut Context<Self>| {
                                    this.verify_latest_snapshot(cx)
                                }
                            }, cx))
                            .child(self.profile_action("KEEP 8", false, {
                                move |this: &mut Self, cx: &mut Context<Self>| {
                                    this.rotate_snapshots(cx)
                                }
                            }, cx))
                            .child(self.profile_action("SNAPSHOT NOW", true, {
                                move |this: &mut Self, cx: &mut Context<Self>| this.backup_now(cx)
                            }, cx)),
                    ),
            )
            .child(div().pt(px(10.)).child(backup_list))
            .child(
                div()
                    .flex()
                    .items_center()
                    .flex_wrap()
                    .gap(px(6.))
                    .pt(px(10.))
                    .mt(px(8.))
                    .border_t_1()
                    .border_color(a(pal.line, 0.7))
                    .child(self.mono(
                        "PORTABLE ARCHIVE",
                        if brass { 6.4 } else { 7.2 },
                        c(pal.text_3),
                    ))
                    .child(self.profile_action("EXPORT ARCHIVE", false, {
                        move |this: &mut Self, cx: &mut Context<Self>| this.export_archive(cx)
                    }, cx))
                    .child(self.profile_action("IMPORT LATEST", false, {
                        move |this: &mut Self, cx: &mut Context<Self>| {
                            this.import_latest_archive(cx)
                        }
                    }, cx))
                    .child(self.profile_action("REPAIR DATABASE", false, {
                        move |this: &mut Self, cx: &mut Context<Self>| this.repair_database(cx)
                    }, cx)),
            );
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
        col.into_any_element()
    }
}
