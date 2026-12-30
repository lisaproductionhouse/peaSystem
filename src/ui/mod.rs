mod actions;
mod bottom;
mod header;
mod presets;
mod tasks;
mod time_fields;
mod titlebar;
mod tooltip;

use gpui::{Div, FontWeight, div, prelude::*, px};

pub use actions::action_grid;
pub use bottom::bottom_bar;
pub use header::{header, lang_switch};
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
