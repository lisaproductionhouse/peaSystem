//! The Chrome cache cleaner: everything below the header while it is open.

use gpui::{
    Context, Div, ElementId, FontWeight, SharedString, Stateful, div, prelude::*, px, rgb, svg,
};

use crate::{
    app::PeaSystem,
    cleaner::{Cleaner, Status, format_size},
    i18n::Lang,
    theme::Theme,
    ui,
};

/// The quick picks by profile size.
const THRESHOLDS: [(u64, &str); 2] = [(500 << 20, "> 500 MB"), (1 << 30, "> 1 GB")];
/// Width of the size columns.
const COLUMN: f32 = 72.;

pub fn cleaner_view(state: &PeaSystem, theme: Theme, cx: &mut Context<PeaSystem>) -> Div {
    let content = div()
        .flex_1()
        .min_h(px(0.))
        .flex()
        .flex_col()
        .gap(px(6.))
        .px(px(12.))
        .pt(px(10.))
        .child(title_row(state, theme))
        .child(chips(state, theme, cx))
        .child(list(state, theme, cx))
        .child(extras(state, theme, cx));

    div()
        .flex_1()
        .min_h(px(0.))
        .flex()
        .flex_col()
        .child(content)
        .child(action_bar(state, theme))
}

fn size_text(bytes: u64, lang: Lang) -> String {
    format_size(bytes, lang == Lang::Vi)
}

fn title_row(state: &PeaSystem, theme: Theme) -> Div {
    let t = state.lang.text();
    let (label, color) = if state.cleaner.chrome_running {
        (t.chrome_running, theme.danger)
    } else {
        (t.chrome_closed, theme.accent)
    };
    let status = div()
        .flex()
        .items_center()
        .gap(px(6.))
        .text_size(px(12.))
        .text_color(theme.muted)
        .child(div().size(px(8.)).rounded_full().bg(color))
        .child(label);

    div()
        .flex()
        .items_center()
        .justify_between()
        .child(ui::section_title(t.cleaner_title, theme))
        .child(status)
}

/// Same look as the time presets.
fn chip(id: impl Into<ElementId>, label: &'static str, on: bool, theme: Theme) -> Stateful<Div> {
    div()
        .id(id)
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
        .cursor_pointer()
        .active(|style| style.opacity(0.75))
        .hover(move |style| style.border_color(theme.accent))
        .child(label)
}

fn chips(state: &PeaSystem, theme: Theme, cx: &mut Context<PeaSystem>) -> Div {
    let t = state.lang.text();
    let cleaner = &state.cleaner;
    let listed = cleaner.status == Status::Ready && !cleaner.rows.is_empty();
    let all = cleaner.pick_shared && cleaner.rows.iter().all(|row| row.picked);
    let none = !cleaner.pick_shared && cleaner.picked().next().is_none();

    div()
        .flex()
        .gap(px(8.))
        .child(
            chip("pick-all", t.pick_all, listed && all, theme).on_click(cx.listener(
                |this, _, _, cx| {
                    this.cleaner.pick_all(true);
                    cx.notify();
                },
            )),
        )
        .child(
            chip("pick-none", t.pick_none, listed && none, theme).on_click(cx.listener(
                |this, _, _, cx| {
                    this.cleaner.pick_all(false);
                    cx.notify();
                },
            )),
        )
        .children(THRESHOLDS.iter().enumerate().map(|(i, &(bytes, label))| {
            let on =
                listed && cleaner.picked().next().is_some() && cleaner.picks_larger_than(bytes);
            chip(("pick-over", i), label, on, theme).on_click(cx.listener(move |this, _, _, cx| {
                this.cleaner.pick_larger_than(bytes);
                cx.notify();
            }))
        }))
        .child(
            chip("rescan", t.rescan, false, theme)
                .on_click(cx.listener(|this, _, _, cx| this.scan_chrome(cx))),
        )
}

fn checkbox(on: bool, theme: Theme) -> Div {
    div()
        .size(px(16.))
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(4.))
        .border_1()
        .border_color(if on { theme.accent } else { theme.muted })
        .when(on, |this| {
            this.bg(theme.accent).child(
                svg()
                    .path("icons/check.svg")
                    .size(px(12.))
                    .text_color(rgb(0xffffff)),
            )
        })
}

fn column(text: impl Into<SharedString>) -> Div {
    div()
        .w(px(COLUMN))
        .flex_none()
        .flex()
        .justify_end()
        .text_size(px(12.))
        .child(text.into())
}

/// A tickable line: name, account, total size and cache size.
fn item_row(
    id: impl Into<ElementId>,
    picked: bool,
    name: SharedString,
    account: SharedString,
    total: String,
    cache: String,
    theme: Theme,
) -> Stateful<Div> {
    let label = div()
        .flex_1()
        .min_w(px(0.))
        .flex()
        .items_center()
        .gap(px(8.))
        .child(div().truncate().text_size(px(13.)).child(name))
        .child(
            div()
                .truncate()
                .text_size(px(12.))
                .text_color(theme.muted)
                .child(account),
        );

    div()
        .id(id)
        .flex_none()
        .flex()
        .items_center()
        .gap(px(10.))
        .h(px(36.))
        .px(px(10.))
        .border_t_1()
        .border_color(theme.border)
        .cursor_pointer()
        .hover(move |style| style.bg(theme.accent_soft))
        .child(checkbox(picked, theme))
        .child(label)
        .child(column(total).text_color(theme.muted))
        .child(column(cache))
}

