#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod assets;
mod background;
mod chrome;
mod clean_flow;
mod cleaner;
mod i18n;
mod model;
mod settings;
mod system;
mod theme;
mod ui;

use gpui::{App, Bounds, TitlebarOptions, WindowBounds, WindowOptions, prelude::*, px, size};
use gpui_platform::application;

/// How Windows knows the app, for instance on its notifications.
const APP_ID: &str = "peaSystem";

fn main() {
    let dry_run = std::env::args().any(|arg| arg == "--dry-run");
    // Passed by the "start with Windows" entry: begin in the tray.
    let hidden = std::env::args().any(|arg| arg == "--hidden");
    // A test run gets its own slot, so it can sit next to the real app.
    let slot = if dry_run { "peaSystem-dry-run" } else { APP_ID };
    let Some(instance) = system::Instance::claim(slot, !hidden) else {
        return;
    };

    application().with_assets(assets::Assets).run(move |cx: &mut App| {
        cx.set_app_identity(APP_ID, "peaSystem");
        system::register_toast_icon(APP_ID);

        let bounds = Bounds::centered(None, size(px(640.), px(640.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                window_min_size: Some(size(px(620.), px(520.))),
                show: !hidden,
                focus: !hidden,
                titlebar: Some(TitlebarOptions {
                    title: Some("peaSystem".into()),
                    appears_transparent: true,
                    ..Default::default()
                }),
                ..Default::default()
            },
            move |window, cx| {
                cx.new(|cx| {
                    background::start(instance, hidden, window, cx);
                    app::PeaSystem::new(window, cx, dry_run)
                })
            },
        )
        .detach_and_log_err(cx);
        if !hidden {
            cx.activate(true);
        }
    });
}
