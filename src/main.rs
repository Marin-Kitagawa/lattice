#![recursion_limit = "512"]
#![windows_subsystem = "windows"]
#![allow(dead_code)]

mod app;
mod bridge;
mod charts;
mod cloud;
mod db;
mod files;
mod fonts;
mod icons;
mod model;
mod state;
mod text_input;
mod theme;
mod update;
mod views;

use gpui_kit::*;
use state::Lattice;

fn run_cli() -> Option<i32> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        return None;
    }
    match args[0].as_str() {
        "--version" | "-V" => {
            println!("lattice {}", env!("CARGO_PKG_VERSION"));
            Some(0)
        }
        "--help" | "-h" => {
            println!(
                "Lattice {}\n\nUSAGE:\n  lattice                       Open the app\n  lattice --capture <text>      Capture a task into the signed-in ledger and exit\n  lattice --version             Print the version\n  lattice --help                Show this help\n\nQuick capture grammar: #tag  !p0..!p5  @project  due:today|tomorrow|YYYY-MM-DD  start:...",
                env!("CARGO_PKG_VERSION")
            );
            Some(0)
        }
        "--capture" | "-c" => {
            let text = args[1..].join(" ");
            match capture_from_cli(&text) {
                Ok(id) => {
                    println!("Captured #{id}");
                    Some(0)
                }
                Err(err) => {
                    eprintln!("lattice: {err}");
                    Some(1)
                }
            }
        }
        _ => None,
    }
}

fn capture_from_cli(text: &str) -> Result<i64, String> {
    let db = db::Database::open().map_err(|err| err.to_string())?;
    let account: i64 = db
        .get_setting("session")
        .and_then(|session| session.parse::<i64>().ok())
        .ok_or_else(|| "No signed-in account in lattice.db; sign in from the app first.".to_string())?;
    let (_, _, projects) = db.load_org(account).map_err(|err| err.to_string())?;
    let parsed = views::quick_capture::parse_quick_capture(text, &projects)
        .ok_or_else(|| "A task title is required.".to_string())?;
    let project_ids: Vec<i64> = if !parsed.project_ids.is_empty() {
        parsed.project_ids.clone()
    } else {
        projects.first().map(|project| project.id).into_iter().collect()
    };
    let id = db
        .insert_task(
            account,
            None,
            &project_ids,
            &parsed.title,
            parsed.priority,
            &parsed.tags,
        )
        .map_err(|err| err.to_string())?;
    if !parsed.due_date.is_empty() || !parsed.start_date.is_empty() {
        let _ = db.set_task_planning(id, &parsed.due_date, &parsed.start_date);
    }
    Ok(id)
}

fn main() {
    if let Some(code) = run_cli() {
        std::process::exit(code);
    }
    gpui_kit::application().run(|cx| {
        gpui_kit::init(cx);
        fonts::load(cx);
        let app = cx.new(Lattice::new);
        let palette_weak = app.downgrade();
        macro_rules! palette_action {
            ($ty:ty, $body:expr) => {{
                let weak = palette_weak.clone();
                cx.on_action(move |_: &$ty, cx| {
                    let weak = weak.clone();
                    cx.defer(move |cx| {
                        if let Some(handle) = cx.active_window() {
                            if let Some(window) = handle.downcast::<gpui_kit::base::Root>() {
                                let weak = weak.clone();
                                let _ = window.update(cx, move |_root, window, cx| {
                                    let _ = weak.update(cx, |this, cx| {
                                        let handler: fn(
                                            &mut Lattice,
                                            &mut Window,
                                            &mut Context<Lattice>,
                                        ) = $body;
                                        handler(this, window, cx);
                                    });
                                });
                            }
                        }
                    });
                });
            }};
        }
        palette_action!(state::OpenCommandPalette, |this, window, cx| {
            if this.palette_open {
                this.close_palette(cx);
            } else {
                this.open_palette(window, cx);
            }
        });
        palette_action!(state::OpenQuickCapture, |this, window, cx| {
            if this.quick_capture_open {
                this.close_quick_capture(cx);
            } else {
                this.open_quick_capture(window, cx);
            }
        });
        palette_action!(state::ShowShortcuts, |this, window, cx| {
            if this.shortcuts_open {
                this.close_shortcuts(cx);
            } else {
                this.open_shortcuts(window, cx);
            }
        });
        palette_action!(state::NavOverview, |this, _window, cx| this.go(state::Page::Overview, cx));
        palette_action!(state::NavToday, |this, _window, cx| this.go(state::Page::Today, cx));
        palette_action!(state::NavTasks, |this, _window, cx| this.go(state::Page::Tasks, cx));
        palette_action!(state::NavBoard, |this, _window, cx| this.go(state::Page::Board, cx));
        palette_action!(state::NavHabits, |this, _window, cx| this.go(state::Page::Habits, cx));
        palette_action!(state::NavMood, |this, _window, cx| this.go(state::Page::Mood, cx));
        palette_action!(state::NavReading, |this, _window, cx| this.go(state::Page::Reading, cx));
        palette_action!(state::NavJourneys, |this, _window, cx| this.go(state::Page::Journeys, cx));
        palette_action!(state::NavInsights, |this, _window, cx| this.go(state::Page::Insights, cx));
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
            apply_window_icon(_window);
            cx.activate(true);
            app.clone()
        })
        .expect("lattice: failed to open window");
    });
}

