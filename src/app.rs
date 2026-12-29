use gpui::{Context, FocusHandle, Window, div, prelude::*, px};

use crate::{
    model::{Action, BackgroundTask, TimeInput, sample_tasks},
    theme::Theme,
    ui,
};

pub struct PowerTimer {
    pub dark: bool,
    pub action: Action,
    pub time: TimeInput,
    pub focus: [FocusHandle; 3],
    pub tasks: Vec<BackgroundTask>,
}

impl PowerTimer {
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            dark: false,
            action: Action::Sleep,
            time: TimeInput::new(30 * 60),
            focus: std::array::from_fn(|_| cx.focus_handle()),
            tasks: sample_tasks(),
        }
    }
}

impl Render for PowerTimer {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::new(self.dark);
        let toggle = cx.listener(|this: &mut Self, _, _, cx| {
            this.dark = !this.dark;
            cx.notify();
        });

        let panel = div()
            .id("content")
            .flex_1()
            .min_h(px(0.))
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap(px(12.))
            .p(px(26.))
            .rounded(px(14.))
            .border_1()
            .border_color(theme.border)
            .bg(theme.surface)
            .child(ui::section_title("ACTION", theme))
            .child(ui::action_grid(self, theme, cx))
            .child(ui::section_title("QUICK PRESETS", theme))
            .child(ui::preset_row(self, theme, cx))
            .child(ui::section_title("CUSTOM TIME", theme))
            .child(ui::time_fields(self, theme, cx))
            .child(ui::task_list(self, theme, cx));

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
            .child(panel)
    }
}
