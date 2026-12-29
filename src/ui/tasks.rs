use gpui::{Context, Div, FontWeight, Window, div, prelude::*, px, svg};

use crate::{
    app::PowerTimer,
    i18n::Lang,
    model::{BackgroundTask, sample_tasks},
    theme::Theme,
};

struct HelpTooltip(Theme, Lang);

impl Render for HelpTooltip {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .max_w(px(280.))
            .px(px(10.))
            .py(px(7.))
            .rounded(px(6.))
            .bg(self.0.text)
            .text_color(self.0.surface)
            .font_family(self.1.font())
            .text_size(px(13.))
            .child(self.1.text().tasks_help)
    }
}

fn task_row(
    task: BackgroundTask,
    theme: Theme,
    lang: Lang,
    cx: &mut Context<PowerTimer>,
) -> Div {
    let t = lang.text();
    let name = if task.critical { t.battery_critical } else { t.battery_full };
    let id = task.id;
    let tint = if task.critical { theme.danger } else { theme.accent };
    let remove = div()
        .id(("remove-task", id))
        .size(px(24.))
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .cursor_pointer().active(|style| style.opacity(0.75))
        .hover(move |style| style.bg(theme.border))
        .on_click(cx.listener(move |this, _, _, cx| {
            this.tasks.retain(|task| task.id != id);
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
        .child(svg().path(task.icon).size(px(16.)).flex_none().text_color(tint))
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
                .text_color(theme.accent)
                .child(t.ready),
        )
        .child(remove)
}

fn empty_row(theme: Theme, lang: Lang, cx: &mut Context<PowerTimer>) -> Div {
    let t = lang.text();
    let restore = div()
        .id("restore-tasks")
        .text_color(theme.accent)
        .cursor_pointer().active(|style| style.opacity(0.75))
        .on_click(cx.listener(|this, _, _, cx| {
            this.tasks = sample_tasks();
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

pub fn task_list(state: &PowerTimer, theme: Theme, cx: &mut Context<PowerTimer>) -> Div {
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
        .tooltip(move |_, cx| cx.new(|_| HelpTooltip(theme, lang)).into())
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
        list.children(state.tasks.iter().map(|&task| task_row(task, theme, lang, cx)))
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
