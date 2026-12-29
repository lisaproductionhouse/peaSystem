use gpui::{
    Context, Div, FontWeight, KeyDownEvent, MouseButton, ScrollWheelEvent, div, prelude::*, px,
};

use crate::{app::PowerTimer, theme::Theme};

pub fn time_fields(state: &PowerTimer, theme: Theme, cx: &mut Context<PowerTimer>) -> Div {
    let labels = ["HOURS", "MINUTES", "SECONDS"];

    div().flex().gap(px(12.)).children((0..3).map(|i| {
        let field = div()
            .id(("time", i))
            .track_focus(&state.focus[i])
            .w_full()
            .h(px(48.))
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(8.))
            .border_2()
            .border_color(theme.border)
            .focus(move |style| style.border_color(theme.accent).bg(theme.accent_soft))
            .cursor_text()
            .text_size(px(20.))
            .font_weight(FontWeight::BOLD)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, _| this.time.reset_typing()),
            )
            .on_key_down(cx.listener(move |this, event: &KeyDownEvent, _, cx| {
                if !this.is_running() && this.time.key(i, &event.keystroke.key) {
                    cx.stop_propagation();
                    cx.notify();
                }
            }))
            .on_scroll_wheel(cx.listener(move |this, event: &ScrollWheelEvent, _, cx| {
                let delta = event.delta.pixel_delta(px(20.)).y;
                if delta != px(0.) {
                    this.time.step(i, delta > px(0.));
                    cx.notify();
                }
                cx.stop_propagation();
            }))
            .child(state.time.parts[i].to_string());

        div()
            .flex_1()
            .flex()
            .flex_col()
            .items_center()
            .gap(px(4.))
            .child(
                div()
                    .text_size(px(12.))
                    .text_color(theme.muted)
                    .child(labels[i]),
            )
            .child(field)
    }))
}
