//! The window shell: sidebar, top bar, right rail, status panel and toasts.

use gpui_kit::prelude::*;
use crate::charts;
use chrono::Datelike;
use crate::icons;
use crate::model::*;
use crate::state::*;
use crate::text_input::{TextCallbacks, TextField};
use crate::theme::{a, c, Palette};
use gpui_kit::component::Icon;
use gpui_kit::*;

pub(crate) const SIDEBAR_ORGANICO: f32 = 254.0;
pub(crate) const SIDEBAR_BRASS: f32 = 240.0;
pub(crate) const RAIL_ORGANICO: f32 = 344.0;
pub(crate) const RAIL_BRASS: f32 = 352.0;

impl Lattice {
    // ------------------------------------------------------ visual vocabulary

    pub(crate) fn sans(&self) -> SharedString {
        self.pal().sans.into()
    }

    pub(crate) fn serif(&self) -> SharedString {
        self.pal().serif.into()
    }

    pub(crate) fn mono_font(&self) -> SharedString {
        self.pal().mono.into()
    }

    /// Ligature-rich code font used for fenced code blocks in notes.
    pub(crate) fn code_font(&self) -> SharedString {
        "FiraCode Nerd Font".into()
    }

    pub(crate) fn t(&self, value: impl Into<SharedString>, size: f32, color: Hsla) -> Div {
        div()
            .text_size(px(size))
            .text_color(color)
            .child(value.into())
    }

    pub(crate) fn mono(&self, value: impl Into<SharedString>, size: f32, color: Hsla) -> Div {
        self.t(value, size, color).font_family(self.mono_font())
    }

    pub(crate) fn card(&self) -> Div {
        let pal = self.pal();
        let card = div()
            .relative()
            .flex_shrink_0()
            .bg(c(pal.surface))
            .border_1()
            .border_color(c(pal.line))
            .rounded(px(pal.radius));
        if pal.diamond {
            card.child(
                div()
                    .absolute()
                    .top(px(0.))
                    .left(px(0.))
                    .w(px(26.))
                    .h(px(1.))
                    .bg(c(pal.accent)),
            )
        } else {
            card.shadow(pal.soft_shadow())
        }
    }

    pub(crate) fn panel(&self) -> Div {
        let pal = self.pal();
        let radius = if pal.diamond { 2.0 } else { 26.0 };
        let panel = div()
            .relative()
            .bg(c(pal.surface))
            .border_1()
            .border_color(c(pal.line))
            .rounded(px(radius))
            .overflow_hidden();
        if pal.diamond {
            panel
        } else {
            panel.shadow(pal.lift_shadow())
        }
    }

    pub(crate) fn chip(&self, active: bool, label: &'static str) -> Div {
        let pal = self.pal();
        let base = div()
            .px(px(10.))
            .py(px(3.))
            .rounded(px(if pal.diamond { 1.0 } else { 999.0 }))
            .text_size(px(if pal.diamond { 9.0 } else { 10.5 }))
            .font_family(if pal.diamond {
                self.mono_font()
            } else {
                self.sans()
            })
            .child(label);
        if active {
            if pal.diamond {
                base.text_color(c(pal.accent_2))
                    .border_b_1()
                    .border_color(c(pal.accent))
            } else {
                base.bg(c(pal.surface))
                    .text_color(c(pal.text))
                    .shadow(vec![bs(px(0.), px(1.), px(3.), px(0.), a(pal.shadow, 0.12))])
            }
        } else if pal.diamond {
            base.text_color(c(pal.text_3))
        } else {
            base.text_color(c(pal.text_3))
        }
    }

