use gpui::{Context, Window, div, prelude::*, px};

use crate::{theme::Theme, ui};

pub struct PowerTimer {
    pub dark: bool,
}

impl Render for PowerTimer {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::new(self.dark);
        let toggle = cx.listener(|this: &mut Self, _, _, cx| {
            this.dark = !this.dark;
            cx.notify();
        });

        div()
            .size_full()
            .flex()
            .flex_col()
            .gap(px(14.))
            .p(px(18.))
            .font_family("Segoe UI")
            .bg(theme.bg)
            .text_color(theme.text)
            .child(ui::header(theme, self.dark, toggle))
            .child(
                div()
                    .flex_1()
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(14.))
                    .border_1()
                    .border_color(theme.border)
                    .bg(theme.surface)
                    .text_color(theme.muted)
                    .child("Actions, presets and tasks come next"),
            )
    }
}
