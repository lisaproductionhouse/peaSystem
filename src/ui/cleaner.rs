//! The Chrome cache cleaner: everything below the header while it is open.

use gpui::{
    Context, Div, ElementId, FontWeight, SharedString, Stateful, div, prelude::*, px, rgb, svg,
};

use crate::{
    app::PeaSystem,
    cleaner::{Cleaner, Stage, Status, format_size},
    i18n::Lang,
    theme::Theme,
    ui,
};

/// The quick picks by profile size.
const THRESHOLDS: [(u64, &str); 2] = [(500 << 20, "> 500 MB"), (1 << 30, "> 1 GB")];
/// Width of the size columns, and of the pin and open buttons after them.
const COLUMN: f32 = 72.;
const ACTIONS: f32 = 84.;

pub fn cleaner_view(state: &PeaSystem, theme: Theme, cx: &mut Context<PeaSystem>) -> Div {
    // Locked once CLEAN is pressed, so the amount asked about stays true.
    let locked = !matches!(state.cleaner.stage, Stage::Picking | Stage::Finished { .. });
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
        .child(extras(state, theme, cx))
        .when(locked, |this| {
            this.relative()
                .opacity(0.5)
                .child(div().absolute().top_0().left_0().size_full().occlude())
        });

    div()
        .flex_1()
        .min_h(px(0.))
        .flex()
        .flex_col()
        .child(content)
        .child(action_bar(state, theme, cx))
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

/// A tickable line: name, account, total size, cache size and buttons.
fn item_row(
    id: impl Into<ElementId>,
    picked: bool,
    (name, account): (SharedString, SharedString),
    (total, cache): (String, String),
    actions: Div,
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
        .child(actions)
}

fn actions() -> Div {
    div()
        .w(px(ACTIONS))
        .flex_none()
        .flex()
        .items_center()
        .justify_end()
        .gap(px(6.))
}

/// Pins the profile, and opens Chrome with it. Neither ticks the line.
fn profile_actions(
    i: usize,
    folder: String,
    state: &PeaSystem,
    theme: Theme,
    cx: &mut Context<PeaSystem>,
) -> Div {
    let lang = state.lang;
    let t = lang.text();
    let pinned = state.cleaner.is_pinned(&folder);
    let star = svg()
        .path(if pinned {
            "icons/star-filled.svg"
        } else {
            "icons/star.svg"
        })
        .size(px(15.))
        .text_color(if pinned { theme.accent } else { theme.muted });
    let pin = div()
        .id(("pin", i))
        .size(px(24.))
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .cursor_pointer()
        .hover(move |style| style.bg(theme.chip))
        .tooltip(ui::tooltip(t.pin_hint, theme, lang))
        .child(star)
        .on_click(cx.listener({
            let folder = folder.clone();
            move |this, _, _, cx| {
                cx.stop_propagation();
                this.toggle_pin(&folder, cx);
            }
        }));
    let open = div()
        .id(("open", i))
        .w(px(52.))
        .h(px(24.))
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .border_1()
        .border_color(theme.border)
        .bg(theme.surface)
        .text_size(px(12.))
        .cursor_pointer()
        .active(|style| style.opacity(0.75))
        .hover(move |style| style.border_color(theme.accent))
        .child(t.open_profile)
        .on_click(cx.listener(move |this, _, _, cx| {
            cx.stop_propagation();
            this.open_profile(&folder, cx);
        }));
    actions().child(pin).child(open)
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

    let progress = match cleaner.status {
        Status::Scanning { done, total } => t
            .scanning
            .replace("{done}", &done.to_string())
            .replace("{total}", &total.to_string()),
        _ => String::new(),
    };
    let message = match cleaner.status {
        Status::Ready => None,
        Status::Idle => Some(String::new()),
        Status::Missing => Some(t.chrome_missing.to_string()),
        Status::Scanning { .. } => cleaner.rows.is_empty().then(|| progress.clone()),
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
        .child(div().flex_1().text_size(px(12.)).child(progress))
        .child(column(t.column_total))
        .child(column(t.column_cache))
        .child(actions());

    let profiles = cleaner.rows.iter().enumerate().map(|(i, row)| {
        let buttons = profile_actions(i, row.profile.folder.clone(), state, theme, cx);
        item_row(
            ("profile", i),
            row.picked,
            (
                row.profile.name.clone().into(),
                row.profile.account.clone().into(),
            ),
            if row.measured {
                (
                    size_text(row.size.total, lang),
                    size_text(row.size.cache, lang),
                )
            } else {
                ("…".to_string(), "…".to_string())
            },
            buttons,
            theme,
        )
        .on_click(cx.listener(move |this, _, _, cx| {
            if let Some(row) = this.cleaner.rows.get_mut(i) {
                row.picked = !row.picked;
                cx.notify();
            }
        }))
    });

    let shared = if cleaner.status == Status::Ready {
        size_text(cleaner.shared, lang)
    } else {
        "…".to_string()
    };

    card.child(heading).children(profiles).child(
        item_row(
            "shared-cache",
            cleaner.pick_shared,
            (t.shared_cache.into(), SharedString::default()),
            (String::new(), shared),
            actions(),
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

/// A small pill for the answers in the bar.
fn pill(id: &'static str, label: &'static str, primary: bool, theme: Theme) -> Stateful<Div> {
    div()
        .id(id)
        .flex_none()
        .h(px(36.))
        .px(px(16.))
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .border_1()
        .border_color(if primary { theme.accent } else { theme.border })
        .bg(if primary { theme.accent } else { theme.chip })
        .text_color(if primary { rgb(0xffffff) } else { theme.text })
        .text_size(px(13.))
        .font_weight(FontWeight::BOLD)
        .cursor_pointer()
        .active(|style| style.opacity(0.75))
        .hover(move |style| style.border_color(theme.accent))
        .child(label)
}

/// The CLEAN button, then whatever it takes to get the cleaning done.
fn action_bar(state: &PeaSystem, theme: Theme, cx: &mut Context<PeaSystem>) -> Div {
    let lang = state.lang;
    let t = lang.text();
    let cleaner = &state.cleaner;
    let bar = div()
        .flex_none()
        .flex()
        .items_center()
        .gap(px(8.))
        .min_h(px(60.))
        .px(px(12.))
        .py(px(8.));
    let message = |text: String| div().flex_1().min_w(px(0.)).text_size(px(12.)).child(text);
    let cancel = pill("clean-cancel", t.cancel, false, theme)
        .on_click(cx.listener(|this, _, _, cx| this.reset_clean(cx)));
    let close = pill("clean-close", t.close_for_me, true, theme)
        .on_click(cx.listener(|this, _, _, cx| this.close_chrome_and_clean(cx)));
    let size = size_text(cleaner.reclaimable(), lang);
    // The script's warning, once more at the moment of deciding.
    let warned = |mut text: String| {
        if cleaner.pick_web_apps && cleaner.web_app_bytes() > 0 {
            text.push(' ');
            text.push_str(t.web_app_hint);
        }
        text
    };

    match cleaner.stage {
        Stage::Picking if cleaner.status != Status::Ready => bar,
        Stage::Picking => {
            let bytes = cleaner.reclaimable();
            let label = if bytes == 0 {
                t.nothing_to_clean.to_string()
            } else {
                t.clean.replace("{size}", &size)
            };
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
                .when(bytes == 0, |this| this.opacity(0.5))
                .when(bytes > 0, |this| {
                    this.cursor_pointer()
                        .active(|style| style.opacity(0.75))
                        .on_click(cx.listener(|this, _, _, cx| this.request_clean(cx)))
                })
                .child(label);
            let picked = t
                .picked
                .replace("{count}", &cleaner.picked().count().to_string());
            bar.justify_between()
                .child(
                    div()
                        .text_size(px(12.))
                        .text_color(theme.muted)
                        .child(picked),
                )
                .child(button)
        }
        Stage::Confirming => bar
            .child(message(warned(t.confirm.replace("{size}", &size))))
            .child(cancel)
            .child(
                pill("clean-now", t.clean_now, true, theme)
                    .on_click(cx.listener(|this, _, _, cx| this.confirm_clean(cx))),
            ),
        Stage::ChromeOpen { background, stuck } => {
            let text = if stuck {
                t.chrome_stuck
            } else if background {
                t.chrome_background
            } else {
                t.chrome_open
            };
            bar.child(message(warned(text.replace("{size}", &size))))
                .child(cancel)
                .child(
                    pill("clean-quit", t.quit_myself, false, theme)
                        .on_click(cx.listener(|this, _, _, cx| this.wait_for_quit(cx))),
                )
                .child(close)
        }
        Stage::WaitingForQuit => bar
            .child(message(t.waiting_quit.to_string()))
            .child(cancel)
            .child(close),
        Stage::Closing { seconds_left } => bar
            .child(message(
                t.closing.replace("{seconds}", &seconds_left.to_string()),
            ))
            .child(cancel),
        Stage::Cleaning { done, total } => bar.child(message(
            t.cleaning
                .replace("{done}", &done.to_string())
                .replace("{total}", &total.to_string()),
        )),
        Stage::Finished {
            freed,
            left,
            dry_run,
        } => {
            let template = if dry_run { t.dry_run_result } else { t.freed };
            let mut text = template.replace("{size}", &size_text(freed, lang));
            if left > 0 {
                text.push(' ');
                text.push_str(&t.still_locked.replace("{size}", &size_text(left, lang)));
            }
            bar.child(message(text)).child(
                pill("clean-done", t.ok, true, theme)
                    .on_click(cx.listener(|this, _, _, cx| this.reset_clean(cx))),
            )
        }
    }
}
