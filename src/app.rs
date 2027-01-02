use std::{path::PathBuf, rc::Rc};

use chrono::Local;
use gpui::{
    Context, FocusHandle, KeyDownEvent, MouseButton, MouseMoveEvent, Pixels, Task, Window, div,
    prelude::*, px,
};

use crate::{
    background, chrome,
    cleaner::{Cleaner, Stage, Status},
    i18n::Lang,
    model::{
        Action, BackgroundTask, Battery, Countdown, Due, Outcome, Phase, TaskChange, TimeInput,
        default_tasks, hms,
    },
    settings::{self, Settings},
    system::{self, KeepAwake, Tray, TrayLabels},
    theme::Theme,
    ui,
};

/// Distance the swipe knob can travel.
pub const SWIPE_TRAVEL: f32 = 130.;

#[derive(Clone, Copy, PartialEq)]
pub enum View {
    Timer,
    Cleaner,
}

pub struct PeaSystem {
    pub view: View,
    pub cleaner: Cleaner,
    /// Whether the settings card is showing.
    pub settings_open: bool,
    ticks: u32,
    /// The clean-up under way, which dropping stops.
    pub cleaning: Option<Task<()>>,
    /// Folder and name of each pinned Chrome profile, for the tray.
    pub pinned_profiles: Vec<(String, String)>,
    pub dark: bool,
    pub lang: Lang,
    pub action: Action,
    pub time: TimeInput,
    pub focus: [FocusHandle; 3],
    pub tasks: Vec<BackgroundTask>,
    pub phase: Phase,
    /// Started with `--dry-run`: count down as usual, but run nothing.
    pub dry_run: bool,
    /// False when Windows has hibernation switched off.
    pub can_hibernate: bool,
    /// The latest reading; `None` on a PC without a battery.
    pub battery: Option<Battery>,
    /// Holds the PC awake while a countdown runs.
    awake: Option<KeepAwake>,
    /// Whether this countdown's reminder has gone out.
    reminded: bool,
    pub tray: Option<Rc<Tray>>,
    /// Whether this copy starts with Windows.
    autostart: bool,
    settings_path: Option<PathBuf>,
    /// Whether a failed save has been reported.
    warned_unsaved: bool,
    /// The settings as last written there.
    saved: Settings,
    pub reminder: bool,
    /// How far left the swipe knob has been dragged.
    pub swiped: f32,
    swipe_from: Option<Pixels>,
    root: FocusHandle,
}

impl PeaSystem {
    pub fn new(window: &mut Window, cx: &mut Context<Self>, dry_run: bool) -> Self {
        let root = cx.focus_handle();
        // So that Enter and Esc work before anything has been clicked.
        window.focus(&root, cx);

        let settings_path = settings::path();
        if let (Some(old), Some(path)) = (settings::old_path(), &settings_path) {
            // A debug build runs from `target`, so it leaves the file for the
            // real app to take.
            settings::migrate(&old, path, !cfg!(debug_assertions));
        }
        let saved = settings_path
            .as_deref()
            .map_or_else(Settings::default, settings::load);
        let can_hibernate = system::hibernate_available();
        // Hibernation may have been switched off since it was picked.
        let action = match saved.action {
            Action::Hibernate if !can_hibernate => Action::Sleep,
            action => action,
        };
        let mut tasks = default_tasks();
        tasks.retain(|task| saved.tasks.contains(&task.trigger));

        cx.on_app_quit(|this, cx| {
            this.persist(cx);
            async {}
        })
        .detach();

        Self {
            view: View::Timer,
            settings_open: false,
            cleaner: Cleaner {
                pinned: saved.pinned.clone(),
                order: saved.order,
                ..Cleaner::default()
            },
            pinned_profiles: named_pins(&saved.pinned),
            ticks: 0,
            cleaning: None,
            dark: saved.dark,
            lang: saved.lang,
            action,
            time: TimeInput::new(saved.seconds),
            focus: std::array::from_fn(|_| cx.focus_handle()),
            tasks,
            phase: Phase::Idle,
            dry_run,
            can_hibernate,
            battery: system::read_battery(),
            awake: None,
            reminded: false,
            tray: None,
            autostart: system::autostart_enabled(),
            settings_path,
            warned_unsaved: false,
            reminder: saved.reminder,
            saved,
            swiped: 0.,
            swipe_from: None,
            root,
        }
    }

