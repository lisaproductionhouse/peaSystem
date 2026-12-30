use chrono::Local;
use gpui::{
    Context, Div, FontWeight, MouseButton, MouseDownEvent, SharedString, div, prelude::*, px, rgb,
    svg,
};

use crate::{
    app::{PeaSystem, SWIPE_TRAVEL},
    model::{Countdown, Outcome, Phase, hms, span},
    theme::Theme,
    ui,
};

const SIDE: f32 = 200.;
const KNOB: f32 = 64.;

pub fn bottom_bar(state: &PeaSystem, theme: Theme, cx: &mut Context<PeaSystem>) -> Div {
    div()
        .flex_none()
        .flex()
        .items_center()
        .justify_between()
        .px(px(12.))
        .py(px(8.))
        .child(swipe_to_cancel(state, theme, cx))
        .child(start_button(state, theme, cx))
        .child(trigger_card(state, theme, cx))
}

/// Only shown while counting down; the empty box keeps the button centred.
fn swipe_to_cancel(state: &PeaSystem, theme: Theme, cx: &mut Context<PeaSystem>) -> Div {
    let side = div().w(px(SIDE));
    if !state.is_running() {
        return side;
    }

    let knob = div()
        .id("swipe-knob")
        .absolute()
        .top(px(3.))
        .left(px(SWIPE_TRAVEL - state.swiped + 2.))
        .w(px(KNOB))
        .h(px(36.))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(8.))
        .bg(theme.surface)
        .shadow_md()
        .text_size(px(20.))
        .cursor_pointer().active(|style| style.opacity(0.75))
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, event: &MouseDownEvent, _, _| {
                this.swipe_start(event.position.x)
            }),
        )
        .child("←");

    side.child(
        div()
            .relative()
            .w(px(SIDE))
            .h(px(44.))
            .rounded(px(10.))
            .border_1()
            .border_color(theme.border)
            .bg(theme.chip)
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .w(px(SWIPE_TRAVEL))
                    .h_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(px(13.))
                    .child(state.lang.text().swipe_cancel),
            )
            .child(knob),
    )
}

fn start_button(state: &PeaSystem, theme: Theme, cx: &mut Context<PeaSystem>) -> Div {
    let white = rgb(0xffffff);
    let total = state.time.total();
    let t = state.lang.text();
    let (time, label, caption) = match &state.phase {
        Phase::Idle if total == 0 => (hms(0), t.set_time, String::new()),
        Phase::Idle => (hms(total), t.start, t.press_enter.to_string()),
        Phase::Running(countdown) => {
            let left = countdown.seconds_left(Local::now());
            (hms(left), t.running, t.press_esc.to_string())
        }
        Phase::Done(action, outcome) => {
            let template = match outcome {
                Outcome::Sent => t.done_sent,
                Outcome::DryRun => t.done_dry_run,
                Outcome::Missed => t.done_missed,
                Outcome::Failed(_) => t.done_failed,
            };
            let caption = template.replace("{action}", t.actions[*action as usize]);
            (hms(0), t.reset, caption)
        }
    };
    // Why nothing happened, shown when hovering the caption.
    let detail: Option<SharedString> = match &state.phase {
        Phase::Done(_, Outcome::Missed) => Some(t.missed_detail.into()),
        Phase::Done(_, Outcome::Failed(error)) => Some(error.clone().into()),
        _ => None,
    };
    let lang = state.lang;
    let running = state.is_running();
    let enabled = !running && (total > 0 || matches!(state.phase, Phase::Done(..)));

    let face = div()
        .size_full()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(2.))
        .rounded_full()
        .border_3()
        .border_color(white)
        .text_color(white)
        .child(svg().path("icons/power.svg").size(px(28.)).text_color(white))
        .child(
            div()
                .text_size(px(20.))
                .font_weight(FontWeight::BOLD)
                .child(time),
        )
        .child(div().text_size(px(10.)).child(label));

    let button = div()
        .id("start")
        .size(px(128.))
        .p(px(7.))
        .rounded_full()
        .bg(if enabled || running { theme.accent } else { theme.muted })
        .shadow_lg()
        .when(enabled, |this| {
            this.cursor_pointer().active(|style| style.opacity(0.75))
                .hover(|style| style.opacity(0.9))
                .on_click(cx.listener(|this, _, _, cx| {
                    this.press_start(cx);
                }))
        })
        .child(face);

    div()
        .flex()
        .flex_col()
        .items_center()
        .gap(px(4.))
        .child(button)
        .child(
            div()
                .id("caption")
                .h(px(16.))
                .text_size(px(12.))
                .text_color(theme.muted)
                .when_some(detail, |this, detail| {
                    this.tooltip(ui::tooltip(detail, theme, lang))
                })
                .child(caption),
        )
}

fn trigger_card(state: &PeaSystem, theme: Theme, cx: &mut Context<PeaSystem>) -> Div {
    // While idle, preview what starting right now would schedule.
    let Countdown { action, total, at } = match state.phase {
        Phase::Running(countdown) => countdown,
        _ => Countdown::new(state.action, state.time.total(), Local::now()),
    };
    let reminder = state.reminder;
    let t = state.lang.text();

    let switch = div()
        .id("reminder")
        .relative()
        .w(px(44.))
        .h(px(24.))
        .rounded_full()
        .bg(if reminder { theme.accent } else { theme.border })
        .cursor_pointer().active(|style| style.opacity(0.75))
        .on_click(cx.listener(|this, _, _, cx| {
            this.reminder = !this.reminder;
            cx.notify();
        }))
        .child(
            div()
                .absolute()
                .top(px(3.))
                .left(px(if reminder { 23. } else { 3. }))
                .size(px(18.))
                .rounded_full()
                .bg(rgb(0xffffff)),
        );

    let details = div()
        .flex()
        .flex_col()
        .child(
            div()
                .text_size(px(20.))
                .font_weight(FontWeight::BOLD)
                .child(at.format("%H:%M:%S").to_string()),
        )
        .child(
            div()
                .text_size(px(12.))
                .child(format!(
                    "{} {}",
                    t.to_action.replace("{action}", t.actions[action as usize]),
                    span(total, t.units)
                )),
        );

    div()
        .w(px(SIDE))
        .flex()
        .flex_col()
        .gap(px(4.))
        .p(px(10.))
        .rounded(px(10.))
        .border_1()
        .border_color(theme.border)
        .bg(theme.bg)
        .child(
            div()
                .text_size(px(11.))
                .text_color(theme.muted)
                .child(t.scheduled),
        )
        .child(details)
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .pt(px(6.))
                .border_t_1()
                .border_color(theme.border)
                .child(div().text_size(px(12.)).child(t.notify_before))
                .child(switch),
        )
}
