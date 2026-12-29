#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod config;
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
            // Windows chỉ hiện toast cho ứng dụng đã khai báo danh tính.
            cx.set_app_identity("peaSystem.App", "peaSystem");
            if config::load::<Option<bool>>("theme") == Some(false) {
                theme::toggle();
            }
            let shell = cx.new(app::Shell::new);
            let power = shell.read(cx).power.clone();
            let alert_shell = shell.clone();
            cx.subscribe(&power, move |_, _: &tools::power::Alert, cx| {
                window::show(&alert_shell, cx)
            })
            .detach();

            // Bấm toast: mở cửa sổ, hoặc hủy hẹn giờ nếu bấm nút Hủy.
            let (toast_shell, toast_power) = (shell.clone(), power.clone());
            cx.on_system_notification_response(move |response, cx| {
                let cancel = response
                    .action_id
                    .is_some_and(|id| id.to_string() == tools::power::CANCEL_ACTION);
                if cancel {
                    toast_power.update(cx, |power, cx| power.cancel(cx));
                } else {
                    window::show(&toast_shell, cx);
                }
            });

            tray::install(shell.clone(), power, cx).expect("không tạo được biểu tượng khay");
            window::show(&shell, cx);
        });
}
