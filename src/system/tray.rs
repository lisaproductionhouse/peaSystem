//! The tray icon and its menu.

use std::cell::RefCell;

use tray_icon::{
    Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent,
    menu::{CheckMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem},
};
use windows::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_CXSMICON};

pub enum TrayCommand {
    Open,
    Cancel,
    ToggleAutostart,
    Quit,
}

/// Everything the tray currently says.
#[derive(Clone, PartialEq)]
pub struct TrayLabels {
    pub tooltip: String,
    pub open: &'static str,
    pub cancel: &'static str,
    pub quit: &'static str,
    pub autostart: &'static str,
    /// Ticks "start with Windows".
    pub autostart_on: bool,
    /// Greys out "cancel" while nothing is counting down.
    pub can_cancel: bool,
}

pub struct Tray {
    icon: TrayIcon,
    open: MenuItem,
    cancel: MenuItem,
    autostart: CheckMenuItem,
    quit: MenuItem,
    shown: RefCell<TrayLabels>,
}

impl Tray {
    /// `None` if Windows will not take the icon; closing the window then quits.
    pub fn new(labels: TrayLabels) -> Option<Self> {
        let open = MenuItem::new(labels.open, true, None);
        let cancel = MenuItem::new(labels.cancel, labels.can_cancel, None);
        let autostart = CheckMenuItem::new(labels.autostart, true, labels.autostart_on, None);
        let quit = MenuItem::new(labels.quit, true, None);
        let menu = Menu::new();
        menu.append_items(&[
            &open,
            &cancel,
            &PredefinedMenuItem::separator(),
            &autostart,
            &PredefinedMenuItem::separator(),
            &quit,
        ])
        .ok()?;

        let size = unsafe { GetSystemMetrics(SM_CXSMICON) } as u32;
        let icon = TrayIconBuilder::new()
            // Resource 1, the icon `app.rc` puts in the executable.
            .with_icon(Icon::from_resource(1, Some((size, size))).ok()?)
            .with_tooltip(&labels.tooltip)
            .with_menu(Box::new(menu))
            .with_menu_on_left_click(false)
            .build()
            .ok()?;

        Some(Self {
            icon,
            open,
            cancel,
            autostart,
            quit,
            shown: RefCell::new(labels),
        })
    }

    pub fn update(&self, labels: TrayLabels) {
        // The tooltip changes every second during a countdown, the menu rarely.
        let mut shown = self.shown.borrow_mut();
        if shown.open != labels.open {
            // The language changed, and with it every item.
            self.open.set_text(labels.open);
            self.cancel.set_text(labels.cancel);
            self.autostart.set_text(labels.autostart);
            self.quit.set_text(labels.quit);
        }
        // A click flips the tick by itself, so follow what really took effect.
        if self.autostart.is_checked() != labels.autostart_on {
            self.autostart.set_checked(labels.autostart_on);
        }
        if shown.can_cancel != labels.can_cancel {
            self.cancel.set_enabled(labels.can_cancel);
        }
        if shown.tooltip != labels.tooltip {
            self.icon.set_tooltip(Some(&labels.tooltip)).ok();
        }
        *shown = labels;
    }

    /// Clicks on the icon and picks from its menu since the last call.
    pub fn commands(&self) -> Vec<TrayCommand> {
        let clicks = TrayIconEvent::receiver()
            .try_iter()
            .filter_map(|event| match event {
                TrayIconEvent::Click {
                    button: MouseButton::Left,
                    button_state: MouseButtonState::Up,
                    ..
                } => Some(TrayCommand::Open),
                _ => None,
            });
        let picks = MenuEvent::receiver().try_iter().filter_map(|event| {
            if event.id == *self.open.id() {
                Some(TrayCommand::Open)
            } else if event.id == *self.cancel.id() {
                Some(TrayCommand::Cancel)
            } else if event.id == *self.autostart.id() {
                Some(TrayCommand::ToggleAutostart)
            } else if event.id == *self.quit.id() {
                Some(TrayCommand::Quit)
            } else {
                None
            }
        });
        clicks.chain(picks).collect()
    }
}
