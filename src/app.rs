//! Khung ứng dụng: thanh chọn công cụ + vùng nội dung.
use gpui::{Context, Entity, Window, div, prelude::*};

use crate::{
    config,
    theme::{is_dark, theme, toggle},
    tools::power::PowerView,
    ui::chip,
};

/// Thêm tiện ích mới = thêm một biến thể ở đây và một module trong `tools`.
#[derive(Clone, Copy, PartialEq)]
enum Tool {
    Power,
    ChromeCache,
    Optimize,
}

impl Tool {
    const ALL: [Tool; 3] = [Tool::Power, Tool::ChromeCache, Tool::Optimize];

    fn label(self) -> &'static str {
        match self {
            Tool::Power => "Hẹn giờ",
            Tool::ChromeCache => "Dọn Chrome",
            Tool::Optimize => "Tối ưu",
        }
    }
}

pub struct Shell {
    tool: Tool,
    pub power: Entity<PowerView>,
}

impl Shell {
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self { tool: Tool::Power, power: cx.new(PowerView::new) }
    }
}

impl Render for Shell {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = theme();
        let tabs = Tool::ALL.into_iter().enumerate().map(|(i, tool)| {
            chip(("tool", i), tool.label(), self.tool == tool).on_click(cx.listener(
                move |this, _, _, cx| {
                    this.tool = tool;
                    cx.notify();
                },
            ))
        });
        let page = match self.tool {
            Tool::Power => self.power.clone().into_any_element(),
            _ => div()
                .py_8()
                .flex()
                .justify_center()
                .text_color(t.muted)
                .child("Công cụ này sẽ có ở chặng sau")
                .into_any_element(),
        };
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap_3()
            .p_4()
            .bg(t.bg)
            .text_color(t.text)
            .child(div().flex().gap_2().children(tabs).child(
                chip("theme", if is_dark() { "Sáng" } else { "Tối" }, false)
                    .flex_none()
                    .w_12()
                    .on_click(cx.listener(|_, _, _, cx| {
                        toggle();
                        config::save("theme", &is_dark().to_string());
                        cx.notify();
                    })),
            ))
            .child(div().id("page").flex_1().min_h_0().overflow_y_scroll().child(page))
    }
}
