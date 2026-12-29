use gpui::{Context, Div, div, prelude::*, px, svg};

use crate::{app::PowerTimer, model::Action, theme::Theme};

pub fn action_grid(state: &PowerTimer, theme: Theme, cx: &mut Context<PowerTimer>) -> Div {
    div().flex().flex_col().gap(px(8.)).children(
        Action::ALL.chunks(4).enumerate().map(|(row, actions)| {
            div()
                .flex()
                .gap(px(8.))
                .children(actions.iter().enumerate().map(|(col, &action)| {
                    let label = state.lang.text().actions[action as usize];
                    let path = action.icon();
                    let on = state.action == action;
                    let color = if on { theme.accent } else { theme.text };
                    div()
                        .id(("action", row * 4 + col))
                        .flex_1()
                        .h(px(40.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .gap(px(8.))
                        .rounded(px(8.))
                        .border_1()
                        .border_color(if on { theme.accent } else { theme.border })
                        .bg(if on { theme.accent_soft } else { theme.surface })
                        .shadow_sm()
                        .cursor_pointer()
                        .active(|style| style.opacity(0.75))
                        .hover(move |style| style.border_color(theme.accent))
                        .text_size(px(13.))
                        .text_color(color)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.action = action;
                            cx.notify();
                        }))
                        .child(svg().path(path).size(px(18.)).flex_none().text_color(color))
                        .child(label)
                }))
        }),
    )
}
