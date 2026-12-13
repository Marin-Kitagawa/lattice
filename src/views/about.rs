//! About: the mark, the version, updates and where the project lives.

use crate::state::*;
use crate::theme::c;
use crate::update;
use crate::views::profile::fmt_bytes;
use gpui_kit::prelude::*;
use gpui_kit::*;

impl Lattice {
    pub(crate) fn view_about(
        &mut self,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        let mut col = div().flex().flex_col().gap(px(16.));
        col = col.child(self.section_title(
            "about",
            "Lattice, quietly.",
            "native Rust · GPUI · one SQLite file".to_string(),
        ));

        col = col.child(
            self.panel()
                .p(px(if brass { 18. } else { 20. }))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(16.))
                        .child(img(self.logo.clone()).w(px(84.)).h(px(84.)))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .child(self.t("Lattice", 26.0, c(pal.text)))
                                .child(self.mono(
                                    format!("VERSION {}", update::VERSION),
                                    if brass { 7. } else { 8. },
                                    c(pal.accent),
                                ))
                                .child(self.t(
                                    "A local-first desk for tasks, habits, reading and feelings.",
                                    11.0,
                                    c(pal.text_2),
                                )),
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

        let links = [
            ("GITHUB", "github.com/Marin-Kitagawa/lattice"),
            ("READING → EXTENSIONS", "extensions/README.md"),
            ("ANDROID", "README-ANDROID.md"),
        ];
        let mut link_col = div().flex().flex_col().gap(px(5.));
        for (label, value) in links {
            link_col = link_col.child(
                div()
                    .flex()
                    .items_baseline()
                    .gap(px(10.))
                    .child(self.mono(label, if brass { 6.5 } else { 7.5 }, c(pal.text_3)))
                    .child(self.mono(value, if brass { 7. } else { 8. }, c(pal.text_2))),
            );
        }
        col = col.child(
            self.panel()
                .p(px(if brass { 18. } else { 20. }))
                .child(self.t("Where things live", 14.0, c(pal.text)))
                .child(
                    div()
                        .pt(px(8.))
                        .child(link_col),
                )
                .child(self.mono(
                    "BUILT WITH GPUI · GPUI-KIT · BRICOLAGE GROTESQUE · INSTRUMENT SERIF · DM MONO",
                    if brass { 6. } else { 7. },
                    c(pal.text_3),
                )),
        );
        col.into_any_element()
    }
}
