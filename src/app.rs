use std::time::Duration;

use chrono::Local;
use gpui::{
    Context, FocusHandle, KeyDownEvent, MouseButton, MouseMoveEvent, Pixels, Window, div,
    prelude::*, px,
};

use crate::{
    i18n::Lang,
    model::{Action, BackgroundTask, Countdown, Due, Outcome, Phase, TimeInput, sample_tasks},
    system,
    theme::Theme,
    ui,
};

/// Distance the swipe knob can travel.
pub const SWIPE_TRAVEL: f32 = 130.;

pub struct PeaSystem {
    pub dark: bool,
    pub lang: Lang,
    pub action: Action,
    pub time: TimeInput,
    pub focus: [FocusHandle; 3],
    pub tasks: Vec<BackgroundTask>,
    pub phase: Phase,
    /// Started with `--dry-run`: count down as usual, but run nothing.
    dry_run: bool,
    /// False when Windows has hibernation switched off.
    pub can_hibernate: bool,
    pub reminder: bool,
    /// How far left the swipe knob has been dragged.
    pub swiped: f32,
    swipe_from: Option<Pixels>,
    root: FocusHandle,
}

impl PeaSystem {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        // Keeps the clock and the countdown fresh.
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(200))
                    .await;
                if this.update(cx, |this, cx| this.tick(cx)).is_err() {
                    break;
                }
            }
        })
        .detach();

        let root = cx.focus_handle();
        // So that Enter and Esc work before anything has been clicked.
        window.focus(&root, cx);

        Self {
            dark: false,
            lang: Lang::En,
            action: Action::Sleep,
            time: TimeInput::new(30 * 60),
            focus: std::array::from_fn(|_| cx.focus_handle()),
            tasks: sample_tasks(),
            phase: Phase::Idle,
            dry_run: std::env::args().any(|arg| arg == "--dry-run"),
            can_hibernate: system::hibernate_available(),
            reminder: true,
            swiped: 0.,
            swipe_from: None,
            root,
        }
    }

    fn tick(&mut self, cx: &mut Context<Self>) {
        if let Phase::Running(countdown) = self.phase {
            match countdown.due(Local::now()) {
                Due::NotYet => {}
                Due::Now => self.fire(countdown.action, cx),
                Due::Missed => self.finish(countdown.action, Outcome::Missed),
            }
        }
        cx.notify();
    }

    /// The countdown reached zero: run the action.
    fn fire(&mut self, action: Action, cx: &mut Context<Self>) {
        if self.dry_run {
            self.finish(action, Outcome::DryRun);
            return;
        }
        self.finish(action, Outcome::Sent);

        // In the background, because sleeping only returns after the PC wakes.
        let command = cx.background_spawn(async move { system::perform(action) });
        cx.spawn(async move |this, cx| {
            let Err(error) = command.await else { return };
            this.update(cx, |this, cx| {
                // Unless the screen has moved on in the meantime.
                if matches!(this.phase, Phase::Done(done, Outcome::Sent) if done == action) {
                    this.phase = Phase::Done(action, Outcome::Failed(error.message()));
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    fn finish(&mut self, action: Action, outcome: Outcome) {
        self.phase = Phase::Done(action, outcome);
        self.reset_swipe();
    }

    fn reset_swipe(&mut self) {
        self.swipe_from = None;
        self.swiped = 0.;
    }

    fn cancel(&mut self, cx: &mut Context<Self>) {
        if self.is_running() {
            self.phase = Phase::Idle;
            self.reset_swipe();
            cx.notify();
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
                self.phase = Phase::Running(Countdown::new(self.action, total, Local::now()));
            }
            Phase::Done(..) => self.phase = Phase::Idle,
            _ => return,
        }
        cx.notify();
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
        let toggle = cx.listener(|this: &mut Self, _, _, cx| {
            this.dark = !this.dark;
            cx.notify();
        });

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

        let panel = div()
            .flex_1()
            .min_h(px(0.))
            .flex()
            .flex_col()
            .rounded(px(14.))
            .border_1()
            .border_color(theme.border)
            .bg(theme.surface)
            .child(content)
            .child(ui::bottom_bar(self, theme, cx));

        div()
            .track_focus(&self.root)
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, _, cx| {
                match event.keystroke.key.as_str() {
                    "escape" => this.cancel(cx),
                    "enter" => this.press_start(cx),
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
            .child(ui::title_bar(theme, ui::header(theme, self.dark, toggle, ui::lang_switch(self.lang, theme, cx))))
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
    }
}
