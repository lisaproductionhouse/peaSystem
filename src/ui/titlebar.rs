use gpui::{Div, Stateful, WindowControlArea, div, prelude::*, px, rgb, svg};

use crate::theme::Theme;

/// Replaces the native title bar so that it follows the app theme.
/// Windows itself handles dragging, snapping and the three buttons.
pub fn title_bar(theme: Theme) -> Div {
    div()
        .w_full()
        .h(px(32.))
        .flex_none()
        .flex()
        .justify_end()
        .window_control_area(WindowControlArea::Drag)
        .child(caption("minimize", "icons/minimize.svg", WindowControlArea::Min, theme))
        .child(caption("maximize", "icons/maximize.svg", WindowControlArea::Max, theme))
        .child(caption("close", "icons/close.svg", WindowControlArea::Close, theme))
}

fn caption(
    id: &'static str,
    icon: &'static str,
    area: WindowControlArea,
    theme: Theme,
) -> Stateful<Div> {
    let (hover_bg, hover_fg) = if id == "close" {
        (rgb(0xc42b1c), rgb(0xffffff))
    } else {
        (theme.border, theme.text)
    };

    div()
        .id(id)
        .group(id)
        .w(px(46.))
        .h_full()
        .flex()
        .items_center()
        .justify_center()
        .occlude()
        .window_control_area(area)
        .hover(move |style| style.bg(hover_bg))
        .child(
            svg()
                .path(icon)
                .size(px(14.))
                .text_color(theme.text)
                .group_hover(id, move |style| style.text_color(hover_fg)),
        )
}
