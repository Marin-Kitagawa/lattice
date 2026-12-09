#![recursion_limit = "512"]
#![windows_subsystem = "windows"]
#![allow(dead_code)]

mod app;
mod charts;
mod cloud;
mod db;
mod fonts;
mod icons;
mod model;
mod state;
mod theme;
mod views;

use gpui_kit::*;
use state::Lattice;

fn main() {
    gpui_kit::application().run(|cx| {
        gpui_kit::init(cx);
        fonts::load(cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::centered(None, size(px(1464.), px(944.)), cx)),
            window_min_size: Some(size(px(1380.), px(880.))),
            titlebar: Some(TitlebarOptions {
                title: Some("Lattice".into()),
                appears_transparent: true,
                traffic_light_position: None,
            }),
            window_background: WindowBackgroundAppearance::Opaque,
            ..Default::default()
        };
        gpui_kit::open_window(options, cx, move |_window, cx| {
            let app = cx.new(Lattice::new);
            cx.activate(true);
            app
        })
        .expect("lattice: failed to open window");
    });
}
