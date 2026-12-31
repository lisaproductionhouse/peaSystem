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
    /// A pinned Chrome profile, by folder.
    OpenProfile(String),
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
    pub profiles_heading: &'static str,
    /// Folder and name of each pinned Chrome profile.
    pub profiles: Vec<(String, String)>,
}

/// The menu items that change or are listened to.
struct Items {
    open: MenuItem,
    cancel: MenuItem,
    autostart: CheckMenuItem,
    quit: MenuItem,
    profiles: Vec<(MenuItem, String)>,
}

fn build_menu(labels: &TrayLabels) -> Option<(Menu, Items)> {
    let menu = Menu::new();
    let mut profiles = Vec::new();
    if !labels.profiles.is_empty() {
        let heading = MenuItem::new(labels.profiles_heading, false, None);
        menu.append(&heading).ok()?;
        for (folder, name) in &labels.profiles {
            // A lone `&` would mark a keyboard shortcut.
            let item = MenuItem::new(name.replace('&', "&&"), true, None);
            menu.append(&item).ok()?;
            profiles.push((item, folder.clone()));
        }
        menu.append(&PredefinedMenuItem::separator()).ok()?;
    }
    let open = MenuItem::new(labels.open, true, None);
    let cancel = MenuItem::new(labels.cancel, labels.can_cancel, None);
    let autostart = CheckMenuItem::new(labels.autostart, true, labels.autostart_on, None);
    let quit = MenuItem::new(labels.quit, true, None);
    menu.append_items(&[
        &open,
        &cancel,
        &PredefinedMenuItem::separator(),
        &autostart,
        &PredefinedMenuItem::separator(),
        &quit,
    ])
    .ok()?;
    let items = Items {
        open,
        cancel,
        autostart,
        quit,
        profiles,
    };
    Some((menu, items))
}

pub struct Tray {
    icon: TrayIcon,
    /// The menu items, and the labels they were last given.
    state: RefCell<(Items, TrayLabels)>,
}

impl Tray {
    /// `None` if Windows will not take the icon; closing the window then quits.
    pub fn new(labels: TrayLabels) -> Option<Self> {
        let (menu, items) = build_menu(&labels)?;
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
            state: RefCell::new((items, labels)),
        })
    }

    pub fn update(&self, labels: TrayLabels) {
        let mut state = self.state.borrow_mut();
        let (items, shown) = &mut *state;
        // A new language or other pins: the menu is made anew.
        if (shown.open != labels.open || shown.profiles != labels.profiles)
            && let Some((menu, fresh)) = build_menu(&labels)
        {
            self.icon.set_menu(Some(Box::new(menu)));
            *items = fresh;
        }
        if shown.can_cancel != labels.can_cancel {
            items.cancel.set_enabled(labels.can_cancel);
        }
        // A click flips the tick by itself, so follow what really took effect.
        if items.autostart.is_checked() != labels.autostart_on {
            items.autostart.set_checked(labels.autostart_on);
        }
        // The tooltip changes every second during a countdown.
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
        let state = self.state.borrow();
        let items = &state.0;
        let picks = MenuEvent::receiver().try_iter().filter_map(|event| {
            let id = &event.id;
            if id == items.open.id() {
                Some(TrayCommand::Open)
            } else if id == items.cancel.id() {
                Some(TrayCommand::Cancel)
            } else if id == items.autostart.id() {
                Some(TrayCommand::ToggleAutostart)
            } else if id == items.quit.id() {
                Some(TrayCommand::Quit)
            } else {
                let picked = items.profiles.iter().find(|(item, _)| item.id() == id);
                picked.map(|(_, folder)| TrayCommand::OpenProfile(folder.clone()))
            }
        });
        clicks.chain(picks).collect()
    }
}
