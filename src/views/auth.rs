//! The door: sign in, sign up, or step into another ledger on this machine.

use crate::icons;
use crate::state::*;
use crate::theme::{a, c};
use gpui_kit::prelude::*;
use gpui_kit::*;

impl Lattice {
    pub(crate) fn auth_screen(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        if self.auth_focus_pending {
            let handle = self.auth_handle(self.auth_field).clone();
            handle.focus(window, cx);
            self.auth_focus_pending = false;
        }
        let signup = self.auth_mode == AuthMode::SignUp;

        let mut root = div()
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .overflow_hidden()
            .bg(c(pal.bg))
            .text_color(c(pal.text))
            .font_family(self.sans());
        root = root.child(div().absolute().size_full().child(self.wash()));
        root = root.child(self.titlebar(window, cx));
        root = root.child(
            div()
                .flex_1()
                .min_h(px(0.))
                .w_full()
                .flex()
                .items_center()
                .justify_center()
                .child(if brass {
                    self.auth_card_brass(signup, window, cx)
                } else {
                    self.auth_card_organico(signup, window, cx)
                }),
        );

        if let Some(toast) = &self.toast {
            root = root.child(self.toast_view(toast.clone()));
        }
        root.into_any_element()
    }

    // ------------------------------------------------------------- organico