    pub(crate) fn icon_button(&self, name: &'static str, cx: &mut Context<Self>) -> Div {
        let pal = self.pal();
        let skin_tone = c(pal.text_2);
        let hover_tone = c(pal.text);
        let radius = if pal.diamond { 1.0 } else { 999.0 };
        let size = if pal.diamond { 32.0 } else { 36.0 };
        div()
            .flex()
            .flex_shrink_0()
            .items_center()
            .justify_center()
            .w(px(size))
            .h(px(size))
            .rounded(px(radius))
            .border_1()
            .border_color(c(pal.line))
            .bg(if pal.diamond {
                a(0x000000, 0.0)
            } else {
                c(pal.surface)
            })
            .child(icons::icon(name, 15.0, skin_tone))
            .cursor_pointer()
            .hover(move |s| s.border_color(c(pal.line_2)).text_color(hover_tone))
            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                this.flash("Shortcuts: type, then Enter", cx);
            }))
    }

    pub(crate) fn progress_bar(&self, pct: f32, width: f32, height: f32, tone: Hsla) -> Div {
        let pal = self.pal();
        let radius = if pal.diamond { 0.0 } else { 99.0 };
        div()
            .flex()
            .items_center()
            .w(px(width))
            .h(px(height))
            .bg(c(pal.surface_2))
            .rounded(px(radius))
            .overflow_hidden()
            .child(
                div()
                    .h_full()
                    .w(relative(pct.clamp(0.0, 1.0)))
                    .bg(tone)
                    .rounded(px(radius)),
            )
    }

    // ---------------------------------------------------------------- badges

    pub(crate) fn status_badge(&self, status: Status, size: f32) -> Div {
        let pal = self.pal();
        let (tone, tint) = status_tone(&pal, status);
        let font = self.mono_font();
        let glyph = status.glyph().to_string();
        let custom_icon = status
            .custom_id()
            .and_then(crate::model::custom_status_def)
            .map(|def| def.icon)
            .filter(|icon| !icon.trim().is_empty());

        if pal.diamond {
            let mut badge = div()
                .relative()
                .flex_shrink_0()
                .w(px(size))
                .h(px(size))
                .child(div().absolute().size_full().child(diamond(
                    size,
                    tint,
                    tone,
                )));
            badge = if let Some(icon_name) = custom_icon.clone() {
                badge.child(
                    div()
                        .absolute()
                        .size_full()
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(crate::icons::icon(&icon_name, size * 0.58, tone)),
                )
            } else {
                badge.child(
                    div()
                        .absolute()
                        .size_full()
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_size(px(size * 0.4))
                        .font_family(font)
                        .text_color(tone)
                        .child(glyph),
                )
            };
            badge
        } else {
            let solid = matches!(status, Status::Done);
            let bg = if solid { tone } else { tint };
            let fg = if solid { c(pal.bg) } else { tone };
            let radius = size * 0.46;
            let badge = div()
                .flex_shrink_0()
                .flex()
                .items_center()
                .justify_center()
                .w(px(size))
                .h(px(size))
                .bg(bg)
                .border_1()
                .border_color(if solid { tone } else { a(pal.line_2, 0.9) })
                .rounded(px(radius))
                .text_size(px(size * 0.44))
                .font_family(self.mono_font())
                .text_color(fg);
            if let Some(icon_name) = custom_icon {
                badge.child(crate::icons::icon(&icon_name, size * 0.62, fg))
            } else {
                badge.child(glyph)
            }
        }
    }

    // ------------------------------------------------------------------ shell

    pub(crate) fn shell(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let pal = self.pal();
        let sidebar_w = if pal.diamond {
            SIDEBAR_BRASS
        } else {
            SIDEBAR_ORGANICO
        };
        let rail_w = if pal.diamond {
            RAIL_BRASS
        } else {
            RAIL_ORGANICO
        };

        let sidebar = self.sidebar(cx);
        let main = self.main_column(window, cx);
        let rail = self.rail(cx);

        let mut root = div()
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .bg(c(pal.bg))
            .text_color(c(pal.text))
            .font_family(self.sans());
        root = root.child(div().absolute().size_full().child(self.wash()));
        root = root.child(self.titlebar(window, cx));
        root = root.child(
            div()
                .relative()
                .flex_1()
                .min_h(px(0.))
                .w_full()
                .flex()
                .flex_row()
                .items_stretch()
                .child(div().w(px(sidebar_w)).h_full().flex_shrink_0().child(sidebar))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .h_full()
                        .child(main),
                )
                .child(div().w(px(rail_w)).h_full().flex_shrink_0().child(rail)),
        );

        let mut root = root;
        if self.notifications_open {
            root = root.child(self.notifications_overlay(window, cx));
        }
        if self.view == Page::Habits && self.habit_calendar_picker_open {
            root = root.child(self.habit_date_picker_overlay(window, cx));
        }
        if self.status_form.is_some() {
            root = root.child(self.status_modal(window, cx));
        }
        if self.category_form.is_some() {
            root = root.child(self.category_modal(window, cx));
        }
        if self.habit_editor.is_some() {
            root = root.child(self.habit_editor_modal(window, cx));
        }
        if self.avatar_crop.is_some() {
            root = root.child(self.avatar_crop_modal(window, cx));
        }
        if self.mood_editor.is_some() {
            root = root.child(self.mood_editor_modal(window, cx));
        }
        if self.column_edit.is_some() {
            root = root.child(self.column_editor(window, cx));
        }
        if self.editor.is_some() {
            root = root.child(self.task_editor(window, cx));
        }
        if self.palette_open {
            root = root.child(self.palette_overlay(window, cx));
        }
        if self.quick_capture_open {
            root = root.child(self.quick_capture_overlay(window, cx));
        }
        if self.shortcuts_open {
            root = root.child(self.shortcuts_overlay(window, cx));
        }
        if self.review_open {
            root = root.child(self.review_overlay(window, cx));
        }
        if self.automations_open {
            root = root.child(self.automations_overlay(window, cx));
        }
        if let Some(toast) = &self.toast {
            root = root.child(self.toast_view(toast.clone()));
        }
        root.into_any_element()
    }

    // ---------------------------------------------------------------- titlebar

    pub(crate) fn titlebar(&mut self, _window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        let h = if brass { 32. } else { 30. };

        let mark = div()
            .flex()
            .items_center()
            .justify_center()
            .w(px(if brass { 13. } else { 14. }))
            .h(px(if brass { 13. } else { 14. }))
            .rounded(px(if brass { 0. } else { 4. }))
            .bg(if brass { c(pal.accent) } else { c(pal.accent) })
            .child(
                div()
                    .w(px(if brass { 4. } else { 5. }))
                    .h(px(if brass { 4. } else { 5. }))
                    .rounded(px(if brass { 0. } else { 2. }))
                    .bg(c(pal.bg)),
            );

        let dragging = div()
            .flex()
            .flex_1()
            .items_center()
            .gap(px(8.))
            .h_full()
            .pl(px(if brass { 18. } else { 14. }))
            .child(mark)
            .child(self.mono(
                if brass { "LATTICE" } else { "Lattice" },
                if brass { 7.5 } else { 8.5 },
                c(pal.text_3),
            ))
            .on_mouse_down(MouseButton::Left, cx.listener(|_, _, window, _| {
                window.start_window_move();
            }));

        let control = |glyph: &'static str, tone: Hsla| {
            div()
                .flex()
                .items_center()
                .justify_center()
                .w(px(28.))
                .h(px(22.))
                .rounded(px(if brass { 0. } else { 7. }))
                .cursor_pointer()
                .hover(move |s| s.bg(tone.opacity(0.10)))
                .child(self.mono(glyph, 9.0, tone))
        };

        let controls = div()
            .flex()
            .items_center()
            .gap(px(2.))
            .pr(px(if brass { 12. } else { 8. }))
            .child(control("–", c(pal.text_3)).on_mouse_down(
                MouseButton::Left,
                cx.listener(|_, _, window, _| window.minimize_window()),
            ))
            .child(control("▢", c(pal.text_3)).on_mouse_down(
                MouseButton::Left,
                cx.listener(|_, _, window, _| crate::toggle_window_zoom(window)),
            ))
            .child(control("✕", c(pal.text_2)).on_mouse_down(
                MouseButton::Left,
                cx.listener(|_, _, window, cx| {
                    window.remove_window();
                    cx.notify();
                }),
            ));

        div()
            .flex()
            .items_center()
            .w_full()
            .h(px(h))
            .flex_shrink_0()
            .bg(if brass {
                a(pal.surface, 0.30)
            } else {
                a(pal.surface, 0.55)
            })
            .border_b_1()
            .border_color(if brass {
                c(pal.line)
            } else {
                a(pal.line, 0.65)
            })
            .child(dragging)
            .child(controls)
            .into_any_element()
    }

    pub(crate) fn wash(&self) -> impl IntoElement {
        let pal = self.pal();
        let accent = c(pal.accent);
        let olive = c(pal.olive);
        let blue = c(pal.blue);
        let strength = if pal.diamond { 1.5 } else { 1.0 };
        canvas(
            move |_, _, _| (),
            move |bounds, _, window, _| {
                let w = bounds.size.width.as_f32();
                let h = bounds.size.height.as_f32();
                let ox = bounds.origin.x.as_f32();
                let oy = bounds.origin.y.as_f32();
                glow(window, ox + w * 0.06, oy - h * 0.04, w * 0.46, accent, 0.055 * strength);
                glow(window, ox + w * 0.96, oy + h * 0.02, w * 0.42, olive, 0.05 * strength);
                glow(window, ox + w * 0.54, oy + h * 1.06, w * 0.5, blue, 0.04 * strength);
            },
        )
    }

    // --------------------------------------------------------------- sidebar

    fn sidebar(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;

        let mut col = div()
            .flex()
            .flex_col()
            .size_full()
            .bg(if brass {
                a(pal.surface, 0.35)
            } else {
                a(0x000000, 0.0)
            });

        if brass {
            col = col.border_r_1().border_color(c(pal.line));
        }

        let brand = self.brand(cx);
        col = col.child(brand);

        // nav
        let mut nav = div().flex().flex_col().gap(px(2.)).px(px(if brass { 0. } else { 14. }));
        if brass {
            nav = nav
                .pt(px(18.))
                .pb(px(18.))
                .border_b_1()
                .border_color(c(pal.line));
        } else {
            nav = nav.pt(px(0.)).pb(px(14.));
        }
        for view in Page::ALL {
            nav = nav.child(self.nav_item(view, cx));
        }
        col = col.child(nav);
        col.into_any_element()
    }

    fn brand(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        if brass {
            div()
                .flex()
                .flex_col()
                .px(px(22.))
                .pt(px(26.))
                .pb(px(22.))
                .border_b_1()
                .border_color(c(pal.line))
                .child(
                    img(self.logo.clone())
                        .w(px(46.))
                        .h(px(46.))
                        .mb(px(10.)),
                )
                .child(
                    self.t("Lattice", 24.0, c(pal.text))
                        .font_family(self.serif())
                        .font_weight(FontWeight::NORMAL)
                        .line_height(px(26.)),
                )
                .child(self.mono("private ledger", 7.5, c(pal.accent_dim)).mt(px(6.)))
                .into_any_element()
        } else {
            div()
                .flex()
                .items_center()
                .gap(px(10.))
                .px(px(26.))
                .pt(px(26.))
                .pb(px(24.))
                .child(
                    img(self.logo.clone())
                        .w(px(40.))
                        .h(px(40.)),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .child(
                            self.t("Lattice", 17.0, c(pal.text))
                                .font_weight(FontWeight::SEMIBOLD)
                                .line_height(px(19.)),
                        )
                        .child(self.mono("grow gently", 8.5, c(pal.text_3))),
                )
                .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| this.toggle_skin(cx)))
                .cursor_pointer()
                .into_any_element()
        }
    }

    fn nav_item(&mut self, view: Page, cx: &mut Context<Self>) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        let active = self.view == view;
        let count = match view {
            Page::Overview => self.open_count(),
            Page::Today => self.open_count(),
            Page::Tasks => self.scope_count(),
            Page::Board => self.scope_count(),
            Page::Habits => self.root_habit_count(),
            Page::Mood => self.moods.len(),
            Page::Reading => self.reading_items.len(),
            Page::Journeys => self.journeys.len(),
            Page::Insights => 0,
            Page::Categories => self.categories.len(),
            Page::Statuses => crate::model::Status::all_with_custom().len(),
            Page::Structure => self.profiles.len() + self.workspaces.len() + self.projects.len(),
            Page::Trash => self.trash.len(),
            Page::Profile => 0,
            Page::Sync => 0,
            Page::Settings => 0,
            Page::About => 0,
        };
        let count_label = if count == 0 {
            "—".to_string()
        } else {
            count.to_string()
        };

        let icon_color = if active {
            if brass {
                c(pal.accent)
            } else {
                c(pal.bg)
            }
        } else {
            c(pal.text_2)
        };
        let text_color = if active {
            if brass {
                c(pal.accent_2)
            } else {
                c(pal.bg)
            }
        } else {
            c(pal.text_2)
        };

        let mut row = div()
            .relative()
            .flex()
            .items_center()
            .gap(px(if brass { 11. } else { 10. }))
            .h(px(if brass { 31. } else { 33. }))
            .px(px(if brass { 22. } else { 12. }))
            .rounded(px(if brass { 0. } else { 999. }))
            .cursor_pointer()
            .child(icons::icon(view.icon(), if brass { 15. } else { 16. }, icon_color))
            .child(
                self.t(view.label(), if brass { 12.5 } else { 13. }, text_color)
                    .font_weight(if active {
                        FontWeight::MEDIUM
                    } else {
                        FontWeight::NORMAL
                    }),
            )
            .child(
                div().flex_1().child(
                    self.mono(count_label, if brass { 8.5 } else { 9.0 }, if active {
                        if brass {
                            c(pal.accent_dim)
                        } else {
                            a(pal.bg, 0.72)
                        }
                    } else {
                        c(pal.text_3)
                    })
                    .text_align(TextAlign::Right),
                ),
            );

        if active {
            if brass {
                row = row
                    .bg(a(pal.accent, 0.04))
                    .child(
                        div()
                            .absolute()
                            .left(px(0.))
                            .top(px(7.))
                            .bottom(px(7.))
                            .w(px(1.))
                            .bg(c(pal.accent)),
                    );
            } else {
                row = row.bg(c(pal.text)).shadow(vec![bs(
                    px(0.),
                    px(8.),
                    px(18.),
                    px(-12.),
                    a(pal.shadow, 0.5),
                )]);
            }
        } else if brass {
            row = row.hover(move |s| s.bg(a(pal.accent, 0.035)));
        } else {
            row = row.hover(move |s| s.bg(a(0xFFFFFF, 0.6)));
        }

        row.on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| this.go(view, cx)))
            .into_any_element()
    }

    /// Profiles, workspaces and projects, stacked as the app's spine.
    fn org_block(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;

        let mut org = div().flex().flex_col();
        if brass {
            org = org.px(px(22.)).pt(px(18.)).pb(px(16.));
        } else {
            org = org.px(px(20.)).pt(px(2.)).pb(px(14.));
        }

        // profiles
        org = org.child(
            div()
                .pb(px(7.))
                .child(self.org_caption("Profile", OrgKind::Profile, cx)),
        );
        let mut chips = div().flex().gap(px(5.));
        for profile in self.profiles.clone() {
            let active = self.active_profile == Some(profile.id);
            let tone = crate::theme::tone_color(&pal, &profile.tone);
            let mut chip = div()
                .flex()
                .items_center()
                .gap(px(6.))
                .px(px(if brass { 8. } else { 9. }))
                .py(px(if brass { 4. } else { 5. }))
                .rounded(px(if brass { 0. } else { 999. }))
                .border_1()
                .border_color(if active {
                    if brass {
                        c(pal.accent)
                    } else {
                        c(pal.text)
                    }
                } else {
                    a(pal.line, 0.9)
                })
                .bg(if active {
                    if brass {
                        a(pal.accent, 0.10)
                    } else {
                        c(pal.text)
                    }
                } else {
                    a(0x000000, 0.0)
                })
                .cursor_pointer()
                .child(
                    div()
                        .w(px(5.))
                        .h(px(5.))
                        .rounded(px(2.5))
                        .bg(if active && !brass { c(pal.bg) } else { tone }),
                )
                .child(
                    div()
                        .text_size(px(if brass { 9.5 } else { 11. }))
                        .font_family(if brass { self.mono_font() } else { self.sans() })
                        .text_color(if active {
                            if brass {
                                c(pal.accent_2)
                            } else {
                                c(pal.bg)
                            }
                        } else {
                            c(pal.text_2)
                        })
                        .child(profile.name.clone()),
                );
            if !active {
                chip = chip.hover(move |s| s.border_color(c(pal.line_2)));
            }
            let id = profile.id;
            chips = chips.child(chip.on_mouse_down(MouseButton::Left, cx.listener(
                move |this, _, _, cx| this.switch_profile(id, cx),
            )));
        }
        org = org.child(chips);

        // workspaces
        org = org.child(
            div()
                .pt(px(14.))
                .pb(px(6.))
                .child(self.org_caption("Workspace", OrgKind::Workspace, cx)),
        );
        let mut spaces = div().flex().flex_col().gap(px(1.));
        for ws in self.profile_workspaces() {
            let active = self.active_workspace_id() == Some(ws.id);
            let project_count = self
                .projects
                .iter()
                .filter(|p| p.workspace_ids.contains(&ws.id))
                .count();
            let mut row = div()
                .flex()
                .items_center()
                .gap(px(7.))
                .py(px(if brass { 3.5 } else { 4. }))
                .px(px(if brass { 0. } else { 6. }))
                .rounded(px(if brass { 0. } else { 7. }))
                .cursor_pointer()
                .child(
                    div()
                        .w(px(if active { 3. } else { 2. }))
                        .h(px(11.))
                        .bg(if active { c(pal.accent) } else { a(pal.line_2, 0.8) }),
                )
                .child(
                    div()
                        .flex_1()
                        .text_size(px(if brass { 12. } else { 12.5 }))
                        .font_family(self.sans())
                        .text_color(if active { c(pal.text) } else { c(pal.text_2) })
                        .child(ws.name.clone()),
                )
                .child(self.mono(
                    project_count.to_string(),
                    if brass { 8. } else { 8.5 },
                    c(pal.text_3),
                ));
            if !active {
                row = row.hover(move |s| {
                    if brass {
                        s.bg(a(pal.text, 0.045))
                    } else {
                        s.bg(a(0xFFFFFF, 0.4))
                    }
                });
            }
            let id = ws.id;
            spaces = spaces.child(row.on_mouse_down(MouseButton::Left, cx.listener(
                move |this, _, _, cx| this.switch_workspace(id, cx),
            )));
        }
        org = org.child(spaces);

        // projects
        org = org.child(
            div()
                .pt(px(14.))
                .pb(px(7.))
                .child(self.org_caption("Projects", OrgKind::Project, cx)),
        );
        let mut projects = div().flex().flex_col().gap(px(1.));
        let all_active = self.project_filter.is_none();
        let total: usize = self
            .workspace_projects()
            .iter()
            .map(|p| self.project_task_count(p.id))
            .sum();
        let mut all_row = div()
            .flex()
            .items_center()
            .gap(px(8.))
            .py(px(if brass { 4. } else { 5. }))
            .px(px(if brass { 0. } else { 8. }))
            .rounded(px(if brass { 0. } else { 8. }))
            .cursor_pointer()
            .child(
                div()
                    .w(px(6.))
                    .h(px(6.))
                    .rounded(px(3.))
                    .bg(if all_active { c(pal.text) } else { a(pal.line_2, 0.9) }),
            )
            .child(
                div()
                    .flex_1()
                    .text_size(px(if brass { 11.5 } else { 12. }))
                    .font_family(self.sans())
                    .text_color(if all_active { c(pal.text) } else { c(pal.text_2) })
                    .child("Everything"),
            )
            .child(self.mono(
                total.to_string(),
                if brass { 8. } else { 8.5 },
                c(pal.text_3),
            ));
        if !all_active {
            all_row = all_row.hover(move |s| {
                if brass {
                    s.bg(a(pal.text, 0.045))
                } else {
                    s.bg(a(0xFFFFFF, 0.4))
                }
            });
        }
        projects = projects.child(all_row.on_mouse_down(MouseButton::Left, cx.listener(
            |this, _, _, cx| this.filter_project(None, cx),
        )));
        for project in self.workspace_projects() {
            let count = self.project_task_count(project.id);
            projects = projects.child(self.project_row(project, count, cx));
        }
        org = org.child(projects);

        org.into_any_element()
    }

    fn org_caption(
        &mut self,
        text: &'static str,
        kind: OrgKind,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        div()
            .flex()
            .items_center()
            .justify_between()
            .w_full()
            .child(self.mono(text, if brass { 7.5 } else { 9.0 }, c(pal.text_3)))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .w(px(16.))
                    .h(px(16.))
                    .rounded(px(if brass { 0. } else { 5. }))
                    .cursor_pointer()
                    .hover(move |s| s.bg(a(pal.text, 0.07)))
                    .child(icons::icon("plus", 9.0, a(pal.text_3, 0.85)))
                    .on_mouse_down(MouseButton::Left, cx.listener(
                        move |this, _, window, cx| {
                            this.view = Page::Structure;
                            this.begin_create(kind, window, cx);
                        },
                    )),
            )
            .into_any_element()
    }

    fn project_row(&mut self, project: Project, count: usize, cx: &mut Context<Self>) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        let name = project.name.clone();
        let tone = crate::theme::tone_color(&pal, &project.tone);
        let active = self.project_filter == Some(project.id);

        let mark = if brass {
            div()
                .relative()
                .w(px(7.))
                .h(px(7.))
                .child(div().absolute().size_full().child(diamond(7.0, tone, tone)))
        } else {
            div().w(px(9.)).h(px(9.)).bg(tone).rounded(px(4.5))
        };

        let mut row = div()
            .flex()
            .items_center()
            .gap(px(9.))
            .px(px(if brass { 0. } else { 8. }))
            .py(px(if brass { 5. } else { 7. }))
            .rounded(px(if brass { 0. } else { 10. }))
            .cursor_pointer()
            .child(mark)
            .child(self.t(name, if brass { 12. } else { 12.5 }, if active {
                c(pal.text)
            } else {
                c(pal.text_2)
            }))
            .child(
                div()
                    .flex_1()
                    .child(self.mono(count.to_string(), 8.5, c(pal.text_3)).text_align(TextAlign::Right)),
            );

        if active {
            row = row.bg(if brass {
                a(pal.accent, 0.05)
            } else {
                a(0xFFFFFF, 0.55)
            });
        } else {
            row = row.hover(move |s| {
                if brass {
                    s.bg(a(pal.text, 0.045))
                } else {
                    s.bg(a(0xFFFFFF, 0.45))
                }
            });
        }

        let id = project.id;
        row.on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| {
            let next = if this.project_filter == Some(id) { None } else { Some(id) };
            this.filter_project(next, cx);
        }))
        .into_any_element()
    }

    fn sidebar_footer(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        let rhythm = self.rhythm_days();
        let pct = rhythm as f32 / 30.0;

        let inner = if brass {
            let quote = div()
                .flex()
                .flex_col()
                .gap(px(2.))
                .border_l_1()
                .border_color(c(pal.accent_dim))
                .pl(px(12.))
                .text_size(px(13.))
                .line_height(px(20.))
                .font_family(self.serif())
                .italic()
                .text_color(c(pal.text_3))
                .child("“The day is a page.")
                .child("Write only what you")
                .child("would read again.”");
            div().flex().flex_col().gap(px(16.)).px(px(22.)).pt(px(8.)).pb(px(22.)).child(quote)
        } else {
            let card = self
                .card()
                .px(px(12.))
                .py(px(9.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(self.mono("KEPT RHYTHM", 7.5, c(pal.text_3)))
                        .child(self.mono(
                            format!(
                                "{rhythm}/30 · {}%",
                                (pct * 100.0).round() as i64
                            ),
                            if pct >= 0.8 { 7.5 } else { 7.5 },
                            c(pal.olive),
                        )),
                )
                .child(
                    div()
                        .mt(px(6.))
                        .h(px(3.))
                        .w_full()
                        .rounded(px(999.))
                        .bg(c(pal.olive_soft))
                        .child(
                            div()
                                .h_full()
                                .w(relative(pct.clamp(0.0, 1.0)))
                                .rounded(px(999.))
                                .bg(c(pal.olive)),
                        ),
                );
            div().flex().flex_col().gap(px(9.)).px(px(20.)).pt(px(10.)).pb(px(12.)).child(card)
        };

        let switch = div()
            .flex()
            .items_center()
            .justify_center()
            .gap(px(8.))
            .h(px(if brass { 32. } else { 34. }))
            .rounded(px(if brass { 1. } else { 999. }))
            .border_1()
            .border_color(if brass {
                c(pal.accent_dim)
            } else {
                c(pal.line_2)
            })
            .bg(if brass {
                a(0x000000, 0.0)
            } else {
                a(pal.surface, 0.65)
            })
            .cursor_pointer()
            .child(icons::icon(
                if brass { "sun" } else { "moon" },
                13.0,
                if brass {
                    c(pal.accent_2)
                } else {
                    c(pal.text_2)
                },
            ))
            .child(
                self.t(
                    if brass { "Organico" } else { "Midnight Brass" },
                    if brass { 10.0 } else { 11.0 },
                    if brass {
                        c(pal.accent_2)
                    } else {
                        c(pal.text_2)
                    },
                )
                .font_weight(FontWeight::MEDIUM),
            );

        let switch = div()
            .px(px(if brass { 22. } else { 20. }))
            .pb(px(if brass { 18. } else { 14. }))
            .child(switch)
            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| this.toggle_skin(cx)));

        let account_row = self.account_card(cx);

        div()
            .flex()
            .flex_col()
            .gap(px(if brass { 14. } else { 10. }))
            .child(inner)
            .child(account_row)
            .child(switch)
            .into_any_element()
    }

    fn account_card(&mut self, cx: &mut Context<Self>) -> AnyElement {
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
        let initial = name
            .chars()
            .next()
            .unwrap_or('?')
            .to_uppercase()
            .to_string();

        div()
            .flex()
            .items_center()
            .gap(px(9.))
            .mx(px(if brass { 22. } else { 20. }))
            .px(px(if brass { 10. } else { 8. }))
            .py(px(if brass { 8. } else { 7. }))
            .rounded(px(if brass { 0. } else { 12. }))
            .border_1()
            .border_color(if brass {
                c(pal.line)
            } else {
                a(pal.line, 0.8)
            })
            .bg(if brass {
                a(0xFFFFFF, 0.012)
            } else {
                a(pal.surface, 0.55)
            })
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .flex_shrink_0()
                    .w(px(26.))
                    .h(px(26.))
                    .rounded(px(if self.avatar_shape == "circle" {
                        13.
                    } else if brass {
                        0.
                    } else {
                        9.
                    }))
                    .overflow_hidden()
                    .bg(c(pal.accent))
                    .font_family(self.mono_font())
                    .text_size(px(10.5))
                    .text_color(c(pal.on_accent))
                    .child(if let Some(path) = self.account_avatar.clone() {
                        img(path)
                            .w(px(26.))
                            .h(px(26.))
                            .rounded(px(if self.avatar_shape == "circle" {
                                13.
                            } else {
                                9.
                            }))
                            .into_any_element()
                    } else {
                        div().child(initial).into_any_element()
                    })
                    .cursor_pointer()
                    .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                        this.open_profile(cx)
                    })),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w(px(0.))
                    .child(
                        self.t(name, if brass { 10.5 } else { 11.5 }, c(pal.text))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child(self.mono(email, if brass { 6.5 } else { 7.5 }, c(pal.text_3)))
                    .cursor_pointer()
                    .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                        this.open_profile(cx)
                    })),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .w(px(22.))
                    .h(px(22.))
                    .rounded(px(if brass { 0. } else { 7. }))
                    .cursor_pointer()
                    .hover(move |s| s.bg(a(pal.text, 0.07)))
                    .child(icons::icon("arrow-right", 11.0, c(pal.text_3)))
                    .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                        this.sign_out(cx)
                    })),
            )
            .into_any_element()
    }

    // ------------------------------------------------------------------- main

    fn main_column(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        let pad_x = 34.0;
        let body = match self.view {
            Page::Overview => self.view_overview(window, cx),
            Page::Today => self.view_today(window, cx),
            Page::Tasks => self.view_tasks(window, cx),
            Page::Board => self.view_board(window, cx),
            Page::Habits => self.view_habits(window, cx),
            Page::Mood => self.view_mood(window, cx),
            Page::Reading => self.view_reading(window, cx),
            Page::Journeys => self.view_journeys(window, cx),
            Page::Insights => self.view_insights(window, cx),
            Page::Categories => self.view_categories(window, cx),
            Page::Statuses => self.view_statuses(window, cx),
            Page::Structure => self.view_structure(window, cx),
            Page::Trash => self.view_trash(cx),
            Page::Profile => self.view_profile(window, cx),
            Page::Sync => self.view_sync(window, cx),
            Page::Settings => self.view_settings(window, cx),
            Page::About => self.view_about(window, cx),
        };

        let scroll = div()
            .id("main-scroll")
            .flex()
            .flex_col()
            .gap(px(if brass { 16. } else { 18. }))
            .w_full()
            .min_h(px(0.))
            .child(body);

        let main_scroll = self.main_scroll.clone();
        div()
            .flex()
            .flex_col()
            .size_full()
            .min_w(px(0.))
            .px(px(pad_x))
            .pt(px(if brass { 22. } else { 24. }))
            .pb(px(if brass { 10. } else { 12. }))
            .child(self.top_bar(window, cx))
            .child(
                div()
                    .flex_1()
                    .min_h(px(0.))
                    .w_full()
                    .id("scroll-body")
                    .track_scroll(&main_scroll)
                    .overflow_y_scroll()
                    .pb(px(24.))
                    .child(scroll),
            )
            .into_any_element()
    }

    fn top_bar(&mut self, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;

        let on_habits = self.view == Page::Habits;
        let anchor_date = if on_habits {
            self.habit_calendar_anchor_date()
        } else {
            chrono::Local::now().date_naive()
        };
        let leading = if brass {
            let label = format!(
                "{}  ·  {} {}  ·  {}",
                anchor_date.format("%A").to_string().to_uppercase(),
                anchor_date.format("%d"),
                anchor_date
                    .format("%B")
                    .to_string()
                    .to_uppercase(),
                roman(anchor_date.year())
            );
            let mut el = div()
                .flex()
                .items_center()
                .gap(px(6.))
                .px(px(if on_habits { 9. } else { 0. }))
                .py(px(if on_habits { 5. } else { 0. }))
                .rounded(px(if on_habits { 6. } else { 0. }));
            if on_habits {
                el = el
                    .border_1()
                    .border_color(a(pal.line, 0.9))
                    .cursor_pointer()
                    .hover(move |s| s.bg(a(pal.accent, 0.08)))
                    .on_mouse_down(MouseButton::Left, cx.listener(|this, _, window, cx| {
                        this.open_habit_date_picker(window, cx)
                    }));
            }
            el.child(self.mono(
                label,
                9.0,
                if on_habits { c(pal.text_2) } else { c(pal.text_3) },
            ))
            .when(on_habits, |d| {
                d.child(icons::icon("chevron-down", 9.0, c(pal.text_3)))
            })
            .into_any_element()
        } else {
            let mut pill = div()
                .flex()
                .items_center()
                .gap(px(8.))
                .px(px(13.))
                .py(px(6.))
                .rounded(px(999.))
                .bg(c(pal.surface))
                .border_1()
                .border_color(if on_habits {
                    a(pal.accent, 0.45)
                } else {
                    c(pal.line)
                })
                .child(icons::icon(
                    "calendar",
                    13.0,
                    if on_habits {
                        c(pal.accent)
                    } else {
                        c(pal.text_2)
                    },
                ))
                .child(
                    self.t(
                        anchor_date.format("%A").to_string(),
                        11.5,
                        c(pal.text),
                    )
                    .font_weight(FontWeight::SEMIBOLD),
                )
                .child(self.t(
                    format!(
                        "{} {} {}",
                        anchor_date.format("%-d"),
                        anchor_date.format("%B"),
                        anchor_date.format("%Y")
                    ),
                    11.5,
                    c(pal.text_2),
                ));
            if on_habits {
                pill = pill
                    .cursor_pointer()
                    .hover(move |s| {
                        s.bg(a(pal.accent, 0.06))
                            .border_color(a(pal.accent, 0.6))
                    })
                    .on_mouse_down(MouseButton::Left, cx.listener(|this, _, window, cx| {
                        this.open_habit_date_picker(window, cx)
                    }))
                    .child(icons::icon("chevron-down", 10.0, c(pal.text_3)));
            }
            pill.into_any_element()
        };

        let row_pb = if self.view == Page::Board && self.board_new_open {
            if brass { 8. } else { 10. }
        } else if brass {
            15.
        } else {
            18.
        };
        let mut row = div()
            .flex()
            .items_center()
            .gap(px(if brass { 12. } else { 10. }))
            .pb(px(row_pb))
            .child(leading)
            .child(div().flex_1());

        if self.search_open {
            row = row.child(self.search_field(window, cx));
        }

        let search = self
            .icon_button("search", cx)
            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, window, cx| {
                this.search_open = !this.search_open;
                if this.search_open {
                    this.search_focus.focus(window, cx);
                } else {
                    this.search.clear();
                }
                cx.notify();
            }));

        let new_btn = if matches!(self.view, Page::Sync | Page::Settings | Page::About) {
            div()
        } else if self.view == Page::Board {
            self.board_new_button(cx)
        } else if brass {
            div()
                .relative()
                .flex()
                .items_center()
                .justify_center()
                .h(px(34.))
                .px(px(17.))
                .border_1()
                .border_color(c(pal.accent))
                .cursor_pointer()
                .child(
                    self.t(
                        match self.view {
                            Page::Habits => "New habit",
                            Page::Mood => "New mood",
                            Page::Reading => "New link",
                            Page::Journeys => "New journey",
                            Page::Categories => "New category",
                            Page::Statuses => "New status",
                            _ => "New entry",
                        },
                        11.5,
                        c(pal.accent_2),
                    )
                    .font_weight(FontWeight::MEDIUM),
                )
                .child(
                    div()
                        .absolute()
                        .top(px(3.))
                        .left(px(3.))
                        .right(px(3.))
                        .bottom(px(3.))
                        .border_1()
                        .border_color(a(pal.accent, 0.25)),
                )
                .hover(move |s| {
                    s.bg(c(pal.accent))
                        .text_color(c(0x0A0D12))
                })
                .on_mouse_down(MouseButton::Left, cx.listener(|this, _, window, cx| {
                    match this.view {
                        Page::Habits => this.open_new_habit(window, cx),
                        Page::Mood => this.open_new_mood_editor(window, cx),
                        Page::Reading => this.open_reading_form(window, cx),
                        Page::Journeys => this.open_journey_form(window, cx),
                        Page::Categories => this.open_category_form(None, window, cx),
                        Page::Statuses => this.open_status_form(window, cx),
                        _ => this.open_new_task(window, cx),
                    }
                }))
        } else {
            div()
                .flex()
                .items_center()
                .gap(px(7.))
                .h(px(37.))
                .px(px(17.))
                .rounded(px(999.))
                .bg(c(pal.accent))
                .cursor_pointer()
                .shadow(vec![bs(
                    px(0.),
                    px(10.),
                    px(22.),
                    px(-12.),
                    a(pal.accent, 0.9),
                )])
                .child(icons::icon("plus", 12.0, c(pal.on_accent)))
                .child(
                    self.t(
                        match self.view {
                            Page::Habits => "New habit",
                            Page::Mood => "New mood",
                            Page::Reading => "New link",
                            Page::Journeys => "New journey",
                            Page::Categories => "New category",
                            Page::Statuses => "New status",
                            _ => "New task",
                        },
                        12.5,
                        c(pal.on_accent),
                    )
                    .font_weight(FontWeight::SEMIBOLD),
                )
                .hover(move |s| s.bg(c(pal.accent_2)))
                .on_mouse_down(MouseButton::Left, cx.listener(|this, _, window, cx| {
                    match this.view {
                        Page::Habits => this.open_new_habit(window, cx),
                        Page::Mood => this.open_new_mood_editor(window, cx),
                        Page::Reading => this.open_reading_form(window, cx),
                        Page::Journeys => this.open_journey_form(window, cx),
                        Page::Categories => this.open_category_form(None, window, cx),
                        Page::Statuses => this.open_status_form(window, cx),
                        _ => this.open_new_task(window, cx),
                    }
                }))
        };

        let row = row
            .child(self.palette_button(cx))
            .child(self.notification_bell(cx))
            .child(search)
            .child(new_btn);
        if self.view == Page::Board && self.board_new_open {
            div()
                .flex()
                .flex_col()
                .w_full()
                .child(row)
                .child(self.board_new_options(cx))
                .into_any_element()
        } else {
            row.into_any_element()
        }
    }

    fn board_new_button(&mut self, cx: &mut Context<Self>) -> Div {
        let pal = self.pal();
        let brass = pal.diamond;
        if brass {
            div()
                .flex()
                .items_center()
                .justify_center()
                .gap(px(7.))
                .h(px(34.))
                .px(px(15.))
                .border_1()
                .border_color(c(pal.accent))
                .cursor_pointer()
                .child(
                    self.t("New", 11.5, c(pal.accent_2))
                        .font_weight(FontWeight::MEDIUM),
                )
                .child(icons::icon("chevron-down", 10.0, c(pal.accent_2)))
                .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                    this.board_new_open = !this.board_new_open;
                    cx.notify();
                }))
        } else {
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .h(px(37.))
                .px(px(16.))
                .rounded(px(999.))
                .bg(c(pal.accent))
                .cursor_pointer()
                .shadow(vec![bs(
                    px(0.),
                    px(10.),
                    px(22.),
                    px(-12.),
                    a(pal.accent, 0.9),
                )])
                .child(icons::icon("plus", 12.0, c(pal.on_accent)))
                .child(
                    self.t("New", 12.5, c(pal.on_accent))
                        .font_weight(FontWeight::SEMIBOLD),
                )
                .child(icons::icon("chevron-down", 10.0, c(pal.on_accent)))
                .hover(move |s| s.bg(c(pal.accent_2)))
                .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                    this.board_new_open = !this.board_new_open;
                    cx.notify();
                }))
        }
    }

    fn board_new_options(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        let task_option = div()
            .flex()
            .items_center()
            .gap(px(10.))
            .w_full()
            .px(px(10.))
            .py(px(8.))
            .rounded(px(if brass { 1. } else { 10. }))
            .cursor_pointer()
            .hover(move |s| s.bg(a(pal.accent, 0.08)))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .w(px(26.))
                    .h(px(26.))
                    .rounded(px(if brass { 1. } else { 8. }))
                    .bg(a(pal.accent, 0.12))
                    .child(icons::icon("list", 12.0, c(pal.accent))),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(1.))
                    .child(self.t("Task", if brass { 12. } else { 12.5 }, c(pal.text)))
                    .child(self.mono(
                        "CREATE A NEW TASK",
                        if brass { 6.2 } else { 7.0 },
                        c(pal.text_3),
                    )),
            )
            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, window, cx| {
                this.board_new_open = false;
                this.open_new_task(window, cx);
            }));

        let status_option = div()
            .flex()
            .items_center()
            .gap(px(10.))
            .w_full()
            .px(px(10.))
            .py(px(8.))
            .rounded(px(if brass { 1. } else { 10. }))
            .cursor_pointer()
            .hover(move |s| s.bg(a(pal.accent, 0.08)))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .w(px(26.))
                    .h(px(26.))
                    .rounded(px(if brass { 1. } else { 8. }))
                    .bg(a(pal.accent, 0.12))
                    .child(icons::icon("shapes", 12.0, c(pal.accent))),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(1.))
                    .child(self.t("Status", if brass { 12. } else { 12.5 }, c(pal.text)))
                    .child(self.mono(
                        "CUSTOM STATUS + BOARD COLUMN",
                        if brass { 6.2 } else { 7.0 },
                        c(pal.text_3),
                    )),
            )
            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, window, cx| {
                this.board_new_open = false;
                this.open_status_form(window, cx);
            }));

        let panel = div()
            .flex()
            .flex_col()
            .gap(px(2.))
            .w(px(268.))
            .p(px(5.))
            .rounded(px(if brass { 1. } else { 12. }))
            .border_1()
            .border_color(if brass { c(pal.line) } else { c(pal.line_2) })
            .bg(c(pal.surface))
            .shadow(vec![bs(
                px(0.),
                px(16.),
                px(36.),
                px(-18.),
                a(pal.shadow, 0.35),
            )])
            .child(task_option)
            .child(status_option);

        div()
            .flex()
            .w_full()
            .justify_end()
            .mb(px(12.))
            .child(panel)
            .into_any_element()
    }

    pub(crate) fn search_field(
        &mut self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let pal = self.pal();
        let focused = self.search_focus.is_focused(window);
        let value = self.search.clone();
        let accent = c(pal.accent);
        let input = TextField::new(
            "topbar.search",
            &value,
            "Find a task.",
            self.search_focus.clone(),
            focused,
            self.sans(),
            11.5,
            c(pal.text),
            c(pal.text_3),
            accent,
            a(pal.accent, 0.22),
        );
        div()
            .flex()
            .items_center()
            .gap(px(8.))
            .w(px(210.))
            .h(px(if pal.diamond { 32. } else { 36. }))
            .px(px(11.))
            .rounded(px(if pal.diamond { 1. } else { 999. }))
            .border_1()
            .border_color(if focused { accent } else { c(pal.line_2) })
            .bg(c(pal.surface))
            .cursor_text()
            .child(icons::icon("search", 13.0, c(pal.text_3)))
            .child(
                div().flex_1().min_w(px(0.)).child(self.text_input(
                    input,
                    TextCallbacks::change(|this, text| {
                        this.search = text;
                    })
                    .on_escape(|this, _, cx| {
                        this.search.clear();
                        this.search_open = false;
                        cx.notify();
                    }),
                    cx,
                )),
            )
            .into_any_element()
    }

    // ------------------------------------------------------------------- rail

    pub(crate) fn rail(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        let gap = if brass { 12.0 } else { 10.0 };

        let mut col = div()
            .flex()
            .flex_col()
            .gap(px(gap))
            .size_full()
            .pt(px(if brass { 16. } else { 18. }))
            .pb(px(16.))
            .id("scroll-rail")
            .overflow_y_scroll()
            .bg(if brass {
                a(pal.surface, 0.18)
            } else {
                a(0x000000, 0.0)
            });

        if !brass {
            col = col.border_l_1().border_color(c(pal.line));
        }

        col = col.child(self.account_card(cx));

        // the account shape: profiles > workspaces > projects
        let org_scroll = self.org_scroll.clone();
        col = col.child(
            div()
                .flex()
                .flex_col()
                .flex_1()
                .min_h(px(0.))
                .id("org-scroll")
                .track_scroll(&org_scroll)
                .overflow_y_scroll()
                .child(self.org_block(cx)),
        );

        col = col.child(self.skin_switch(cx));
        col.into_any_element()
    }

    fn skin_switch(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        let switch = div()
            .flex()
            .items_center()
            .justify_center()
            .gap(px(8.))
            .h(px(if brass { 32. } else { 34. }))
            .rounded(px(if brass { 1. } else { 999. }))
            .border_1()
            .border_color(if brass {
                c(pal.accent_dim)
            } else {
                c(pal.line_2)
            })
            .bg(if brass {
                a(0x000000, 0.0)
            } else {
                a(pal.surface, 0.65)
            })
            .cursor_pointer()
            .child(icons::icon(
                if brass { "sun" } else { "moon" },
                13.0,
                if brass {
                    c(pal.accent_2)
                } else {
                    c(pal.text_2)
                },
            ))
            .child(
                self.t(
                    if brass { "Organico" } else { "Midnight Brass" },
                    if brass { 10.0 } else { 11.0 },
                    if brass {
                        c(pal.accent_2)
                    } else {
                        c(pal.text_2)
                    },
                )
                .font_weight(FontWeight::MEDIUM),
            )
            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                this.toggle_skin(cx)
            }));
        div()
            .px(px(if brass { 22. } else { 20. }))
            .pb(px(if brass { 18. } else { 14. }))
            .child(switch)
            .into_any_element()
    }

    fn rail_header(
        &mut self,
        title: &str,
        action: &str,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        div()
            .flex()
            .items_center()
            .justify_between()
            .px(px(2.))
            .child(self.mono(
                title.to_uppercase(),
                if brass { 7.5 } else { 9.0 },
                if brass {
                    c(pal.accent_dim)
                } else {
                    c(pal.text_3)
                },
            ))
            .child(
                div()
                    .cursor_pointer()
                    .child(self.mono(
                        action.to_string(),
                        if brass { 8.0 } else { 10.5 },
                        if brass { c(pal.text_3) } else { c(pal.accent) },
                    ))
                    .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| this.go(Page::Mood, cx))),
            )
            .into_any_element()
    }

    pub(crate) fn rail_mood_card(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        let today = self.mood_today().cloned();
        let line = today
            .as_ref()
            .map(|m| mood_def(&m.key).line)
            .unwrap_or("Nothing logged yet.");
        let (head, tail) = match line.split_once(", ") {
            Some((head, tail)) => (head.to_string(), Some(tail.to_string())),
            None => (line.to_string(), None),
        };
        let stamp = today
            .as_ref()
            .map(|m| {
                let time = m.ts.split('T').nth(1).unwrap_or("").to_string();
                if m.note.is_empty() {
                    time
                } else {
                    format!("{} · {}", time, m.note)
                }
            })
            .unwrap_or_else(|| "tap a mood to log it".into());

        let mark = self.mood_mark();

        let mut say = div()
            .flex()
            .items_end()
            .gap(px(5.))
            .font_family(self.serif())
            .text_size(px(if brass { 25. } else { 24. }))
            .line_height(px(27.))
            .text_color(c(pal.text))
            .child(if tail.is_some() {
                format!("{},", head)
            } else {
                head.clone()
            });
        if let Some(tail) = tail {
            say = say.child(
                self.t(tail, if brass { 25. } else { 24. }, c(pal.accent))
                    .italic(),
            );
        }
        if let Some(bytes) = mark {
            say = say.child(
                Icon::default()
                    .data(&bytes)
                    .w(px(30.))
                    .h(px(30.))
                    .text_color(c(pal.accent)),
            );
        }

        let mut moods = div()
            .flex()
            .w_full()
            .gap(px(if brass { 4. } else { 5. }));
        for key in QUICK_MOODS {
            let def = mood_def(key);
            let active = today.as_ref().map(|m| m.key == def.key).unwrap_or(false);
            let tone = c(pal.accent);
            let mut cell = div()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap(px(2.))
                .flex_1()
                .min_w(px(0.))
                .h(px(if brass { 46. } else { 48. }))
                .rounded(px(if brass { 1. } else { 15. }))
                .bg(if active {
                    if brass {
                        a(pal.accent, 0.10)
                    } else {
                        c(pal.accent_bg)
                    }
                } else if brass {
                    a(0xFFFFFF, 0.012)
                } else {
                    c(pal.surface_2)
                })
                .border_1()
                .border_color(if active {
                    tone
                } else if brass {
                    c(pal.line)
                } else {
                    a(0x000000, 0.0)
                })
                .cursor_pointer()
                .child(self.t(def.emoji, if brass { 16. } else { 17. }, c(pal.text)))
                .child(self.mono(
                    def.label,
                    if brass { 5.5 } else { 6.5 },
                    if active {
                        if brass {
                            c(pal.accent)
                        } else {
                            c(pal.accent)
                        }
                    } else {
                        c(pal.text_3)
                    },
                ));

            if active {
                cell = cell.shadow(vec![bs(
                    px(0.),
                    px(8.),
                    px(18.),
                    px(-12.),
                    a(pal.accent, 0.8),
                )]);
            } else {
                cell = cell.hover(move |s| {
                    s.border_color(c(pal.line_2))
                        .bg(if brass {
                            a(pal.accent, 0.05)
                        } else {
                            c(pal.surface)
                        })
                });
            }

            moods = moods.child(cell.on_mouse_down(MouseButton::Left, cx.listener(
                move |this, _, _, cx| this.log_mood(def.key, cx),
            )));
        }

        let mut card = self
            .card()
            .p(px(if brass { 15. } else { 16. }))
            .child(say)
            .child(
                self.mono(
                    stamp.to_uppercase(),
                    if brass { 8. } else { 8.5 },
                    c(pal.text_3),
                )
                .mt(px(if brass { 3. } else { 4. }))
                .mb(px(if brass { 13. } else { 12. })),
            )
            .child(moods);

        if brass {
            card = card.child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .mt(px(11.))
                    .pt(px(10.))
                    .border_t_1()
                    .border_color(c(pal.line))
                    .child(self.mono(
                        format!(
                            "{} · {}",
                            self.today_clock(),
                            today
                                .as_ref()
                                .map(|m| mood_def(&m.key).label.to_uppercase())
                                .unwrap_or_else(|| "—".into())
                        ),
                        8.0,
                        c(pal.text_3),
                    ))
                    .child(self.mono(
                        if today.as_ref().and_then(|m| m.svg.clone()).is_some() {
                            "SVG READY"
                        } else {
                            "NO MARK"
                        },
                        8.0,
                        c(pal.text_2),
                    )),
            );
        }

        card.into_any_element()
    }

    pub(crate) fn rail_habits_card(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        let habits: Vec<Habit> = self.root_habits();
        let mut card = self.card().p(px(if brass { 15. } else { 16. }));

        if habits.is_empty() {
            card = card.child(self.t("No habits yet.", 12.0, c(pal.text_3)));
        }

        let count = habits.len();
        for (index, habit) in habits.into_iter().enumerate() {
            let amount = self.habit_today(habit.id);
            let day_goal = self.habit_day_goal_value(habit.id);
            let pct = self.habit_day_ratio(habit.id, &day_of(0));
            let is_checklist = habit.mode == "checklist";
            let is_boolean = habit.mode == "boolean";
            let tone = habit_tone(&pal, &habit.tone);
            let mut row = div()
                .flex()
                .flex_col()
                .py(px(if brass { 9. } else { 10. }))
                .child(
                    div()
                        .flex()
                        .items_baseline()
                        .gap(px(7.))
                        .child(
                            self.t(habit.name.clone(), 12.0, c(pal.text))
                                .font_weight(FontWeight::MEDIUM),
                        )
                        .child(div().flex_1())
                        .child(self.mono(
                            if is_boolean {
                                if amount >= 0.5 { "Done".to_string() } else { "Not done".to_string() }
                            } else {
                                trim_num(amount)
                            },
                            if brass { 8.5 } else { 10.0 },
                            if is_boolean {
                                if amount >= 0.5 { tone } else { c(pal.text_2) }
                            } else {
                                c(pal.text_2)
                            },
                        ))
                        .when(!is_boolean, |d| {
                            d.child(self.mono(
                                if is_checklist {
                                    format!("/ {} items", trim_num(day_goal))
                                } else {
                                    format!("/ {} {}", trim_num(day_goal), habit.unit)
                                },
                                if brass { 8.5 } else { 8.5 },
                                c(pal.text_3),
                            ))
                        }),
                )
                .child(
                    div()
                        .mt(px(if brass { 8. } else { 8. }))
                        .w_full()
                        .child(self.progress_bar(
                            pct,
                            if brass { 272.0 } else { 258.0 },
                            if brass { 3. } else { 9. },
                            tone,
                        )),
                );

            if index + 1 < count {
                row = row.border_b_1().border_color(a(pal.line, 0.7));
            }

            card = card.child(
                row.cursor_pointer().on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                    this.view = Page::Habits;
                    cx.notify();
                })),
            );
        }

        card.into_any_element()
    }

    pub(crate) fn rail_mood_chart_card(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        let series = self.mood_series(30);
        let avg = self.mood_avg(30);
        let highlight = if series.is_empty() {
            None
        } else {
            Some(series.len() - 1)
        };
        self.card()
            .p(px(if brass { 15. } else { 16. }))
            .cursor_pointer()
            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                this.view = Page::Mood;
                cx.notify();
            }))
            .child(
                div()
                    .flex()
                    .items_baseline()
                    .justify_between()
                    .mb(px(if brass { 9. } else { 10. }))
                    .child(
                        self.t(
                            if brass { "Mood, in weather" } else { "Mood · the last 30 days" },
                            if brass { 14. } else { 13. },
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
                        if self.moods.is_empty() {
                            "no entries yet".to_string()
                        } else {
                            format!("avg {avg:.1} / 6 · {} entries", self.moods.len())
                        },
                        if brass { 7.5 } else { 8.5 },
                        c(pal.text_3),
                    )),
            )
            .child(charts::area(
                series,
                if brass { 80. } else { 86. },
                c(pal.accent),
                a(pal.accent, if brass { 0.16 } else { 0.14 }),
                a(pal.line, 0.8),
                highlight,
                c(pal.accent),
            ))
            .into_any_element()
    }

    pub(crate) fn rail_focus_card(&mut self) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        let bars = self.week_bars();
        let pct = self.week_rhythm();
        let values: Vec<f32> = bars.iter().map(|(_, v)| *v).collect();
        let labels: Vec<String> = bars.iter().map(|(l, _)| l.clone()).collect();
        let highlight = if values.is_empty() {
            None
        } else {
            Some(values.len() - 1)
        };

        let mut bars_row = div().flex().items_end().gap(px(6.)).h(px(76.)).mt(px(13.));
        for (index, (value, label)) in values.iter().zip(labels.iter()).enumerate() {
            let hi = Some(index) == highlight;
            let tone = if hi {
                c(pal.accent)
            } else if brass {
                c(pal.line_2)
            } else {
                c(pal.surface_2)
            };
            let bar = div()
                .w(px(if brass { 18. } else { 26. }))
                .h(px((value.clamp(0.02, 1.0) * 62.0).max(3.0)))
                .bg(tone)
                .rounded(px(if brass { 0. } else { 3. }));
            bars_row = bars_row.child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_end()
                    .gap(px(5.))
                    .flex_1()
                    .h_full()
                    .child(bar)
                    .child(self.mono(label.clone(), if brass { 7.5 } else { 8.0 }, c(pal.text_3))),
            );
        }

        self.card()
            .p(px(if brass { 15. } else { 16. }))
            .child(
                div()
                    .flex()
                    .items_baseline()
                    .justify_between()
                    .child(
                        self.t(
                            if brass { "Hours kept" } else { "Focus this week" },
                            11.5,
                            c(pal.text),
                        )
                        .font_weight(FontWeight::MEDIUM),
                    )
                    .child(self.mono(
                        if brass { "MON–SUN" } else { "this week" },
                        if brass { 8.0 } else { 8.5 },
                        c(pal.text_3),
                    )),
            )
            .child(
                div()
                    .flex()
                    .items_baseline()
                    .gap(px(6.))
                    .child(
                        self.t(
                            format!("{:.0}%", pct * 100.0),
                            if brass { 30. } else { 28. },
                            c(pal.text),
                        )
                        .font_family(self.serif())
                        .line_height(px(if brass { 32. } else { 28. })),
                    )
                    .child(self.mono(
                        {
                            let kept = bars.iter().filter(|(_, v)| *v > 0.0).count();
                            format!(
                                "{} {}",
                                kept,
                                if kept == 1 { "day kept" } else { "days kept" }
                            )
                        },
                        if brass { 9. } else { 9.5 },
                        c(pal.teal),
                    )),
            )
            .child(bars_row)
            .into_any_element()
    }

    pub(crate) fn rail_status_card(&mut self) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        let groups = self.group_counts();
        let total: usize = groups.iter().map(|(_, c)| c).sum();
        let biggest = groups.iter().map(|(_, c)| *c).max().unwrap_or(0).max(1) as f32;
        let segs: Vec<(Hsla, f32)> = groups
            .iter()
            .map(|(group, count)| (group_color(&pal, *group), (*count as f32).max(0.5) / biggest))
            .collect();

        let donut = div()
            .w(px(86.))
            .h(px(86.))
            .flex_shrink_0()
            .child(charts::donut(
                86.0,
                if brass { 9. } else { 11. },
                segs,
                c(pal.surface_2),
            ))
            .child(
                div()
                    .w(px(86.))
                    .h(px(86.))
                    .mt(px(-86.))
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .child(
                        self.t(format!("{total}"), if brass { 22. } else { 22. }, c(pal.text))
                            .font_family(self.serif())
                            .line_height(px(22.)),
                    )
                    .child(self.mono(
                        "tasks",
                        if brass { 6. } else { 6.5 },
                        c(pal.text_3),
                    )),
            );

        let mut legend = div().flex().flex_col().gap(px(6.)).flex_1();
        for (group, count) in &groups {
            let tone = group_color(&pal, *group);
            legend = legend.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(7.))
                    .child(
                        if brass {
                            div()
                                .relative()
                                .w(px(7.))
                                .h(px(7.))
                                .child(div().absolute().size_full().child(diamond(7.0, tone, tone)))
                        } else {
                            div().w(px(8.)).h(px(8.)).bg(tone).rounded(px(4.))
                        },
                    )
                    .child(self.t(
                        group.name().to_lowercase(),
                        if brass { 8.5 } else { 10.0 },
                        c(pal.text_2),
                    ))
                    .child(
                        div().flex_1().child(
                            self.mono(count.to_string(), 9.5, c(pal.text))
                                .text_align(TextAlign::Right),
                        ),
                    ),
            );
        }

        self.card()
            .p(px(if brass { 15. } else { 16. }))
            .child(
                div()
                    .flex()
                    .items_baseline()
                    .justify_between()
                    .mb(px(6.))
                    .child(
                        self.t(
                            if brass { "Status composition" } else { "Status mix" },
                            11.5,
                            c(pal.text),
                        )
                        .font_weight(FontWeight::MEDIUM),
                    )
                    .child(self.mono(
                        if brass { "MONTH" } else { "this month" },
                        if brass { 8.0 } else { 8.5 },
                        c(pal.text_3),
                    )),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(14.))
                    .mt(px(6.))
                    .child(donut)
                    .child(legend),
            )
            .into_any_element()
    }

    pub(crate) fn toast_view(&self, message: String) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        div()
            .absolute()
            .bottom(px(26.))
            .left(px(0.))
            .right(px(0.))
            .flex()
            .justify_center()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(9.))
                    .px(px(16.))
                    .py(px(10.))
                    .rounded(px(if brass { 1. } else { 999. }))
                    .bg(if brass { c(pal.surface_2) } else { c(pal.text) })
                    .border_1()
                    .border_color(if brass { c(pal.accent_dim) } else { c(pal.text) })
                    .shadow(vec![bs(
                        px(0.),
                        px(16.),
                        px(40.),
                        px(-18.),
                        a(0x000000, 0.45),
                    )])
                    .child(icons::icon(
                        "check",
                        13.0,
                        if brass {
                            c(pal.accent_2)
                        } else {
                            c(pal.bg)
                        },
                    ))
                    .child(
                        self.t(
                            message,
                            if brass { 10.5 } else { 11.5 },
                            if brass {
                                c(pal.text)
                            } else {
                                c(pal.bg)
                            },
                        )
                        .font_family(if brass {
                            self.mono_font()
                        } else {
                            self.sans()
                        }),
                    ),
            )
            .into_any_element()
    }
}

