//! Widget dùng chung cho mọi công cụ.
use std::rc::Rc;

use gpui::{
    App, ClickEvent, Div, ElementId, SharedString, Stateful, Window, div, prelude::*, px,
};

use crate::theme::theme;

/// Ô chọn: dùng cho tab, tác vụ, chế độ, thứ trong tuần.
pub fn chip(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    selected: bool,
) -> Stateful<Div> {
    let t = theme();
    div()
        .id(id)
        .flex_1()
        .h_9()
        .flex()
        .items_center()
        .justify_center()
        .rounded_md()
        .border_1()
        .text_sm()
        .cursor_pointer()
        .bg(if selected { t.selected } else { t.surface })
        .border_color(if selected { t.accent } else { t.border })
        .hover(move |s| s.border_color(t.accent))
        .child(label.into())
}

/// `[−] giá trị [+]`; giữ Shift khi bấm để nhảy 10 đơn vị.
pub fn stepper(
    id: &'static str,
    value: impl Into<SharedString>,
    on_step: impl Fn(&i32, &mut Window, &mut App) + 'static,
) -> Div {
    let on_step = Rc::new(on_step);
    let button = |index: usize, label: &'static str, delta: i32| {
        let on_step = on_step.clone();
        chip((id, index), label, false)
            .flex_none()
            .w_8()
            .on_click(move |e: &ClickEvent, window, cx| {
                let step = if e.modifiers().shift { 10 } else { 1 };
                on_step(&(delta * step), window, cx)
            })
    };
    div()
        .flex()
        .items_center()
        .gap_1()
        .child(button(0, "−", -1))
        .child(div().min_w(px(68.)).flex().justify_center().text_sm().child(value.into()))
        .child(button(1, "+", 1))
}

/// Một hàng "nhãn ... điều khiển".
pub fn field(label: &'static str, control: impl IntoElement) -> Div {
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap_2()
        .child(div().text_sm().text_color(theme().muted).child(label))
        .child(control)
}
