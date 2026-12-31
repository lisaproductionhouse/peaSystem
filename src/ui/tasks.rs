use gpui::{Context, Div, FontWeight, div, prelude::*, px, svg};

use crate::{
    app::PeaSystem,
    background,
    i18n::Lang,
    model::{BATTERY_CRITICAL, BATTERY_FULL, BackgroundTask, Trigger, default_tasks},
    theme::Theme,
    ui,
};

fn task_row(
    task: BackgroundTask,
    has_battery: bool,
    theme: Theme,
    lang: Lang,
    cx: &mut Context<PeaSystem>,
) -> Div {
    let t = lang.text();
    let trigger = task.trigger;
    let (name, tint) = match trigger {
        Trigger::BatteryFull => (t.battery_full, theme.accent),
        Trigger::BatteryCritical => (t.battery_critical, theme.danger),
    };
    let (status, status_color) = match (has_battery, task.fired) {
        (false, _) => (t.no_battery, theme.muted),
        (true, false) => (t.ready, theme.accent),
        (true, true) => (t.notified, theme.accent),
    };
    let remove = div()
        .id(("remove-task", trigger as usize))
        .size(px(24.))
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .cursor_pointer().active(|style| style.opacity(0.75))
        .hover(move |style| style.bg(theme.border))
        .on_click(cx.listener(move |this, _, _, cx| {
            this.tasks.retain(|task| task.trigger != trigger);
            background::withdraw_battery_warning(trigger, cx);
            cx.notify();
        }))
        .child(svg().path("icons/close.svg").size(px(16.)).text_color(theme.muted));

    div()
        .flex()
        .items_center()
        .gap(px(10.))
        .h(px(32.))
        .px(px(12.))
        .rounded(px(8.))
        .border_1()
        .border_color(theme.border)
        .bg(theme.bg)
        .text_size(px(13.))
        .child(svg().path(trigger.icon()).size(px(16.)).flex_none().text_color(tint))
        .child(
            div()
                .flex_1()
                .flex()
                .gap(px(6.))
                .child(name)
                .child(div().text_color(theme.muted).child(t.notify_me)),
        )
        .child(
            div()
                .text_size(px(13.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(status_color)
                .child(status),
        )
        .child(remove)
}

fn empty_row(theme: Theme, lang: Lang, cx: &mut Context<PeaSystem>) -> Div {
    let t = lang.text();
    let restore = div()
        .id("restore-tasks")
        .text_color(theme.accent)
        .cursor_pointer().active(|style| style.opacity(0.75))
        .on_click(cx.listener(|this, _, _, cx| {
            this.tasks = default_tasks();
            cx.notify();
        }))
        .child(t.restore);

    div()
        .flex()
        .items_center()
        .justify_between()
        .h(px(32.))
        .px(px(16.))
        .rounded(px(8.))
        .border_1()
        .border_color(theme.border)
        .text_size(px(14.))
        .child(div().text_color(theme.muted).child(t.no_tasks))
        .child(restore)
}

pub fn task_list(state: &PeaSystem, theme: Theme, cx: &mut Context<PeaSystem>) -> Div {
    let lang = state.lang;
    let help = div()
        .id("tasks-help")
        .size(px(20.))
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .border_1()
        .border_color(theme.border)
        .text_color(theme.muted)
        .hover(move |style| style.border_color(theme.accent))
        .tooltip(ui::tooltip(
            lang.text()
                .tasks_help
                .replace("{full}", &BATTERY_FULL.to_string())
                .replace("{critical}", &BATTERY_CRITICAL.to_string()),
            theme,
            lang,
        ))
        .child("?");

    let title = div()
        .flex()
        .items_center()
        .gap(px(10.))
        .text_size(px(12.))
        .child(svg().path("icons/pulse.svg").size(px(16.)).text_color(theme.danger))
        .child(
            div()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(theme.muted)
                .child(lang.text().tasks_title),
        )
        .child(help);

    let list = div().flex().flex_col().gap(px(6.));
    let list = if state.tasks.is_empty() {
        list.child(empty_row(theme, lang, cx))
    } else {
        let has_battery = state.battery.is_some();
        list.children(
            state
                .tasks
                .iter()
                .map(|&task| task_row(task, has_battery, theme, lang, cx)),
        )
    };

    div()
        .flex()
        .flex_col()
        .gap(px(6.))
        .mt(px(2.))
        .pt(px(8.))
        .pb(px(8.))
        .border_t_1()
        .border_color(theme.border)
        .child(title)
        .child(list)
}