/// The executable icon is enough for Explorer, but Windows task switching uses
/// the window's own icon. GPUI registers a class with the generic icon, so set
/// both sizes explicitly after the window exists.
#[cfg(windows)]
fn apply_window_icon(window: &Window) {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};

    const WM_SETICON: u32 = 0x0080;
    const IMAGE_ICON: u32 = 1;
    const LR_SHARED: u32 = 0x8000;

    #[link(name = "user32")]
    unsafe extern "system" {
        fn SendMessageW(hwnd: isize, msg: u32, wparam: usize, lparam: isize) -> isize;
        fn LoadImageW(
            instance: isize,
            name: *const u16,
            kind: u32,
            cx: i32,
            cy: i32,
            flags: u32,
        ) -> isize;
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetModuleHandleW(name: *const u16) -> isize;
    }

    let Ok(handle) = HasWindowHandle::window_handle(window) else {
        return;
    };
    let RawWindowHandle::Win32(win32) = handle.as_raw() else {
        return;
    };
    let hwnd = win32.hwnd.get();

    unsafe {
        let instance = GetModuleHandleW(std::ptr::null());
        for (slot, size) in [(1usize, 32i32), (0usize, 16i32)] {
            let icon = LoadImageW(
                instance,
                1usize as *const u16,
                IMAGE_ICON,
                size,
                size,
                LR_SHARED,
            );
            if icon != 0 {
                SendMessageW(hwnd, WM_SETICON, slot, icon);
            }
        }
    }
}

#[cfg(not(windows))]
fn apply_window_icon(_window: &Window) {}

/// Toggle between maximized and restored using the native window state so the
/// custom titlebar button can always bring a maximized window back.
#[cfg(windows)]
pub(crate) fn toggle_window_zoom(window: &Window) {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};

    const SW_RESTORE: i32 = 9;

    #[link(name = "user32")]
    unsafe extern "system" {
        fn IsZoomed(hwnd: isize) -> i32;
        fn ShowWindowAsync(hwnd: isize, cmd: i32) -> i32;
    }

    let Ok(handle) = HasWindowHandle::window_handle(window) else {
        window.zoom_window();
        return;
    };
    let RawWindowHandle::Win32(win32) = handle.as_raw() else {
        window.zoom_window();
        return;
    };
    let hwnd = win32.hwnd.get();
    let zoomed = unsafe { IsZoomed(hwnd) != 0 };
    if zoomed {
        // Restore asynchronously too, so GPUI receives WM_SIZE and reflows the
        // whole shell (including the right rail and titlebar controls).
        unsafe {
            ShowWindowAsync(hwnd, SW_RESTORE);
        }
    } else {
        // Use GPUI's asynchronous maximize so its layout receives the new bounds.
        window.zoom_window();
    }
}

#[cfg(not(windows))]
pub(crate) fn toggle_window_zoom(window: &Window) {
    window.zoom_window();
}

