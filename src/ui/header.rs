use gpui::{
    App, ClickEvent, Div, FontWeight, Rgba, Stateful, Svg, Window, div, prelude::*, px, svg,
};

use crate::theme::Theme;

fn icon(path: &'static str, size: f32, color: Rgba) -> Svg {
    svg().path(path).size(px(size)).flex_none().text_color(color)
}

fn round_button(id: &'static str, path: &'static str, theme: Theme) -> Stateful<Div> {
    div()
        .id(id)
        .size(px(32.))
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .border_1()
        .border_color(theme.border)
        .bg(theme.chip)
        .occlude()
        .child(icon(path, 16., theme.text))
}

pub fn header(
    theme: Theme,
    dark: bool,
    on_toggle: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Div {
    let logo = div()
        .size(px(28.))
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .border_2()
        .border_color(theme.danger)
        .child(icon("icons/power.svg", 16., theme.danger));

    let title = div()
        .flex_1()
        .text_size(px(16.))
        .font_weight(FontWeight::BOLD)
        .child("Power Timer");

    let theme_icon = if dark { "icons/sun.svg" } else { "icons/moon.svg" };

    div()
        .flex_1()
        .flex()
        .items_center()
        .gap(px(6.))
        .px(px(10.))
        .child(round_button("menu", "icons/menu.svg", theme))
        .child(logo)
        .child(title)
        .child(round_button("alarm", "icons/alarm.svg", theme))
        .child(round_button("bolt", "icons/bolt.svg", theme))
        .child(round_button("grid", "icons/grid.svg", theme))
        .child(
            round_button("theme", theme_icon, theme)
                .cursor_pointer().active(|style| style.opacity(0.75))
                .hover(move |style| style.border_color(theme.accent))
                .on_click(on_toggle),
        )
}