    fn auth_card_organico(
        &mut self,
        signup: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let pal = self.pal();

        let mut brand = div()
            .flex()
            .flex_col()
            .justify_between()
            .w(px(330.))
            .h_full()
            .p(px(34.))
            .bg(c(pal.text));
        // The card's rounded corners do not clip child backgrounds, so the dark
        // panel rounds its own left side to sit exactly inside the 26px card.
        brand.style().corner_radii.top_left = Some(px(25.).into());
        brand.style().corner_radii.bottom_left = Some(px(25.).into());

        let mark = div()
            .flex()
            .items_center()
            .gap(px(9.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .w(px(22.))
                    .h(px(22.))
                    .rounded(px(7.))
                    .bg(c(pal.accent))
                    .child(
                        div()
                            .w(px(8.))
                            .h(px(8.))
                            .rounded(px(4.))
                            .bg(c(pal.bg)),
                    ),
            )
            .child(self.mono("LATTICE", 9.0, a(pal.bg, 0.62)));

        let mut accounts = div().flex().flex_col().gap(px(6.));
        accounts = accounts.child(self.mono("LEDGERS HERE", 8.0, a(pal.bg, 0.4)));
        if self.accounts.is_empty() {
            accounts = accounts.child(
                self.t("none yet", 11., a(pal.bg, 0.4)),
            );
        }
        for account in self.accounts.clone() {
            let initial = account
                .name
                .chars()
                .next()
                .unwrap_or('?')
                .to_uppercase()
                .to_string();
            let email = account.email.clone();
            accounts = accounts.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(9.))
                    .py(px(3.))
                    .cursor_pointer()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_center()
                            .w(px(20.))
                            .h(px(20.))
                            .rounded(px(10.))
                            .border_1()
                            .border_color(a(pal.bg, 0.22))
                            .font_family(self.mono_font())
                            .text_size(px(8.5))
                            .text_color(a(pal.bg, 0.8))
                            .child(initial),
                    )
                    .child(
                        div()
                            .flex_col()
                            .child(self.t(account.name.clone(), 11.5, a(pal.bg, 0.92)))
                            .child(self.mono(
                                account.email.clone(),
                                7.5,
                                a(pal.bg, 0.38),
                            )),
                    )
                    .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _window, cx| {
                        this.pick_account(&email, cx);
                        cx.notify();
                    })),
            );
        }

        brand = brand
            .child(mark)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(12.))
                    .child(
                        div()
                            .font_family(self.serif())
                            .text_size(px(46.))
                            .line_height(px(50.))
                            .text_color(c(pal.bg))
                            .child("Lattice"),
                    )
                    .child(
                        div()
                            .font_family(self.serif())
                            .text_size(px(14.5))
                            .line_height(px(21.))
                            .text_color(a(pal.bg, 0.55))
                            .child("A quiet ledger for a loud life."),
                    ),
            )
            .child(accounts);

        let form = self.auth_form(signup, window, cx);

        div()
            .flex()
            .w(px(790.))
            .h(px(448.))
            .rounded(px(26.))
            .overflow_hidden()
            .bg(c(pal.surface))
            .border_1()
            .border_color(c(pal.line))
            .shadow(vec![crate::app::bs(px(0.), px(30.), px(70.), px(-30.), a(pal.shadow, 0.35))])
            .child(brand)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .justify_center()
                    .flex_1()
                    .h_full()
                    .min_w(px(0.))
                    .px(px(42.))
                    .py(px(34.))
                    .child(form),
            )
            .into_any_element()
    }

    // ---------------------------------------------------------------- brass

    fn auth_card_brass(
        &mut self,
        signup: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let pal = self.pal();

        let crest = div()
            .flex()
            .flex_col()
            .items_center()
            .gap(px(14.))
            .child(
                div()
                    .relative()
                    .w(px(16.))
                    .h(px(16.))
                    .child(crate::app::diamond(16.0, c(pal.accent), c(pal.accent))),
            )
            .child(
                self.mono(
                    if signup { "NEW LEDGER" } else { "LATTICE" },
                    8.0,
                    c(pal.accent_dim),
                )
                .text_align(TextAlign::Center),
            )
            .child(
                div()
                    .w(px(26.))
                    .h(px(1.))
                    .bg(c(pal.accent_dim)),
            );

        let mut feet = div().flex().flex_col().items_center().gap(px(8.));
        if !self.accounts.is_empty() {
            let mut chips = div().flex().items_center().gap(px(10.));
            for account in self.accounts.clone() {
                let email = account.email.clone();
                chips = chips.child(
                    div()
                        .cursor_pointer()
                        .child(self.mono(
                            format!("{} ·", account.name.to_uppercase()),
                            7.5,
                            c(pal.text_3),
                        ))
                        .on_mouse_down(MouseButton::Left, cx.listener(
                            move |this, _, _window, cx| {
                                this.pick_account(&email, cx);
                                cx.notify();
                            },
                        )),
                );
            }
            feet = feet.child(chips);
        }
        feet = feet.child(
            div()
                .cursor_pointer()
                .px(px(10.))
                .py(px(5.))
                .hover(move |s| s.bg(a(pal.accent, 0.08)))
                .child(
                    self.mono(
                        format!(
                            "{}  ·  SWITCH TO {}",
                            if signup { "ALREADY KEEP A LEDGER" } else { "BEGIN A LEDGER" },
                            if signup { "SIGN IN" } else { "SIGN UP" }
                        ),
                        7.5,
                        c(pal.accent_dim),
                    )
                    .text_align(TextAlign::Center),
                )
                .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                    this.set_auth_mode(
                        if signup { AuthMode::SignIn } else { AuthMode::SignUp },
                        cx,
                    )
                })),
        );

        div()
            .flex()
            .flex_col()
            .items_center()
            .gap(px(26.))
            .child(crest)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .w(px(392.))
                    .bg(c(pal.surface))
                    .border_1()
                    .border_color(c(pal.line))
                    .px(px(36.))
                    .py(px(32.))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(6.))
                            .pb(px(22.))
                            .child(
                                div()
                                    .font_family(self.serif())
                                    .text_size(px(30.))
                                    .line_height(px(34.))
                                    .text_color(c(pal.text))
                                    .child(if signup {
                                        "Begin a ledger"
                                    } else {
                                        "Welcome back"
                                    }),
                            )
                            .child(self.t(
                                if signup {
                                    "Your own profiles, workspaces and projects."
                                } else {
                                    "Step into the ledger you left open."
                                },
                                11.5,
                                c(pal.text_3),
                            )),
                    )
                    .child(self.auth_form(signup, window, cx)),
            )
            .child(feet)
            .into_any_element()
    }

    // ----------------------------------------------------------------- form

    fn auth_form(
        &mut self,
        signup: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;

        let fields: &[AuthField] = if signup {
            &[AuthField::Name, AuthField::Email, AuthField::Password]
        } else {
            &[AuthField::Email, AuthField::Password]
        };

        let mut stack = div().flex().flex_col().flex_1().gap(px(if brass { 14. } else { 12. }));
        for &field in fields {
            let label = match field {
                AuthField::Name => "Your name",
                AuthField::Email => "Email",
                AuthField::Password => "Password",
            };
            let placeholder = match field {
                AuthField::Name => "Amara",
                AuthField::Email => "you@lattice.local",
                AuthField::Password => "••••••••",
            };
            stack = stack.child(self.auth_field(label, field, placeholder, window, cx));
        }

        if let Some(err) = &self.auth_error {
            stack = stack.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .child(icons::icon("alert", 10.0, c(pal.accent)))
                    .child(self.t(err.clone(), 11.0, c(pal.accent))),
            );
        }

        let title = if signup { "Create ledger" } else { "Sign in" };
        let button = div()
            .flex()
            .items_center()
            .justify_center()
            .gap(px(8.))
            .h(px(if brass { 40. } else { 44. }))
            .w_full()
            .rounded(px(if brass { 0. } else { 14. }))
            .bg(c(pal.accent))
            .cursor_pointer()
            .hover(move |s| s.bg(c(pal.accent_2)))
            .child(self.t(title, if brass { 11.5 } else { 12.5 }, c(pal.on_accent)))
            .child(icons::icon("arrow-right", 11.0, c(pal.on_accent)))
            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| this.submit_auth(cx)));

        let mut tail = div().flex().flex_col().gap(px(14.)).pt(px(if brass { 18. } else { 10. }));
        tail = tail.child(stack).child(button);

        if !brass {
            tail = tail.child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .gap(px(5.))
                    .pt(px(2.))
                    .child(self.t(
                        if signup { "Already have a ledger?" } else { "New to Lattice?" },
                        11.0,
                        c(pal.text_3),
                    ))
                    .child(
                        div()
                            .cursor_pointer()
                            .child(self.t(
                                if signup { "Sign in" } else { "Create one" },
                                11.0,
                                c(pal.accent),
                            ))
                            .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                                this.set_auth_mode(
                                    if signup { AuthMode::SignIn } else { AuthMode::SignUp },
                                    cx,
                                )
                            })),
                    ),
            );
        }

        tail.into_any_element()
    }

    fn auth_field(
        &mut self,
        label: &str,
        field: AuthField,
        placeholder: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let pal = self.pal();
        let brass = pal.diamond;
        let handle = self.auth_handle(field).clone();
        let focused = handle.is_focused(window);
        let value = self.auth_field_value(field);
        let masked = if field == AuthField::Password {
            "•".repeat(value.chars().count())
        } else {
            value.clone()
        };

        let shown = if masked.is_empty() {
            div()
                .text_size(px(if brass { 12.5 } else { 13. }))
                .font_family(if field == AuthField::Password {
                    self.mono_font()
                } else {
                    self.sans()
                })
                .text_color(c(pal.text_3))
                .child(placeholder.to_string())
        } else {
            div()
                .text_size(px(if brass { 12.5 } else { 13. }))
                .font_family(if field == AuthField::Password {
                    self.mono_font()
                } else {
                    self.sans()
                })
                .text_color(c(pal.text))
                .child(shown_value(&masked, field == AuthField::Password))
        };

        let empty = masked.is_empty();
        let caret = || div().w(px(1.)).h(px(14.)).bg(c(pal.accent));
        let mut row = div().flex().items_center().gap(px(8.));
        if focused && empty {
            row = row.child(caret());
        }
        row = row.child(shown);
        if focused && !empty {
            row = row.child(caret());
        }

        div()
            .flex()
            .flex_col()
            .gap(px(6.))
            .child(
                self.mono(
                    label.to_uppercase(),
                    if brass { 7.0 } else { 8.0 },
                    if focused { c(pal.text_2) } else { c(pal.text_3) },
                ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .h(px(if brass { 40. } else { 44. }))
                    .px(px(if brass { 12. } else { 14. }))
                    .rounded(px(if brass { 0. } else { 12. }))
                    .bg(if brass { a(0xFFFFFF, 0.015) } else { c(pal.bg_soft) })
                    .border_1()
                    .border_color(if focused { c(pal.accent) } else { c(pal.line_2) })
                    .cursor_text()
                    .track_focus(&handle)
                    .child(row)
                    .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, window, cx| {
                        this.auth_focus(field, window, cx);
                    }))
                    .on_key_down(cx.listener(move |this, ev: &KeyDownEvent, window, cx| {
                        this.auth_field = field;
                        this.auth_error = None;
                        match ev.keystroke.key.as_str() {
                            "enter" => {
                                if field == AuthField::Password || !this.auth_password.is_empty() {
                                    this.submit_auth(cx);
                                } else {
                                    let next = this.auth_next();
                                    this.auth_focus(next, window, cx);
                                }
                            }
                            "tab" => {
                                let next = this.auth_next();
                                this.auth_focus(next, window, cx);
                            }
                            "backspace" => {
                                let mut value = this.auth_field_value(field);
                                value.pop();
                                this.auth_set(field, value);
                                cx.notify();
                            }
                            "escape" => cx.notify(),
                            _ => {
                                if let Some(ch) = &ev.keystroke.key_char {
                                    if !ev.keystroke.modifiers.control
                                        && !ev.keystroke.modifiers.platform
                                        && !ch.chars().any(|c| c.is_control())
                                    {
                                        if let Some(ch) = ch.chars().next() {
                                            let mut value = this.auth_field_value(field);
                                            if value.chars().count() < 120 {
                                                value.push(ch);
                                                this.auth_set(field, value);
                                                cx.notify();
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    })),
            )
            .into_any_element()
    }
}

fn shown_value(value: &str, password: bool) -> String {
    if password {
        value.chars().take(24).collect()
    } else {
        value.chars().take(48).collect()
    }
}
