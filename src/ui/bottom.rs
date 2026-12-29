use std::time::Instant;

use gpui::{
    Context, Div, FontWeight, MouseButton, MouseDownEvent, div, prelude::*, px, rgb, svg,
};

use crate::{
    app::{PowerTimer, SWIPE_TRAVEL},
    model::{Phase, clock_after, hms, span},
    theme::Theme,
};

const SIDE: f32 = 270.;
const KNOB: f32 = 84.;

pub fn bottom_bar(state: &PowerTimer, theme: Theme, cx: &mut Context<PowerTimer>) -> Div {
    div()
        .flex_none()
        .flex()
        .items_center()
        .justify_between()
        .px(px(20.))
        .py(px(10.))
        .child(swipe_to_cancel(state, theme, cx))
        .child(start_button(state, theme, cx))
        .child(trigger_card(state, theme, cx))
}

/// Only shown while counting down; the empty box keeps the button centred.
fn swipe_to_cancel(state: &PowerTimer, theme: Theme, cx: &mut Context<PowerTimer>) -> Div {
    let side = div().w(px(SIDE));
    if !matches!(state.phase, Phase::Running { .. }) {
        return side;
    }

    let knob = div()
        .id("swipe-knob")
        .absolute()
        .top(px(3.))
        .left(px(SWIPE_TRAVEL - state.swiped + 2.))
        .w(px(KNOB))
        .h(px(44.))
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
            .h(px(52.))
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
                    .text_size(px(15.))
                    .child("Swipe to Cancel"),
            )
            .child(knob),
    )
}

fn start_button(state: &PowerTimer, theme: Theme, cx: &mut Context<PowerTimer>) -> Div {
    let white = rgb(0xffffff);
    let total = state.time.total();
    let (time, label, caption) = match state.phase {
        Phase::Idle if total == 0 => (hms(0), "SET A TIME", String::new()),
        Phase::Idle => (hms(total), "TAP TO START", "or press Enter".to_string()),
        Phase::Running { ends, .. } => {
            let left = ends.saturating_duration_since(Instant::now());
            let left = left.as_secs_f32().ceil() as u32;
            (hms(left), "RUNNING", "Press Esc to cancel".to_string())
        }
        Phase::Done(action) => (
            hms(0),
            "TAP TO RESET",
            format!("Demo only: {} was not performed", action.meta().0),
        ),
    };
    let running = matches!(state.phase, Phase::Running { .. });
    let enabled = !running && (total > 0 || matches!(state.phase, Phase::Done(_)));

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
        .child(svg().path("icons/power.svg").size(px(40.)).text_color(white))
        .child(
            div()
                .text_size(px(24.))
                .font_weight(FontWeight::BOLD)
                .child(time),
        )
        .child(div().text_size(px(11.)).child(label));

    let button = div()
        .id("start")
        .size(px(170.))
        .p(px(8.))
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
                .h(px(16.))
                .text_size(px(12.))
                .text_color(theme.muted)
                .child(caption),
        )
}

fn trigger_card(state: &PowerTimer, theme: Theme, cx: &mut Context<PowerTimer>) -> Div {
    let (at, action, total) = match state.phase {
        Phase::Running {
            at, action, total, ..
        } => (at, action, total),
        _ => {
            let total = state.time.total();
            (clock_after(total), state.action, total)
        }
    };
    let reminder = state.reminder;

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
                .text_size(px(24.))
                .font_weight(FontWeight::BOLD)
                .child(at.format("%H:%M:%S").to_string()),
        )
        .child(
            div()
                .text_size(px(14.))
                .child(format!("to {}", action.meta().0)),
        )
        .child(
            div()
                .text_size(px(12.))
                .text_color(theme.muted)
                .child(format!("Based on {}", span(total))),
        );

    let reminder_text = div()
        .flex()
        .flex_col()
        .child(div().text_size(px(14.)).child(if reminder {
            "Reminder: ON"
        } else {
            "Reminder: OFF"
        }))
        .child(
            div()
                .text_size(px(12.))
                .text_color(theme.muted)
                .child("Notify 5 min before"),
        );

    div()
        .w(px(SIDE))
        .flex()
        .flex_col()
        .gap(px(6.))
        .p(px(12.))
        .rounded(px(10.))
        .border_1()
        .border_color(theme.border)
        .bg(theme.bg)
        .child(
            div()
                .text_size(px(12.))
                .text_color(theme.muted)
                .child("SCHEDULED TRIGGER"),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(12.))
                .child(
                    svg()
                        .path("icons/alarm.svg")
                        .size(px(30.))
                        .text_color(theme.muted),
                )
                .child(details),
        )
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .pt(px(8.))
                .border_t_1()
                .border_color(theme.border)
                .child(reminder_text)
                .child(switch),
        )
}
