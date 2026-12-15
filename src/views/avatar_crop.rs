//! Crop a chosen image into the square that becomes the profile photo.

use crate::icons;
use crate::state::*;
use crate::theme::{a, c};
use gpui_kit::prelude::*;
use gpui_kit::*;

impl Lattice {
    pub(crate) fn avatar_crop_modal(
        &mut self,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let Some(crop) = self.avatar_crop.clone() else {
            return div().into_any_element();
        };
        let pal = self.pal();
        let brass = pal.diamond;
        let preview = 280.0;
        let scale = (preview / crop.width as f32).max(preview / crop.height as f32) * crop.zoom;
        let scaled_w = crop.width as f32 * scale;
        let scaled_h = crop.height as f32 * scale;
        let circle = crop.shape == "circle";

        let viewport = div()
            .relative()
            .w(px(preview))
            .h(px(preview))
            .overflow_hidden()
            .rounded(px(if circle { preview / 2.0 } else if brass { 0. } else { 10. }))
            .border_1()
            .border_color(c(pal.line_2))
            .bg(if brass { a(0xFFFFFF, 0.02) } else { c(pal.bg_soft) })
            .child(
                img(crop.source.clone())
                    .absolute()
                    .left(px(crop.offset_x))
                    .top(px(crop.offset_y))
                    .w(px(scaled_w))
                    .h(px(scaled_h)),
            );

        let button = |label: &'static str, primary: bool| {
            div()
                .flex()
                .items_center()
                .justify_center()
                .h(px(30.))
                .px(px(if primary { 14. } else { 10. }))
                .rounded(px(if brass { 0. } else { 999. }))
                .border_1()
                .border_color(if primary { c(pal.accent) } else { c(pal.line_2) })
                .bg(if primary {
                    c(pal.accent)
                } else {
                    a(0x000000, 0.0)
                })
                .cursor_pointer()
                .child(self.mono(
                    label,
                    if brass { 6.5 } else { 7.5 },
                    if primary {
                        c(pal.on_accent)
                    } else {
                        c(pal.text_2)
                    },
                ))
        };

        let shape_chip = |label: &'static str, value: &'static str, active: bool| {
            div()
                .px(px(9.))
                .py(px(5.))
                .rounded(px(if brass { 0. } else { 999. }))
                .border_1()
                .border_color(if active { c(pal.accent) } else { c(pal.line_2) })
                .bg(if active {
                    a(pal.accent, 0.08)
                } else {
                    a(0x000000, 0.0)
                })
                .cursor_pointer()
                .child(self.mono(
                    label,
                    if brass { 6.5 } else { 7.5 },
                    if active { c(pal.accent) } else { c(pal.text_3) },
                ))
                .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                    this.set_avatar_shape(value, cx)
                }))
        };

        let mut panel = div()
            .flex()
            .flex_col()
            .gap(px(12.))
            .w(px(360.))
            .p(px(if brass { 20. } else { 22. }))
            .rounded(px(if brass { 2. } else { 20. }))
            .border_1()
            .border_color(c(pal.line_2))
            .bg(c(pal.surface))
            .shadow(vec![crate::app::bs(
                px(0.),
                px(24.),
                px(60.),
                px(-26.),
                a(pal.shadow, 0.45),
            )])
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(self.t("Crop your photo", 17.0, c(pal.text)))
                    .child(
                        div()
                            .cursor_pointer()
                            .child(icons::icon("x", 12.0, c(pal.text_3)))
                            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                                this.cancel_avatar_crop(cx)
                            })),
                    ),
            )
            .child(viewport)
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(5.))
                            .child(
                                div()
                                    .cursor_pointer()
                                    .child(self.mono("−", if brass { 10. } else { 12. }, c(pal.text_2)))
                                    .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                                        this.zoom_avatar(-0.1, cx)
                                    })),
                            )
                            .child(self.mono(
                                format!("{:.0}%", crop.zoom * 100.0),
                                if brass { 7. } else { 8. },
                                c(pal.text_3),
                            ))
                            .child(
                                div()
                                    .cursor_pointer()
                                    .child(self.mono("+", if brass { 10. } else { 12. }, c(pal.text_2)))
                                    .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                                        this.zoom_avatar(0.1, cx)
                                    })),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(5.))
                            .child(shape_chip("CIRCLE", "circle", circle))
                            .child(shape_chip("SQUARE", "square", !circle)),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .gap(px(6.))
                    .child(
                        div()
                            .cursor_pointer()
                            .child(self.mono("↑", 12.0, c(pal.text_2)))
                            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                                this.nudge_avatar(0.0, -10.0, cx)
                            })),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(6.))
                            .child(
                                div()
                                    .cursor_pointer()
                                    .child(self.mono("←", 12.0, c(pal.text_2)))
                                    .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                                        this.nudge_avatar(-10.0, 0.0, cx)
                                    })),
                            )
                            .child(
                                div()
                                    .cursor_pointer()
                                    .child(self.mono("→", 12.0, c(pal.text_2)))
                                    .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                                        this.nudge_avatar(10.0, 0.0, cx)
                                    })),
                            ),
                    )
                    .child(
                        div()
                            .cursor_pointer()
                            .child(self.mono("↓", 12.0, c(pal.text_2)))
                            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                                this.nudge_avatar(0.0, 10.0, cx)
                            })),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(self.mono(
                        "ZOOM, NUDGE, THEN APPLY",
                        if brass { 6. } else { 7. },
                        c(pal.text_3),
                    ))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .child(button("CANCEL", false).on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _, _, cx| this.cancel_avatar_crop(cx)),
                            ))
                            .child(button("USE PHOTO", true).on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _, _, cx| this.apply_avatar_crop(cx)),
                            )),
                    ),
            );
        panel = panel.on_mouse_down(MouseButton::Left, cx.listener(|_, _, _, _| {}));

        div()
            .absolute()
            .top(px(0.))
            .left(px(0.))
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .occlude()
            .bg(a(0x000000, 0.38))
            .child(panel)
            .into_any_element()
    }
}