fn list(state: &PeaSystem, theme: Theme, cx: &mut Context<PeaSystem>) -> Stateful<Div> {
    let lang = state.lang;
    let t = lang.text();
    let cleaner: &Cleaner = &state.cleaner;
    let card = div()
        .id("cleaner-list")
        .flex_1()
        .min_h(px(0.))
        .overflow_y_scroll()
        .flex()
        .flex_col()
        .rounded(px(10.))
        .border_1()
        .border_color(theme.border)
        .bg(theme.bg);

    let message = match cleaner.status {
        Status::Ready => None,
        Status::Idle => Some(String::new()),
        Status::Missing => Some(t.chrome_missing.to_string()),
        Status::Scanning { done, total } => Some(
            t.scanning
                .replace("{done}", &done.to_string())
                .replace("{total}", &total.to_string()),
        ),
    };
    if let Some(message) = message {
        return card
            .items_center()
            .justify_center()
            .text_size(px(13.))
            .text_color(theme.muted)
            .child(message);
    }

    let heading = div()
        .flex_none()
        .flex()
        .gap(px(10.))
        .px(px(10.))
        .py(px(4.))
        .text_color(theme.muted)
        .child(div().flex_1())
        .child(column(t.column_total))
        .child(column(t.column_cache));

    let profiles = cleaner.rows.iter().enumerate().map(|(i, row)| {
        item_row(
            ("profile", i),
            row.picked,
            row.profile.name.clone().into(),
            row.profile.account.clone().into(),
            size_text(row.size.total, lang),
            size_text(row.size.cache, lang),
            theme,
        )
        .on_click(cx.listener(move |this, _, _, cx| {
            if let Some(row) = this.cleaner.rows.get_mut(i) {
                row.picked = !row.picked;
                cx.notify();
            }
        }))
    });

    card.child(heading).children(profiles).child(
        item_row(
            "shared-cache",
            cleaner.pick_shared,
            t.shared_cache.into(),
            SharedString::default(),
            String::new(),
            size_text(cleaner.shared, lang),
            theme,
        )
        .on_click(cx.listener(|this, _, _, cx| {
            this.cleaner.pick_shared = !this.cleaner.pick_shared;
            cx.notify();
        })),
    )
}

/// One of the two things that are only cleared on request.
fn extra_row(label: &'static str, size: String, switch: Stateful<Div>, theme: Theme) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(8.))
        .h(px(34.))
        .px(px(10.))
        .child(div().text_size(px(13.)).child(label))
        .child(
            div()
                .flex_1()
                .text_size(px(12.))
                .text_color(theme.muted)
                .child(size),
        )
        .child(switch)
}

fn extras(state: &PeaSystem, theme: Theme, cx: &mut Context<PeaSystem>) -> Div {
    let lang = state.lang;
    let t = lang.text();
    let cleaner = &state.cleaner;
    let web_apps = ui::switch("web-apps", cleaner.pick_web_apps, theme)
        .tooltip(ui::tooltip(t.web_app_hint, theme, lang))
        .on_click(cx.listener(|this, _, _, cx| {
            this.cleaner.pick_web_apps = !this.cleaner.pick_web_apps;
            cx.notify();
        }));
    let ai = ui::switch("ai-models", cleaner.pick_ai, theme)
        .tooltip(ui::tooltip(t.ai_hint, theme, lang))
        .on_click(cx.listener(|this, _, _, cx| {
            this.cleaner.pick_ai = !this.cleaner.pick_ai;
            cx.notify();
        }));

    div()
        .flex_none()
        .flex()
        .flex_col()
        .rounded(px(10.))
        .border_1()
        .border_color(theme.border)
        .child(extra_row(
            t.web_app_data,
            size_text(cleaner.web_app_bytes(), lang),
            web_apps,
            theme,
        ))
        .child(extra_row(
            t.ai_models,
            size_text(cleaner.ai, lang),
            ai,
            theme,
        ))
}

fn action_bar(state: &PeaSystem, theme: Theme) -> Div {
    let lang = state.lang;
    let t = lang.text();
    let cleaner = &state.cleaner;
    let bar = div()
        .flex_none()
        .flex()
        .items_center()
        .justify_between()
        .h(px(60.))
        .px(px(12.));
    if cleaner.status != Status::Ready {
        return bar;
    }

    let bytes = cleaner.reclaimable();
    let label = if bytes == 0 {
        t.nothing_to_clean.to_string()
    } else {
        t.clean.replace("{size}", &size_text(bytes, lang))
    };
    // Dimmed: this version only measures.
    let button = div()
        .id("clean")
        .h(px(44.))
        .px(px(28.))
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .bg(theme.accent)
        .text_color(rgb(0xffffff))
        .text_size(px(15.))
        .font_weight(FontWeight::BOLD)
        .opacity(0.5)
        .tooltip(ui::tooltip(t.clean_soon, theme, lang))
        .child(label);

    let picked = t
        .picked
        .replace("{count}", &cleaner.picked().count().to_string());
    bar.child(
        div()
            .text_size(px(12.))
            .text_color(theme.muted)
            .child(picked),
    )
    .child(button)
}
