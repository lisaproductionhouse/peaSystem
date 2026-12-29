//! Biểu tượng khay hệ thống: mở lại cửa sổ, hủy hẹn giờ, thoát.
use std::{error::Error, time::Duration};

use gpui::{App, Entity};
use tray_icon::{
    BadIcon, Icon, MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent,
    menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem},
};

use crate::{app::Shell, tools::power::PowerView, window};

pub fn install(
    shell: Entity<Shell>,
    power: Entity<PowerView>,
    cx: &mut App,
) -> Result<(), Box<dyn Error>> {
    let open = MenuItem::new("Mở peaSystem", true, None);
    let cancel = MenuItem::new("Hủy hẹn giờ", false, None);
    let quit = MenuItem::new("Thoát", true, None);
    let menu = Menu::new();
    menu.append_items(&[&open, &cancel, &PredefinedMenuItem::separator(), &quit])?;
    let tray = TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_menu_on_left_click(false)
        .with_tooltip("peaSystem")
        .with_icon(icon()?)
        .build()?;
    let open_id = open.id().clone();
    let cancel_id = cancel.id().clone();
    let quit_id = quit.id().clone();

    // Tooltip và mục "Hủy" đi theo trạng thái hẹn giờ. Closure này cũng giữ icon sống.
    cx.observe(&power, move |power, cx| {
        let summary = power.read(cx).summary();
        cancel.set_enabled(summary.is_some());
        let tooltip = summary.map_or("peaSystem".into(), |s| format!("peaSystem: {s}"));
        let _ = tray.set_tooltip(Some(tooltip));
    })
    .detach();

    cx.spawn(async move |cx| {
        loop {
            cx.background_executor().timer(Duration::from_millis(150)).await;
            let mut show = false;
            while let Ok(event) = TrayIconEvent::receiver().try_recv() {
                show |= matches!(
                    event,
                    TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    }
                );
            }
            while let Ok(event) = MenuEvent::receiver().try_recv() {
                if event.id == open_id {
                    show = true;
                } else if event.id == cancel_id {
                    let _ = cx.update(|cx| power.update(cx, |p, cx| p.cancel(cx)));
                } else if event.id == quit_id {
                    let _ = cx.update(|cx| cx.quit());
                    return;
                }
            }
            if show {
                let _ = cx.update(|cx| window::show(&shell, cx));
            }
        }
    })
    .detach();
    Ok(())
}

/// Icon 32×32 vẽ bằng code: đĩa hổ phách với ký hiệu nguồn.
fn icon() -> Result<Icon, BadIcon> {
    let rgba = (0..32 * 32)
        .flat_map(|i| {
            let (x, y): (i32, i32) = (i % 32 * 2 - 31, i / 32 * 2 - 31);
            let d2 = x * x + y * y;
            let bar = x.abs() <= 3 && (-22..=0).contains(&y);
            let ring = (144..=361).contains(&d2) && !(y < 0 && x.abs() <= 7);
            match (d2 <= 961, bar || ring) {
                (false, _) => [0, 0, 0, 0],
                (true, true) => [23, 19, 10, 255],
                (true, false) => [240, 170, 60, 255],
            }
        })
        .collect::<Vec<u8>>();
    Icon::from_rgba(rgba, 32, 32)
}
