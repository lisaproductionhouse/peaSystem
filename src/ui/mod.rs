mod actions;
mod bottom;
mod cleaner;
mod header;
mod presets;
mod tasks;
mod time_fields;
mod titlebar;
mod tooltip;

use gpui::{Div, FontWeight, Stateful, div, prelude::*, px, rgb};

pub use actions::action_grid;
pub use bottom::bottom_bar;
pub use cleaner::cleaner_view;
pub use header::{header, settings_menu, view_buttons};
pub use presets::preset_row;
pub use tasks::task_list;
pub use time_fields::time_fields;
pub use titlebar::title_bar;
pub use tooltip::tooltip;

use crate::theme::Theme;

pub fn section_title(text: &'static str, theme: Theme) -> Div {
    div()
        .mt(px(2.))
        .text_size(px(12.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(theme.muted)
        .child(text)
}

/// An on/off switch; the caller says what a click does.
pub fn switch(id: &'static str, on: bool, theme: Theme) -> Stateful<Div> {
    div()
        .id(id)
        .relative()
        .flex_none()
        .w(px(44.))
        .h(px(24.))
        .rounded_full()
        .bg(if on { theme.accent } else { theme.border })
        .cursor_pointer()
        .active(|style| style.opacity(0.75))
        .child(
            div()
                .absolute()
                .top(px(3.))
                .left(px(if on { 23. } else { 3. }))
                .size(px(18.))
                .rounded_full()
                .bg(rgb(0xffffff)),
        )
}
