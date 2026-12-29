//! Cửa sổ chính: mở mới hoặc đưa lên trước.
use gpui::{
    App, Bounds, Entity, TaskExt, TitlebarOptions, WindowBounds, WindowOptions, prelude::*, px,
    size,
};

use crate::app::Shell;

pub fn show(shell: &Entity<Shell>, cx: &mut App) {
    if let Some(handle) = cx.windows().first().copied() {
        let _ = handle.update(cx, |_, window, _| window.activate_window());
    } else {
        open(shell.clone(), cx);
    }
    cx.activate(true);
}

fn open(shell: Entity<Shell>, cx: &mut App) {
    let bounds = Bounds::centered(None, size(px(680.), px(740.)), cx);
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        window_min_size: Some(size(px(580.), px(520.))),
        titlebar: Some(TitlebarOptions {
            title: Some("peaSystem".into()),
            ..Default::default()
        }),
        ..Default::default()
    };
    cx.open_window(options, move |window, cx| {
        let power = shell.read(cx).power.clone();
        window.on_window_should_close(cx, move |_, cx| {
            // Đang hẹn giờ: chỉ đóng cửa sổ, app ở lại khay. Không thì thoát hẳn.
            if !power.read(cx).is_running() {
                cx.quit();
            }
            true
        });
        shell
    })
    .detach_and_log_err(cx);
}
