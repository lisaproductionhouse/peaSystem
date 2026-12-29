//! Widget dùng chung cho mọi công cụ.
use std::rc::Rc;

use gpui::{App, ClickEvent, Div, ElementId, SharedString, Stateful, Window, div, prelude::*, px};

use crate::theme::theme;

/// Biểu tượng hệ thống, có sẵn trên Windows 10 và 11.
pub fn icon(glyph: &'static str) -> Div {
    div().font_family("Segoe MDL2 Assets").child(glyph)
}

fn base(id: impl Into<ElementId>, selected: bool) -> Stateful<Div> {
    let t = theme();
    div()
        .id(id)
        .flex_1()
        .h(px(32.))
        .flex()
        .items_center()
        .justify_center()
        .rounded_md()
        .border_1()
        .text_sm()
        .cursor_pointer()
        .bg(if selected { t.selected } else { t.control })
        .border_color(if selected { t.accent } else { t.control })
        .hover(move |s| s.border_color(if selected { t.accent } else { t.muted }))
}

/// Ô chọn: dùng cho chế độ, ngày, nút nhỏ.
pub fn chip(id: impl Into<ElementId>, label: impl Into<SharedString>, selected: bool) -> Stateful<Div> {
    base(id, selected).child(label.into())
}

/// Ô lớn có biểu tượng.
pub fn tile(id: impl Into<ElementId>, glyph: &'static str, label: &'static str, selected: bool) -> Stateful<Div> {
    base(id, selected)
        .h(px(70.))
        .flex_col()
        .gap_2()
        .child(icon(glyph).text_lg().when(selected, |i| i.text_color(theme().accent)))
        .child(label)
}

pub fn nav_item(id: impl Into<ElementId>, glyph: &'static str, label: &'static str, selected: bool) -> Stateful<Div> {
    let t = theme();
    div()
        .id(id)
        .h(px(36.))
        .px_3()
        .flex()
        .items_center()
        .gap_3()
        .rounded_md()
        .text_sm()
        .cursor_pointer()
        .when(selected, |d| d.bg(t.selected))
        .hover(move |s| s.bg(if selected { t.selected } else { t.control }))
        .child(icon(glyph).when(selected, |i| i.text_color(t.accent)))
        .child(label)
}

pub fn switch(id: &'static str, on: bool) -> Stateful<Div> {
    let t = theme();
    div()
        .id(id)
        .flex_none()
        .w(px(40.))
        .h(px(22.))
        .px(px(3.))
        .flex()
        .items_center()
        .rounded_full()
        .cursor_pointer()
        .bg(if on { t.accent } else { t.border })
        .when(on, |s| s.justify_end())
        .child(div().size(px(16.)).rounded_full().bg(if on { t.on_accent } else { t.muted }))
}

pub fn card() -> Div {
    let t = theme();
    div().flex().flex_col().gap_3().p_4().rounded_xl().bg(t.surface).border_1().border_color(t.border)
}

/// `[−] giá trị [+]`; giữ Shift khi bấm để nhảy 10 đơn vị.
pub fn stepper(
    id: &'static str,
    value: impl IntoElement,
    on_step: impl Fn(&i32, &mut Window, &mut App) + 'static,
) -> Div {
    let on_step = Rc::new(on_step);
    let button = |index: usize, label: &'static str, delta: i32| {
        let on_step = on_step.clone();
        chip((id, index), label, false)
            .flex_none()
            .w_7()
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
        .child(value)
        .child(button(1, "+", 1))
}

/// Một hàng "nhãn ... điều khiển".
pub fn field(label: &'static str, control: impl IntoElement) -> Div {
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap_2()
        .child(div().text_sm().child(label))
        .child(control)
}
