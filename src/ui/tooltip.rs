use gpui::{AnyView, App, Context, SharedString, Window, div, prelude::*, px};

use crate::{i18n::Lang, theme::Theme};

struct Tooltip(SharedString, Theme, Lang);

impl Render for Tooltip {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .max_w(px(280.))
            .px(px(10.))
            .py(px(7.))
            .rounded(px(6.))
            .bg(self.1.text)
            .text_color(self.1.surface)
            .font_family(self.2.font())
            .text_size(px(13.))
            .child(self.0.clone())
    }
}

/// For `.tooltip(..)`: a small card with the given text.
pub fn tooltip(
    text: impl Into<SharedString>,
    theme: Theme,
    lang: Lang,
) -> impl Fn(&mut Window, &mut App) -> AnyView {
    let text = text.into();
    move |_, cx| cx.new(|_| Tooltip(text.clone(), theme, lang)).into()
}