    /// Called several times a second.
    pub fn tick(&mut self, cx: &mut Context<Self>) {
        self.watch_battery(cx);
        self.ticks = self.ticks.wrapping_add(1);
        // Every couple of seconds, and only while someone is looking.
        if self.view == View::Cleaner && self.ticks.is_multiple_of(10) {
            self.cleaner.chrome_running = system::chrome_running();
            self.refresh_open_windows(cx);
            // Quit before being asked to: nothing is in the way any more.
            let asked = matches!(self.cleaner.stage, Stage::ChromeOpen { .. });
            if asked && !self.cleaner.chrome_running {
                self.cleaner.stage = Stage::Confirming;
            }
        }
        if let Phase::Running(countdown) = self.phase {
            let now = Local::now();
            match countdown.due(now) {
                Due::NotYet => {
                    if self.reminder && !self.reminded && countdown.in_reminder_window(now) {
                        self.reminded = true;
                        background::remind(countdown, now, self.lang, cx);
                    }
                }
                Due::Now => self.fire(countdown.action, cx),
                Due::Missed => self.finish(countdown.action, Outcome::Missed, cx),
            }
        }
        // The clock and the countdown move even when nothing else changes.
        cx.notify();
        self.persist(cx);
    }

    /// Writes the settings out if anything in them has changed.
    fn persist(&mut self, cx: &mut Context<Self>) {
        let settings = Settings {
            dark: self.dark,
            lang: self.lang,
            action: self.action,
            seconds: self.time.total(),
            reminder: self.reminder,
            tasks: self.tasks.iter().map(|task| task.trigger).collect(),
            pinned: self.cleaner.pinned.clone(),
            order: self.cleaner.order,
        };
        if settings == self.saved {
            return;
        }
        if let Some(path) = &self.settings_path
            && settings::save(path, &settings).is_err()
            && !self.warned_unsaved
        {
            // Most likely the app sits in a folder it may not write to.
            self.warned_unsaved = true;
            background::say(self.lang.text().save_failed, cx);
        }
        self.saved = settings;
    }

    pub fn show_view(&mut self, view: View, window: &mut Window, cx: &mut Context<Self>) {
        self.view = view;
        // A focused time field may be gone now; keys should still be heard.
        window.focus(&self.root, cx);
        if view == View::Cleaner {
            self.cleaner.chrome_running = system::chrome_running();
            self.refresh_open_windows(cx);
            if self.cleaner.status == Status::Idle {
                self.scan_chrome(cx);
            }
        }
        cx.notify();
    }

    pub fn toggle_pin(&mut self, folder: &str, cx: &mut Context<Self>) {
        self.cleaner.toggle_pin(folder);
        self.refresh_pins();
        cx.notify();
    }

    /// Names can change in Chrome, and profiles can be deleted there.
    pub fn refresh_pins(&mut self) {
        self.pinned_profiles = named_pins(&self.cleaner.pinned);
    }

    pub fn open_profile(&mut self, folder: &str, cx: &mut Context<Self>) {
        let t = self.lang.text();
        // The tray still offers profiles during a clean-up, which a new
        // Chrome would get in the way of.
        if self.cleaner.stage.busy() {
            background::say(t.busy_cleaning, cx);
            return;
        }
        let folder = folder.to_string();
        // After this update, on the UI thread: see `open_chrome_profile`.
        cx.spawn(async move |this, cx| {
            if !system::open_chrome_profile(&folder) {
                this.update(cx, |_, cx| background::say(t.chrome_not_found, cx))
                    .ok();
            }
        })
        .detach();
    }