// ------------------------------------------------------------------ helpers

pub(crate) fn bs(x: Pixels, y: Pixels, blur: Pixels, spread: Pixels, color: Hsla) -> BoxShadow {
    let mut shadow = BoxShadow::new(x, y, color);
    shadow.blur_radius = blur;
    shadow.spread_radius = spread;
    shadow
}

pub(crate) fn dot(pal: &Palette, tone: Hsla, size: f32) -> AnyElement {
    if pal.diamond {
        div()
            .relative()
            .flex_shrink_0()
            .w(px(size))
            .h(px(size))
            .child(div().absolute().size_full().child(diamond(size, tone, tone)))
            .into_any_element()
    } else {
        div()
            .flex_shrink_0()
            .w(px(size))
            .h(px(size))
            .bg(tone)
            .rounded(px(size / 2.0))
            .into_any_element()
    }
}

pub(crate) fn diamond(_size: f32, fill: Hsla, stroke: Hsla) -> impl IntoElement {
    div().size_full().child(canvas(
        move |_, _, _| (),
        move |bounds, _, window, _| {
            let x = bounds.origin.x.as_f32();
            let y = bounds.origin.y.as_f32();
            let size = bounds.size.width.as_f32();
            let cx = x + size / 2.0;
            let cy = y + size / 2.0;
            let r = (size - 3.0) / 2.0;

            let mut path = PathBuilder::fill();
            path.move_to(point(px(cx), px(cy - r)));
            path.line_to(point(px(cx + r), px(cy)));
            path.line_to(point(px(cx), px(cy + r)));
            path.line_to(point(px(cx - r), px(cy)));
            path.close();
            if let Ok(p) = path.build() {
                window.paint_path(p, fill);
            }

            let mut outline = PathBuilder::stroke(px(1.0));
            outline.move_to(point(px(cx), px(cy - r)));
            outline.line_to(point(px(cx + r), px(cy)));
            outline.line_to(point(px(cx), px(cy + r)));
            outline.line_to(point(px(cx - r), px(cy)));
            outline.close();
            if let Ok(p) = outline.build() {
                window.paint_path(p, stroke);
            }
        },
    ))
}

