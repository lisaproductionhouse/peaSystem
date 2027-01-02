use gpui::{
    Anchor, Context, Div, FontWeight, Rgba, Stateful, Svg, anchored, deferred, div, img,
    prelude::*, px, rgb, svg,
};

use crate::{
    app::{PeaSystem, View},
    i18n::Lang,
    theme::Theme,
    ui,
};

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

pub fn header(theme: Theme, views: [Stateful<Div>; 2], settings: Div) -> Div {
    // The same picture as the program's icon.
    let logo = img("logo.png").size(px(30.)).flex_none();

    let title = div()
        .flex_1()
        .text_size(px(16.))
        .font_weight(FontWeight::BOLD)
        .child("peaSystem");

    div()
        .flex_1()
        .flex()
        .items_center()
        .gap(px(6.))
        .px(px(10.))
        .child(round_button("menu", "icons/menu.svg", theme))
        .child(logo)
        .child(title)
        .children(views)
        .child(round_button("grid", "icons/grid.svg", theme))
        .child(settings)
}

/// The look of a header button whose screen or card is open.
fn lit(theme: Theme) -> Theme {
    Theme {
        text: theme.accent,
        chip: theme.accent_soft,
        border: theme.accent,
        ..theme
    }
}

/// The settings button, with language and theme on a card under it.
pub fn settings_menu(state: &PeaSystem, theme: Theme, cx: &mut Context<PeaSystem>) -> Div {
    let look = if state.settings_open {
        lit(theme)
    } else {
        theme
    };
    // Only opens: while the card is up, a click anywhere else closes it.
    let button = round_button("settings", "icons/settings.svg", look)
        .cursor_pointer()
        .active(|style| style.opacity(0.75))
        .hover(move |style| style.border_color(theme.accent))
        .on_click(cx.listener(|this, _, _, cx| {
            this.settings_open = true;
            cx.notify();
        }));
    let menu = div().relative().child(button);
    if !state.settings_open {
        return menu;
    }

    let t = state.lang.text();
    let line = |label: &'static str| {
        div()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(16.))
            .child(div().text_size(px(13.)).child(label))
    };
    let dark = ui::switch("dark-theme", state.dark, theme).on_click(cx.listener(|this, _, _, cx| {
        this.dark = !this.dark;
        cx.notify();
    }));
    let card = div()
        .w(px(250.))
        .p(px(12.))
        .flex()
        .flex_col()
        .gap(px(10.))
        .rounded(px(12.))
        .border_1()
        .border_color(theme.border)
        .bg(theme.surface)
        .text_color(theme.text)
        .shadow_lg()
        .occlude()
        .child(line(t.language).child(lang_switch(state.lang, theme, cx)))
        .child(line(t.dark_theme).child(dark));
    // Hung from the button's lower right corner, over everything else.
    menu.child(
        div()
            .absolute()
            .top_full()
            .right_0()
            .mt(px(8.))
            .child(deferred(anchored().anchor(Anchor::TopRight).child(card))),
    )
}

/// The alarm button shows the timer, the broom the cleaner, lit while open.
pub fn view_buttons(view: View, theme: Theme, cx: &mut Context<PeaSystem>) -> [Stateful<Div>; 2] {
    let broom = if view == View::Cleaner {
        lit(theme)
    } else {
        theme
    };
    [
        ("alarm", "icons/alarm.svg", theme, View::Timer),
        ("broom", "icons/broom.svg", broom, View::Cleaner),
    ]
    .map(|(id, path, look, target)| {
        round_button(id, path, look)
            .cursor_pointer()
            .active(|style| style.opacity(0.75))
            .hover(move |style| style.border_color(theme.accent))
            .on_click(cx.listener(move |this, _, window, cx| this.show_view(target, window, cx)))
    })
}

/// EN | VI | CN. `occlude` keeps clicks from dragging the window.
pub fn lang_switch(current: Lang, theme: Theme, cx: &mut Context<PeaSystem>) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .h(px(32.))
        .p(px(2.))
        .gap(px(2.))
        .rounded_full()
        .border_1()
        .border_color(theme.border)
        .bg(theme.chip)
        .occlude()
        .children(Lang::ALL.iter().enumerate().map(|(i, &lang)| {
            let on = lang == current;
            div()
                .id(("lang", i))
                .w(px(30.))
                .h_full()
                .flex()
                .items_center()
                .justify_center()
                .rounded_full()
                .text_size(px(11.))
                .font_weight(FontWeight::BOLD)
                .text_color(if on { rgb(0xffffff) } else { theme.muted })
                .when(on, |this| this.bg(theme.accent))
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.lang = lang;
                    cx.notify();
                }))
                .child(lang.code())
        }))
}