    /// Finds the profiles with a window up, after this update, as that reaches
    /// into other processes.
    fn refresh_open_windows(&self, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            let ids = system::chrome_window_ids();
            this.update(cx, |this, cx| {
                this.cleaner.open_windows = ids;
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    pub fn toggle_autostart(&mut self) {
        system::set_autostart(!self.autostart);
        self.autostart = system::autostart_enabled();
    }

    fn watch_battery(&mut self, cx: &mut Context<Self>) {
        self.battery = system::read_battery();
        let Some(battery) = self.battery else { return };
        for task in &mut self.tasks {
            match task.observe(battery) {
                Some(TaskChange::Fired) => {
                    background::warn_battery(task.trigger, battery.percent, self.lang, cx);
                }
                Some(TaskChange::Rearmed) => background::withdraw_battery_warning(task.trigger, cx),
                None => {}
            }
        }
    }

    /// The countdown reached zero: run the action.
    fn fire(&mut self, action: Action, cx: &mut Context<Self>) {
        if self.dry_run {
            self.finish(action, Outcome::DryRun, cx);
            return;
        }
        // First, so that nothing holds the PC awake when it is asked to sleep.
        self.finish(action, Outcome::Sent, cx);

        // In the background, because sleeping only returns after the PC wakes.
        let command = cx.background_spawn(async move { system::perform(action) });
        cx.spawn(async move |this, cx| {
            let Err(error) = command.await else { return };
            this.update(cx, |this, cx| {
                // Unless the screen has moved on in the meantime.
                if matches!(this.phase, Phase::Done(done, Outcome::Sent) if done == action) {
                    this.finish(action, Outcome::Failed(error.message()), cx);
                }
            })
            .ok();
        })
        .detach();
    }

    fn finish(&mut self, action: Action, outcome: Outcome, cx: &mut Context<Self>) {
        self.reset_swipe();
        self.set_phase(Phase::Done(action, outcome.clone()), cx);
        background::report(action, &outcome, self.lang, cx);
    }

    /// The only way the phase changes, so that the PC is held awake exactly
    /// while a countdown runs.
    fn set_phase(&mut self, phase: Phase, cx: &mut Context<Self>) {
        if self.is_running() && !matches!(phase, Phase::Running(_)) {
            background::withdraw_reminder(cx);
        }
        self.awake = match phase {
            Phase::Running(_) => KeepAwake::request("peaSystem countdown"),
            _ => None,
        };
        self.phase = phase;
        cx.notify();
    }

    fn reset_swipe(&mut self) {
        self.swipe_from = None;
        self.swiped = 0.;
    }

    pub fn cancel(&mut self, cx: &mut Context<Self>) {
        if self.is_running() {
            self.reset_swipe();
            self.set_phase(Phase::Idle, cx);
        }
    }

    /// Whether closing the window should leave the app in the tray: there is a
    /// countdown to run or a battery to watch.
    pub fn stays_in_tray(&self) -> bool {
        let watching = self.battery.is_some() && !self.tasks.is_empty();
        let working = self.is_running() || self.cleaner.stage.busy();
        // Pinned profiles are there to be opened from the tray.
        let offering = !self.pinned_profiles.is_empty();
        self.tray.is_some() && (working || watching || offering)
    }

    pub fn tray_labels(&self) -> TrayLabels {
        let t = self.lang.text();
        let tooltip = match self.phase {
            Phase::Running(countdown) => t
                .tray_running
                .replace("{action}", t.actions[countdown.action as usize])
                .replace("{time}", &hms(countdown.seconds_left(Local::now()))),
            _ => "peaSystem".to_string(),
        };
        TrayLabels {
            tooltip,
            open: t.open_app,
            cancel: t.cancel_timer,
            quit: t.quit,
            autostart: t.start_with_windows,
            autostart_on: self.autostart,
            can_cancel: self.is_running(),
            profiles_heading: t.chrome_profiles,
            profiles: self.pinned_profiles.clone(),
        }
    }

    pub fn is_running(&self) -> bool {
        matches!(self.phase, Phase::Running(_))
    }

    /// Shared by the round button and the Enter key.
    pub fn press_start(&mut self, cx: &mut Context<Self>) {
        let total = self.time.total();
        match self.phase {
            Phase::Idle if total > 0 => {
                self.reminded = false;
                let countdown = Countdown::new(self.action, total, Local::now());
                self.set_phase(Phase::Running(countdown), cx);
            }
            Phase::Done(..) => self.set_phase(Phase::Idle, cx),
            _ => {}
        }
    }

    pub fn swipe_start(&mut self, x: Pixels) {
        self.swipe_from = Some(x);
    }

    fn swipe_move(&mut self, event: &MouseMoveEvent, cx: &mut Context<Self>) {
        let Some(from) = self.swipe_from else { return };
        if event.pressed_button != Some(MouseButton::Left) {
            self.swipe_end(cx);
            return;
        }
        self.swiped = f32::from(from - event.position.x).clamp(0., SWIPE_TRAVEL);
        cx.notify();
    }

    fn swipe_end(&mut self, cx: &mut Context<Self>) {
        if self.swipe_from.take().is_none() {
            return;
        }
        if self.swiped >= SWIPE_TRAVEL * 0.7 {
            self.cancel(cx);
        }
        self.swiped = 0.;
        cx.notify();
    }
}

impl Render for PeaSystem {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::new(self.dark);
        let t = self.lang.text();
        let running = self.is_running();
        let panel = div()
            .flex_1()
            .min_h(px(0.))
            .flex()
            .flex_col()
            .rounded(px(14.))
            .border_1()
            .border_color(theme.border)
            .bg(theme.surface);
        let panel = if self.view == View::Cleaner {
            panel.child(ui::cleaner_view(self, theme, cx))
        } else {
            // Locked while the countdown runs, so the screen matches what was started.
            let pickers = div()
                .relative()
                .flex()
                .flex_col()
                .gap(px(6.))
                .child(ui::section_title(t.action, theme))
                .child(ui::action_grid(self, theme, cx))
                .child(ui::section_title(t.quick_presets, theme))
                .child(ui::preset_row(self, theme, cx))
                .child(ui::section_title(t.custom_time, theme))
                .child(ui::time_fields(self, theme, cx))
                .when(running, |this| {
                    this.opacity(0.5)
                        .child(div().absolute().top_0().left_0().size_full().occlude())
                });

            let content = div()
                .id("content")
                .flex_1()
                .min_h(px(0.))
                .overflow_y_scroll()
                .flex()
                .flex_col()
                .gap(px(6.))
                .px(px(12.))
                .pt(px(10.))
                .child(pickers)
                .child(ui::task_list(self, theme, cx));

            panel.child(content).child(ui::bottom_bar(self, theme, cx))
        };

        div()
            .track_focus(&self.root)
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                let timer = this.view == View::Timer;
                match event.keystroke.key.as_str() {
                    "escape" if this.settings_open => {
                        this.settings_open = false;
                        cx.notify();
                    }
                    "escape" if timer => this.cancel(cx),
                    "enter" if timer => this.press_start(cx),
                    // Backs out of a question first, then leaves the screen.
                    "escape" => match this.cleaner.stage {
                        Stage::Picking | Stage::Cleaning { .. } => {
                            this.show_view(View::Timer, window, cx)
                        }
                        _ => this.reset_clean(cx),
                    },
                    _ => {}
                }
            }))
            .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, _, cx| {
                this.swipe_move(event, cx)
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| this.swipe_end(cx)),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| this.swipe_end(cx)),
            )
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .font_family(self.lang.font())
            .bg(theme.bg)
            .text_color(theme.text)
            .child({
                let settings = ui::settings_menu(self, theme, cx);
                let views = ui::view_buttons(self.view, theme, cx);
                ui::title_bar(theme, ui::header(theme, views, settings))
            })
            .child(
                // Capped so a maximised window does not pull everything apart.
                div()
                    .flex_1()
                    .min_h(px(0.))
                    .w_full()
                    .max_w(px(1100.))
                    .flex()
                    .flex_col()
                    .px(px(10.))
                    .pb(px(10.))
                    .child(panel),
            )
            // Under the settings card, so that a click elsewhere only closes it.
            .when(self.settings_open, |root| {
                root.child(
                    div()
                        .absolute()
                        .top_0()
                        .left_0()
                        .size_full()
                        .occlude()
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(|this, _, _, cx| {
                                this.settings_open = false;
                                cx.notify();
                            }),
                        ),
                )
            })
    }
}

fn named_pins(folders: &[String]) -> Vec<(String, String)> {
    chrome::user_data_dir().map_or_else(Vec::new, |data| chrome::named_profiles(&data, folders))
}
