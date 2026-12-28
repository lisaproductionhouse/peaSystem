//! Màn hình hẹn giờ nguồn (chỉ mô phỏng, chưa gọi API hệ thống).
mod model;

use std::time::{Duration, Instant};

use gpui::{App, Context, Div, FontWeight, Task, Window, div, prelude::*, px};
use jiff::Zoned;

use crate::{
    theme::theme,
    ui::{chip, field, stepper},
};
use model::{Mode, PowerAction, Schedule};

pub struct PowerView {
    schedule: Schedule,
    deadline: Option<Instant>,
    notice: Option<String>,
    _ticker: Task<()>,
}

impl PowerView {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let ticker = cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(Duration::from_millis(500)).await;
                if this.update(cx, Self::tick).is_err() {
                    break;
                }
            }
        });
        Self { schedule: Schedule::default(), deadline: None, notice: None, _ticker: ticker }
    }

    fn arm(&mut self) {
        self.deadline = self
            .schedule
            .seconds_until(&Zoned::now())
            .map(|s| Instant::now() + Duration::from_secs(s));
    }

    fn tick(&mut self, cx: &mut Context<Self>) {
        let was_running = self.deadline.is_some();
        if self.deadline.is_some_and(|d| Instant::now() >= d) {
            self.deadline = None;
            let action = self.schedule.action.label().to_lowercase();
            self.notice = Some(format!("Mô phỏng: đã đến giờ {action}"));
            if self.schedule.mode == Mode::Repeat {
                self.arm();
            }
        }
        if was_running || matches!(self.schedule.mode, Mode::At | Mode::Repeat) {
            cx.notify();
        }
    }

    fn step(
        cx: &Context<Self>,
        scale: i32,
        apply: fn(&mut Schedule, i32),
    ) -> impl Fn(&i32, &mut Window, &mut App) + 'static {
        cx.listener(move |this, delta: &i32, _, cx| {
            apply(&mut this.schedule, delta * scale);
            cx.notify();
        })
    }

    /// Cặp chỉnh giờ/phút trên một giá trị tính bằng phút.
    fn hour_minute(cx: &Context<Self>, total: i32, apply: fn(&mut Schedule, i32)) -> Div {
        div()
            .flex()
            .gap_3()
            .child(stepper("hour", format!("{:02} giờ", total / 60), Self::step(cx, 60, apply)))
            .child(stepper("minute", format!("{:02} phút", total % 60), Self::step(cx, 1, apply)))
    }

    fn status(&self, left: Option<u64>) -> Div {
        let t = theme();
        let s = &self.schedule;
        let running = self.deadline.is_some();
        let action = s.action.label();
        let headline = match (s.mode, running) {
            (Mode::Idle, true) => format!("{action} khi máy rảnh đủ, còn"),
            (Mode::Idle, false) => format!("{action} khi máy rảnh đủ"),
            _ => format!("{action} sau"),
        };
        let reminding =
            running && s.remind && left.is_some_and(|l| l <= s.remind_min as u64 * 60);
        let (note, color) = if left.is_none() {
            (s.invalid_reason().to_string(), t.danger)
        } else if reminding {
            ("Sắp thực hiện, hãy lưu công việc".to_string(), t.accent)
        } else if let Some(notice) = &self.notice {
            (notice.clone(), t.accent)
        } else if running {
            ("Đang hẹn giờ (mô phỏng)".to_string(), t.accent)
        } else {
            ("Chưa bắt đầu".to_string(), t.muted)
        };
        div()
            .flex()
            .flex_col()
            .items_center()
            .gap_1()
            .p_4()
            .rounded_lg()
            .bg(t.surface)
            .border_1()
            .border_color(if running { t.accent } else { t.border })
            .child(div().text_sm().text_color(t.muted).child(headline))
            .child(
                div()
                    .text_size(px(44.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(left.map_or("--:--:--".into(), clock)),
            )
            .child(div().text_xs().text_color(color).child(note))
    }

    fn form(&self, now: &Zoned, cx: &Context<Self>) -> Div {
        let s = &self.schedule;

        let actions = PowerAction::ALL.chunks(3).enumerate().map(|(row, items)| {
            div().flex().gap_2().children(items.iter().enumerate().map(|(i, &action)| {
                chip(("action", row * 3 + i), action.label(), s.action == action).on_click(
                    cx.listener(move |this, _, _, cx| {
                        this.schedule.action = action;
                        cx.notify();
                    }),
                )
            }))
        });

        let modes = Mode::ALL.iter().enumerate().map(|(i, &mode)| {
            chip(("mode", i), mode.label(), s.mode == mode).on_click(cx.listener(
                move |this, _, _, cx| {
                    this.schedule.mode = mode;
                    this.notice = None;
                    cx.notify();
                },
            ))
        });

        let fields = div().flex().flex_col().gap_2();
        let fields = match s.mode {
            Mode::At => fields
                .child(field(
                    "Ngày",
                    stepper(
                        "date",
                        s.date_label(now),
                        Self::step(cx, 1, |s, d| s.day_offset = (s.day_offset + d).clamp(0, 365)),
                    ),
                ))
                .child(field("Lúc", Self::hour_minute(cx, s.at_min, Schedule::add_at))),
            Mode::Countdown => fields.child(field(
                "Sau",
                Self::hour_minute(cx, s.countdown_min, Schedule::add_countdown),
            )),
            Mode::Idle => fields.child(field(
                "Rảnh đủ",
                Self::hour_minute(cx, s.idle_min, Schedule::add_idle),
            )),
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
                let names = ["T2", "T3", "T4", "T5", "T6", "T7", "CN"];
                let days = names.into_iter().enumerate().map(|(i, name)| {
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
                    .child(field("Lúc", Self::hour_minute(cx, s.at_min, Schedule::add_at)))
            }
        };

        let toggle = chip("remind", if s.remind { "Bật" } else { "Tắt" }, s.remind)
            .flex_none()
            .w_12()
            .on_click(cx.listener(|this, _, _, cx| {
                this.schedule.remind = !this.schedule.remind;
                cx.notify();
            }));
        let remind = div().flex().gap_2().child(toggle).when(s.remind, |row| {
            row.child(stepper(
                "remind-min",
                format!("{} phút", s.remind_min),
                Self::step(cx, 1, |s, d| s.remind_min = (s.remind_min + d).clamp(1, 60)),
            ))
        });

        div()
            .flex()
            .flex_col()
            .gap_4()
            .child(div().flex().flex_col().gap_2().children(actions))
            .child(div().flex().gap_2().children(modes))
            .child(fields)
            .child(field("Nhắc trước", remind))
    }
}

impl Render for PowerView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = theme();
        let now = Zoned::now();
        let running = self.deadline.is_some();
        let left = match self.deadline {
            Some(d) => Some(d.saturating_duration_since(Instant::now()).as_secs_f64().ceil() as u64),
            None => self.schedule.seconds_until(&now),
        };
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
                this.notice = None;
                if this.deadline.take().is_none() {
                    this.arm();
                }
                cx.notify();
            }));

        div()
            .flex()
            .flex_col()
            .gap_4()
            .child(self.status(left))
            .when(!running, |page| page.child(self.form(&now, cx)))
            .child(button)
    }
}

fn clock(secs: u64) -> String {
    let (d, h, m, s) = (secs / 86_400, secs / 3600 % 24, secs / 60 % 60, secs % 60);
    if d > 0 {
        format!("{d} ngày {h:02}:{m:02}:{s:02}")
    } else {
        format!("{h:02}:{m:02}:{s:02}")
    }
}
