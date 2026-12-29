//! Khung ứng dụng: thanh chọn công cụ + vùng nội dung.
use gpui::{Context, Entity, FontWeight, Window, div, prelude::*, px};

use crate::{
    config,
    theme::{is_dark, theme, toggle},
    tools::power::PowerView,
    ui::{icon, nav_item},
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

    fn glyph(self) -> &'static str {
        match self {
            Tool::Power => "\u{E916}",
            Tool::ChromeCache => "\u{E74D}",
            Tool::Optimize => "\u{EC4A}",
        }
    }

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
        let nav = Tool::ALL.into_iter().enumerate().map(|(i, tool)| {
            nav_item(("tool", i), tool.glyph(), tool.label(), self.tool == tool).on_click(cx.listener(
                move |this, _, _, cx| {
                    this.tool = tool;
                    cx.notify();
                },
            ))
        });
        let page = match self.tool {
            Tool::Power => self.power.clone().into_any_element(),
            _ => div()
                .size_full()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap_3()
                .text_color(t.muted)
                .child(icon(self.tool.glyph()).text_3xl())
                .child("Công cụ này sẽ có ở chặng sau")
                .into_any_element(),
        };
        let (glyph, label) = if is_dark() {
            ("\u{E706}", "Nền sáng")
        } else {
            ("\u{E708}", "Nền tối")
        };
        let sidebar = div()
            .w(px(168.))
            .flex_none()
            .flex()
            .flex_col()
            .gap_1()
            .p_3()
            .bg(t.surface)
            .border_r_1()
            .border_color(t.border)
            .child(div().px_3().py_2().text_lg().font_weight(FontWeight::BOLD).child("peaSystem"))
            .children(nav)
            .child(div().flex_1())
            .child(nav_item("theme", glyph, label, false).on_click(cx.listener(|_, _, _, cx| {
                toggle();
                config::save("theme", &is_dark().to_string());
                cx.notify();
            })));
        div()
            .size_full()
            .flex()
            .bg(t.bg)
            .text_color(t.text)
            .child(sidebar)
            .child(div().flex_1().min_w_0().h_full().child(page))
    }
}
