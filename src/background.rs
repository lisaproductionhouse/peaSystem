//! What goes on behind the window: the ticking clock, the tray, notifications
//! and closing to the tray.

use std::{path::PathBuf, rc::Rc, time::Duration};

use chrono::{DateTime, Local};
use gpui::{
    AnyWindowHandle, AppContext as _, AsyncApp, Context, SystemNotification,
    SystemNotificationAction, Window,
};

use crate::{
    app::PeaSystem,
    chrome,
    cleaner::Status,
    i18n::Lang,
    model::{Action, Countdown, Outcome, Trigger},
    system::{Instance, NativeWindow, Tray, TrayCommand},
};

const TICK: Duration = Duration::from_millis(200);

/// Notification tags: posting a tag again replaces the earlier one.
const REMINDER: &str = "reminder";
const RESULT: &str = "result";
/// The reminder's button.
const CANCEL: &str = "cancel";

/// `hidden` says the window was created hidden, to start out in the tray.
pub fn start(instance: Instance, hidden: bool, window: &mut Window, cx: &mut Context<PeaSystem>) {
    let native = NativeWindow::of(window, !hidden);
    let handle = window.window_handle();
    close_to_tray(native.clone(), window, cx);
    answer_notifications(native.clone(), handle, cx);
    run(instance, hidden, native, handle, cx);
}

/// Brings the window up from the tray. Like the calls on `NativeWindow`, only
/// for use between app updates.
fn reveal(native: Option<&NativeWindow>, window: AnyWindowHandle, cx: &mut AsyncApp) {
    if let Some(native) = native {
        native.show();
    }
    // Places a window that started hidden, and takes the foreground.
    window
        .update(cx, |_, window, _| window.activate_window())
        .ok();
    if let Some(native) = native.cloned() {
        // Queued behind that placement, in case it left the window hidden.
        cx.spawn(async move |_| native.show()).detach();
    }
}

/// Closing the window only hides it while there is something left to do.
fn close_to_tray(native: Option<NativeWindow>, window: &mut Window, cx: &mut Context<PeaSystem>) {
    let this = cx.weak_entity();
    window.on_window_should_close(cx, move |_, cx| {
        let stays = this
            .update(cx, |this, _| this.stays_in_tray())
            .unwrap_or(false);
        match &native {
            Some(native) if stays => {
                // Later, outside this update: see `NativeWindow`.
                let native = native.clone();
                cx.spawn(async move |_| native.hide()).detach();
                false
            }
            _ => true,
        }
    });
}

/// A click on the notification opens the window; its button cancels.
fn answer_notifications(
    native: Option<NativeWindow>,
    window: AnyWindowHandle,
    cx: &mut Context<PeaSystem>,
) {
    let this = cx.weak_entity();
    cx.on_system_notification_response(move |response, cx| {
        if response.action_id.as_deref() == Some(CANCEL) {
            this.update(cx, |this, cx| this.cancel(cx)).ok();
        } else {
            let native = native.clone();
            cx.spawn(async move |cx| reveal(native.as_ref(), window, cx))
                .detach();
        }
    });
}

fn run(
    instance: Instance,
    hidden: bool,
    native: Option<NativeWindow>,
    window: AnyWindowHandle,
    cx: &mut Context<PeaSystem>,
) {
    cx.spawn(async move |this, cx| {
        // Calls into the tray pump window messages as well, so like those of
        // `NativeWindow` they are all made between updates.
        let Ok(labels) = this.update(cx, |this, _| this.tray_labels()) else {
            return;
        };
        match Tray::new(labels) {
            Some(tray) => {
                this.update(cx, |this, _| this.tray = Some(Rc::new(tray)))
                    .ok();
            }
            // Without a tray, nothing else could bring a hidden window up.
            None if hidden => reveal(native.as_ref(), window, cx),
            None => {}
        }

        loop {
            cx.background_executor().timer(TICK).await;

            // Held for this turn only: the view owns the tray, and dropping the
            // view at exit takes the icon down.
            let Ok(tray) = this.update(cx, |this, _| this.tray.clone()) else {
                break;
            };
            let mut commands = tray.as_ref().map_or_else(Vec::new, |tray| tray.commands());
            if instance.summoned() {
                commands.push(TrayCommand::Open);
            }
            for command in commands {
                match command {
                    TrayCommand::Open => reveal(native.as_ref(), window, cx),
                    TrayCommand::ToggleAutostart => {
                        this.update(cx, |this, _| this.toggle_autostart()).ok();
                    }
                    TrayCommand::Cancel => {
                        this.update(cx, |this, cx| this.cancel(cx)).ok();
                    }
                    TrayCommand::Quit => cx.update(|cx| cx.quit()),
                }
            }

            let Ok(labels) = this.update(cx, |this, cx| {
                this.tick(cx);
                this.tray_labels()
            }) else {
                break;
            };
            if let Some(tray) = tray {
                tray.update(labels);
            }
        }
    })
    .detach();
}