fn glow(window: &mut Window, cx: f32, cy: f32, radius: f32, color: Hsla, strength: f32) {
    let steps = 26;
    for i in 0..steps {
        let t = i as f32 / steps as f32;
        let r = radius * (1.0 - t * 0.9);
        let mut tone = color;
        tone.a = strength * (1.0 - t) * 0.11;
        let b = Bounds {
            origin: point(px(cx - r), px(cy - r)),
            size: size(px(r * 2.0), px(r * 2.0)),
        };
        window.paint_quad(quad(
            b,
            Corners::all(px(r)),
            tone,
            Edges::all(px(0.)),
            a(0x000000, 0.0),
            BorderStyle::Solid,
        ));
    }
}

pub(crate) fn group_color(pal: &Palette, group: StatusGroup) -> Hsla {
    match group {
        StatusGroup::Flow => {
            if pal.diamond {
                c(pal.accent)
            } else {
                c(pal.olive)
            }
        }
        StatusGroup::Signal => c(pal.accent),
        StatusGroup::Life => c(pal.blue),
        StatusGroup::Motion => c(pal.plum),
    }
}

pub(crate) fn habit_tone(pal: &Palette, tone: &str) -> Hsla {
    match tone {
        "blue" => c(pal.blue),
        "olive" => c(pal.olive),
        "plum" => c(pal.plum),
        "teal" => c(pal.teal),
        "rose" => c(pal.rose),
        _ => c(pal.accent),
    }
}


impl Render for Lattice {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.account.is_none() {
            self.auth_screen(window, cx)
        } else {
            self.shell(window, cx)
        }
    }
}

