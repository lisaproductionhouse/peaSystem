#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod assets;
mod i18n;
mod model;
mod system;
mod theme;
mod ui;

use gpui::{App, Bounds, TitlebarOptions, WindowBounds, WindowOptions, prelude::*, px, size};
use gpui_platform::application;

fn main() {
    application().with_assets(assets::Assets).run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(640.), px(640.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                window_min_size: Some(size(px(620.), px(520.))),
                titlebar: Some(TitlebarOptions {
                    title: Some("peaSystem".into()),
                    appears_transparent: true,
                    ..Default::default()
                }),
                ..Default::default()
            },
            |window, cx| cx.new(|cx| app::PeaSystem::new(window, cx)),
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
