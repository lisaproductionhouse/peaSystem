//! What goes on behind the window: the ticking clock, the tray, notifications
//! and closing to the tray.

use std::{rc::Rc, time::Duration};

use chrono::{DateTime, Local};
use gpui::{Context, SystemNotification, SystemNotificationAction, Window};

use crate::{
    app::PeaSystem,
    i18n::Lang,
    model::{Action, Countdown, Outcome},
    system::{Instance, NativeWindow, Tray, TrayCommand},
};

const TICK: Duration = Duration::from_millis(200);

/// Notification tags: posting a tag again replaces the earlier one.
const REMINDER: &str = "reminder";
const RESULT: &str = "result";
/// The reminder's button.
const CANCEL: &str = "cancel";

pub fn start(instance: Instance, window: &mut Window, cx: &mut Context<PeaSystem>) {
    let native = NativeWindow::of(window);
    close_to_tray(native, window, cx);
    answer_notifications(native, cx);
    run(instance, native, cx);
}

/// Closing the window only hides it while there is something left to do.
fn close_to_tray(native: Option<NativeWindow>, window: &mut Window, cx: &mut Context<PeaSystem>) {
    let this = cx.weak_entity();
    window.on_window_should_close(cx, move |_, cx| {
        let stays = this
            .update(cx, |this, _| this.stays_in_tray())
            .unwrap_or(false);
        match native {
            Some(native) if stays => {
                // Later, outside this update: see `NativeWindow`.
                cx.spawn(async move |_| native.hide()).detach();
                false
            }
            _ => true,
        }
    });
}

/// A click on the notification opens the window; its button cancels.
fn answer_notifications(native: Option<NativeWindow>, cx: &mut Context<PeaSystem>) {
    let this = cx.weak_entity();
    cx.on_system_notification_response(move |response, cx| {
        if response.action_id.as_deref() == Some(CANCEL) {
            this.update(cx, |this, cx| this.cancel(cx)).ok();
        } else if let Some(native) = native {
            cx.spawn(async move |_| native.reveal()).detach();
        }
    });
}

fn run(instance: Instance, native: Option<NativeWindow>, cx: &mut Context<PeaSystem>) {
    cx.spawn(async move |this, cx| {
        // Calls into the tray pump window messages as well, so like those of
        // `NativeWindow` they are all made between updates.
        let Ok(labels) = this.update(cx, |this, _| this.tray_labels()) else {
            return;
        };
        if let Some(tray) = Tray::new(labels) {
            this.update(cx, |this, _| this.tray = Some(Rc::new(tray)))
                .ok();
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
                    TrayCommand::Open => {
                        if let Some(native) = native {
                            native.reveal();
                        }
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
