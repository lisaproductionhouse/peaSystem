//! Giao diện màn hình hẹn giờ.
use gpui::{Context, Div, FontWeight, KeyDownEvent, MouseButton, Window, div, prelude::*, px};
use jiff::{ToSpan, Zoned, civil::Date};

use super::{
    PowerView, clock,
    model::{Field, Mode, PowerAction, WEEKDAYS},
};
use crate::{
    theme::theme,
    ui::{card, chip, field, stepper, switch, tile},
};

impl PowerView {
    /// Gõ số vào ô đang chọn; ↑ ↓ tăng giảm, Tab sang ô kế, Enter/Esc kết thúc.
    fn on_key(&mut self, event: &KeyDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        let Some((mut target, mut typed)) = self.editing.take() else {
            return;
        };
        let key = event.keystroke.key.as_str();
        let text = event.keystroke.key_char.as_deref().unwrap_or(key);
        match key {
            "enter" | "escape" => return cx.notify(),
            "tab" => {
                target = self.schedule.next_field(target);
                typed.clear();
            }
            "up" | "down" => {
                self.schedule.step(target, if key == "up" { 1 } else { -1 });
                typed.clear();
            }
            "backspace" => {
                typed.pop();
                self.schedule.set(target, typed.parse().unwrap_or(0));
            }
            _ if text.len() == 1 && text.as_bytes()[0].is_ascii_digit() => {
                if typed.len() >= 2 {
                    typed.clear();
                }
                typed.push_str(text);
                self.schedule.set(target, typed.parse().unwrap_or(0));
            }
            _ => {}
        }
        self.editing = Some((target, typed));
        cx.notify();
    }

    /// `[−] 05 [+] phút`: bấm vào số để gõ trực tiếp.
    fn number(&self, target: Field, unit: &'static str, cx: &Context<Self>) -> Div {
        let id = target.id();
        let active = self.editing.as_ref().is_some_and(|(f, _)| *f == target);
        let value = format!("{:02}", self.schedule.value(target));
        let input = chip((id, 2usize), value, active)
            .flex_none()
            .w_10()
            .on_click(cx.listener(move |this, _, _, cx| {
                this.editing = Some((target, String::new()));
                cx.notify();
            }));
        let on_step = cx.listener(move |this, delta: &i32, _, cx| {
            this.schedule.step(target, *delta);
            cx.notify();
        });
        stepper(id, input, on_step)
            .child(div().text_sm().text_color(theme().muted).child(unit))
    }

    fn time_inputs(&self, cx: &Context<Self>) -> Div {
        div()
            .flex()
            .gap_3()
            .child(self.number(Field::Hour, "giờ", cx))
            .child(self.number(Field::Minute, "phút", cx))
    }

    /// Lịch tháng; ngày đã qua bị làm mờ.
    fn calendar_grid(&self, month: Date, today: Date, cx: &Context<Self>) -> Div {
        let t = theme();
        let lead = month.weekday().to_monday_zero_offset() as usize;
        let count = month.days_in_month() as usize;
        let arrow = |id: &'static str, label: &'static str, months: i64, enabled: bool| {
            chip(id, label, false)
                .flex_none()
                .w_8()
                .when(!enabled, |a| a.opacity(0.3))
                .when(enabled, |a| {
                    a.on_click(cx.listener(move |this, _, _, cx| {
                        this.calendar_month = Some(month.saturating_add(months.months()));
                        cx.notify();
                    }))
                })
        };
        let header = div()
            .flex()
            .items_center()
            .justify_between()
            .child(arrow("prev", "‹", -1, month > today.first_of_month()))
            .child(div().text_sm().child(format!("Tháng {}, {}", month.month(), month.year())))
            .child(arrow("next", "›", 1, true));
        let names = div().flex().gap_1().children(WEEKDAYS.map(|name| {
            div().flex_1().flex().justify_center().text_xs().text_color(t.muted).child(name)
        }));
        let weeks = (0..(lead + count).div_ceil(7)).map(|week| {
            div().flex().gap_1().children((week * 7..week * 7 + 7).map(|slot| {
                if slot < lead || slot >= lead + count {
                    return div().flex_1().into_any_element();
                }
                let date = month.saturating_add(((slot - lead) as i64).days());
                let selected = date == self.schedule.date;
                chip(("cell", slot), (slot - lead + 1).to_string(), selected)
                    .h_8()
                    .when(date == today && !selected, |c| c.border_color(t.muted))
                    .when(date < today, |c| c.opacity(0.3))
                    .when(date >= today, |c| {
                        c.on_click(cx.listener(move |this, _, _, cx| {
                            this.schedule.date = date;
                            this.calendar_month = None;
                            cx.notify();
                        }))
                    })
                    .into_any_element()
            }))
        });
        div()
            .flex()
            .flex_col()
            .gap_1()
            .p_2()
            .rounded_lg()
            .border_1()
            .border_color(t.border)
            .child(header)
            .child(names)
            .children(weeks)
    }

