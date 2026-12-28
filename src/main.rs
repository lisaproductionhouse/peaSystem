#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod theme;
mod tools;
mod ui;

use gpui::{
    App, Bounds, QuitMode, TaskExt, TitlebarOptions, WindowBounds, WindowOptions, prelude::*, px,
    size,
};

fn main() {
    gpui_platform::application()
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(|cx: &mut App| {
            let bounds = Bounds::centered(None, size(px(440.), px(680.)), cx);
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                window_min_size: Some(size(px(400.), px(480.))),
                titlebar: Some(TitlebarOptions {
                    title: Some("peaSystem".into()),
                    ..Default::default()
                }),
                ..Default::default()
            };
            cx.open_window(options, |_, cx| cx.new(app::Shell::new))
                .detach_and_log_err(cx);
            cx.activate(true);
        });
}