/// Measures Chrome's folders off the UI thread, one profile at a time so that
/// progress can be shown.
pub fn scan_chrome(data: PathBuf, cx: &mut Context<PeaSystem>) {
    cx.spawn(async move |this, cx| {
        let root = data.clone();
        let profiles = cx
            .background_spawn(async move { chrome::profiles(&root) })
            .await;
        let total = profiles.len();
        let mut scan = Vec::with_capacity(total);
        for profile in profiles {
            let done = scan.len();
            let shown = this.update(cx, |this, cx| {
                this.cleaner.status = Status::Scanning { done, total };
                cx.notify();
            });
            if shown.is_err() {
                return;
            }
            let measured = cx
                .background_spawn(async move {
                    let size = chrome::measure_profile(&profile.path);
                    (profile, size)
                })
                .await;
            scan.push(measured);
        }
        let (shared, ai) = cx
            .background_spawn(async move {
                let shared = chrome::dirs_size(&data, chrome::SHARED_CACHE);
                (shared, chrome::dirs_size(&data, chrome::AI_MODELS))
            })
            .await;
        this.update(cx, |this, cx| {
            this.cleaner.show(scan, shared, ai);
            cx.notify();
        })
        .ok();
    })
    .detach();
}

/// "Shutdown in 5 min", with a button to call it off.
pub fn remind(countdown: Countdown, now: DateTime<Local>, lang: Lang, cx: &mut Context<PeaSystem>) {
    let t = lang.text();
    // Fewer than five when the reminder was switched on late.
    let minutes = countdown.seconds_left(now).div_ceil(60);
    let title = t
        .reminder_title
        .replace("{action}", t.actions[countdown.action as usize])
        .replace("{minutes}", &minutes.to_string());
    let time = countdown.at.format("%H:%M:%S").to_string();
    cx.show_system_notification(SystemNotification {
        tag: REMINDER.into(),
        title: title.into(),
        body: t.reminder_body.replace("{time}", &time).into(),
        actions: vec![SystemNotificationAction {
            id: CANCEL.into(),
            label: t.cancel_timer.into(),
        }],
    });
}

pub fn withdraw_reminder(cx: &mut Context<PeaSystem>) {
    cx.dismiss_system_notification(REMINDER).detach();
}

pub fn warn_battery(trigger: Trigger, percent: u8, lang: Lang, cx: &mut Context<PeaSystem>) {
    let t = lang.text();
    let (title, body) = match trigger {
        Trigger::BatteryFull => (t.full_title, t.full_body),
        Trigger::BatteryCritical => (t.critical_title, t.critical_body),
    };
    cx.show_system_notification(SystemNotification {
        tag: battery_tag(trigger).into(),
        title: title.replace("{percent}", &percent.to_string()).into(),
        body: body.into(),
        actions: Vec::new(),
    });
}

pub fn withdraw_battery_warning(trigger: Trigger, cx: &mut Context<PeaSystem>) {
    cx.dismiss_system_notification(battery_tag(trigger))
        .detach();
}

fn battery_tag(trigger: Trigger) -> &'static str {
    match trigger {
        Trigger::BatteryFull => "battery-full",
        Trigger::BatteryCritical => "battery-critical",
    }
}

/// Says when a timer did not do its job, as the window may well be hidden.
pub fn report(action: Action, outcome: &Outcome, lang: Lang, cx: &mut Context<PeaSystem>) {
    let t = lang.text();
    let (title, body) = match outcome {
        Outcome::Missed => (t.done_missed, t.missed_detail.to_string()),
        Outcome::Failed(error) => (t.done_failed, error.clone()),
        Outcome::Sent | Outcome::DryRun => return,
    };
    cx.show_system_notification(SystemNotification {
        tag: RESULT.into(),
        title: title.replace("{action}", t.actions[action as usize]).into(),
        body: body.into(),
        actions: Vec::new(),
    });
}