    fn status_card(&self, left: Option<u64>) -> Div {
        let t = theme();
        let s = &self.schedule;
        let running = self.is_running();
        let action = s.action.label();
        let headline = match (s.mode, running) {
            (Mode::Idle, true) => format!("{action} khi máy rảnh đủ, còn"),
            (Mode::Idle, false) => format!("{action} khi máy rảnh đủ"),
            _ => format!("{action} sau"),
        };
        let reminding = running && s.remind && left.is_some_and(|l| l <= self.reminder_secs());
        let (note, color) = if left.is_none() {
            (s.invalid_reason().to_string(), t.danger)
        } else if reminding {
            ("Sắp thực hiện, hãy lưu công việc".to_string(), t.accent)
        } else if let Some(notice) = &self.notice {
            (notice.clone(), t.accent)
        } else if running {
            ("Đang hẹn giờ, đóng cửa sổ vẫn chạy ở khay".to_string(), t.accent)
        } else {
            ("Chưa bắt đầu".to_string(), t.muted)
        };
        let note = if self.dry_run { format!("Chạy thử · {note}") } else { note };
        div()
            .flex()
            .flex_col()
            .items_center()
            .gap_1()
            .py_6()
            .rounded_xl()
            .bg(t.surface)
            .border_1()
            .border_color(if running { t.accent } else { t.border })
            .child(div().text_sm().text_color(t.muted).child(headline))
            .child(
                div()
                    .text_size(px(60.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(left.map_or("--:--:--".into(), clock)),
            )
            .child(div().px_3().py_1().rounded_full().bg(t.control).text_xs().text_color(color).child(note))
    }

    fn form(&self, now: &Zoned, cx: &Context<Self>) -> Div {
        let s = &self.schedule;

        let actions = PowerAction::ALL.chunks(3).enumerate().map(|(row, items)| {
            div().flex().gap_2().children(items.iter().enumerate().map(|(i, &action)| {
                // Máy chưa bật ngủ đông thì làm mờ, không cho chọn.
                let available = action != PowerAction::Hibernate || self.hibernate_available;
                let glyph = match action {
                    PowerAction::Shutdown => "\u{E7E8}",
                    PowerAction::Restart => "\u{E777}",
                    PowerAction::SignOut => "\u{F3B1}",
                    PowerAction::Hibernate => "\u{E74E}",
                    PowerAction::Sleep => "\u{E708}",
                    PowerAction::Lock => "\u{E72E}",
                };
                tile(("action", row * 3 + i), glyph, action.label(), s.action == action)
                    .when(!available, |c| c.opacity(0.35))
                    .when(available, |c| {
                        c.on_click(cx.listener(move |this, _, _, cx| {
                            this.schedule.action = action;
                            cx.notify();
                        }))
                    })
            }))
        });

        let modes = Mode::ALL.iter().enumerate().map(|(i, &mode)| {
            chip(("mode", i), mode.label(), s.mode == mode).on_click(cx.listener(
                move |this, _, _, cx| {
                    this.schedule.mode = mode;
                    this.notice = None;
                    this.calendar_month = None;
                    cx.notify();
                },
            ))
        });

        let fields = div().flex().flex_col().gap_2();
        let fields = match s.mode {
            Mode::At => {
                let today = now.date();
                let open = self.calendar_month.is_some();
                let weekday = WEEKDAYS[s.date.weekday().to_monday_zero_offset() as usize];
                let arrow = if open { "▴" } else { "▾" };
                let label = format!("{weekday}, {}  {arrow}", s.date.strftime("%d/%m/%Y"));
                let picker = chip("date", label, open).flex_none().w(px(180.)).on_click(
                    cx.listener(move |this, _, _, cx| {
                        this.calendar_month = match this.calendar_month {
                            Some(_) => None,
                            None => Some(this.schedule.date.max(today).first_of_month()),
                        };
                        cx.notify();
                    }),
                );
                fields
                    .child(field("Ngày", picker))
                    .when_some(self.calendar_month, |f, month| {
                        f.child(self.calendar_grid(month, today, cx))
                    })
                    .child(field("Lúc", self.time_inputs(cx)))
            }
            Mode::Countdown => fields.child(field("Sau", self.time_inputs(cx))),
            Mode::Idle => fields.child(field("Rảnh đủ", self.time_inputs(cx))),
            Mode::Repeat => {
                let kinds = [("Hàng ngày", false), ("Hàng tuần", true)];
                let kinds = kinds.into_iter().enumerate().map(|(i, (label, weekly))| {
                    chip(("repeat", i), label, s.weekly == weekly).on_click(cx.listener(
                        move |this, _, _, cx| {
                            this.schedule.weekly = weekly;
                            cx.notify();
                        },
                    ))
                });
                let days = WEEKDAYS.into_iter().enumerate().map(|(i, name)| {
                    chip(("weekday", i), name, s.days[i]).on_click(cx.listener(
                        move |this, _, _, cx| {
                            this.schedule.days[i] = !this.schedule.days[i];
                            cx.notify();
                        },
                    ))
                });
                fields
                    .child(div().flex().gap_2().children(kinds))
                    .when(s.weekly, |f| f.child(div().flex().gap_1().children(days)))
                    .child(field("Lúc", self.time_inputs(cx)))
            }
        };

        let toggle = switch("remind", s.remind)
            .on_click(cx.listener(|this, _, _, cx| {
                this.schedule.remind = !this.schedule.remind;
                cx.notify();
            }));
        let remind = div()
            .flex()
            .items_center()
            .gap_3()
            .when(s.remind, |row| row.child(self.number(Field::Remind, "phút", cx)))
            .child(toggle);

        let forceable = matches!(
            s.action,
            PowerAction::Shutdown | PowerAction::Restart | PowerAction::SignOut
        );
        let force = switch("force", s.force)
            .on_click(cx.listener(|this, _, _, cx| {
                this.schedule.force = !this.schedule.force;
                cx.notify();
            }));
        let warning = div()
            .text_xs()
            .text_color(theme().danger)
            .child("Dữ liệu chưa lưu sẽ bị mất");

        let modes = div().flex().gap_1().p_1().rounded_lg().bg(theme().control).children(modes);
        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(card().gap_2().children(actions))
            .child(card().child(modes).child(fields))
            .child(
                card()
                    .child(field("Nhắc trước", remind))
                    .when(forceable, |c| c.child(field("Buộc đóng ứng dụng", force)))
                    .when(forceable && s.force, |c| c.child(warning)),
            )
    }
}

impl Render for PowerView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = theme();
        let now = Zoned::now();
        let running = self.is_running();
        let left = self.remaining().or_else(|| self.schedule.seconds_until(&now));
        let button = div()
            .id("main")
            .h(px(44.))
            .flex()
            .items_center()
            .justify_center()
            .rounded_lg()
            .cursor_pointer()
            .font_weight(FontWeight::SEMIBOLD)
            .bg(if running { t.danger } else { t.accent })
            .text_color(t.on_accent)
            .when(left.is_none(), |b| b.opacity(0.4))
            .child(if running { "Hủy tác vụ" } else { "Bắt đầu" })
            .on_click(cx.listener(|this, _, _, cx| {
                this.calendar_month = None;
                if this.is_running() {
                    this.cancel(cx);
                } else {
                    this.notice = None;
                    this.arm();
                    this.persist();
                    cx.notify();
                }
            }));

        div()
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::on_key))
            // Bấm chỗ khác thì thôi gõ; bấm vào ô số sẽ chọn lại ngay sau đó.
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    if this.editing.take().is_some() {
                        cx.notify();
                    }
                }),
            )
            .size_full()
            .flex()
            .flex_col()
            .child(
                div().id("form").flex_1().min_h_0().overflow_y_scroll().child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_3()
                        .p_4()
                        .child(self.status_card(left))
                        .when(!running, |page| page.child(self.form(&now, cx))),
                ),
            )
            .child(div().px_4().py_3().border_t_1().border_color(t.border).child(button))
    }
}
