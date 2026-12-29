#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod theme;
mod tools;
mod tray;
mod ui;
mod window;

use gpui::{App, QuitMode, prelude::*};

fn main() {
    gpui_platform::application()
        // Tự quyết lúc thoát: đang hẹn giờ thì đóng cửa sổ vẫn chạy trong khay.
        .with_quit_mode(QuitMode::Explicit)
        .run(|cx: &mut App| {
            let shell = cx.new(app::Shell::new);
            let power = shell.read(cx).power.clone();
            let alert_shell = shell.clone();
            cx.subscribe(&power, move |_, _: &tools::power::Alert, cx| {
                window::show(&alert_shell, cx)
            })
            .detach();
            tray::install(shell.clone(), power, cx).expect("không tạo được biểu tượng khay");
            window::show(&shell, cx);
        });
}
