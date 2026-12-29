use gpui::{Context, Div, div, prelude::*, px};

use crate::{app::PowerTimer, model::PRESETS, theme::Theme};

pub fn preset_row(state: &PowerTimer, theme: Theme, cx: &mut Context<PowerTimer>) -> Div {
    div()
        .flex()
        .gap(px(8.))
        .children(PRESETS.iter().enumerate().map(|(i, &secs)| {
            let label = state.lang.text().presets[i];
            let on = state.time.total() == secs;
            div()
                .id(("preset", i))
                .flex_1()
                .h(px(32.))
                .flex()
                .items_center()
                .justify_center()
                .rounded_full()
                .border_1()
                .border_color(if on { theme.accent } else { theme.border })
                .bg(if on { theme.accent_soft } else { theme.surface })
                .text_size(px(13.))
                .text_color(if on { theme.accent } else { theme.text })
                .cursor_pointer().active(|style| style.opacity(0.75))
                .hover(move |style| style.border_color(theme.accent))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.time.set_total(secs);
                    cx.notify();
                }))
                .child(label)
        }))
}
