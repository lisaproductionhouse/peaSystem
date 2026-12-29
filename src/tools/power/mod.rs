//! Hẹn giờ nguồn: trạng thái và bộ đếm (mô phỏng, chưa gọi API hệ thống).
mod model;
mod view;

use std::time::{Duration, Instant};

use gpui::{Context, EventEmitter, FocusHandle, Task};
use jiff::{Zoned, civil::Date};

use model::{Field, Mode, Schedule};

/// Đến lúc nhắc hoặc đến giờ: ứng dụng sẽ hiện cửa sổ lên.
pub struct Alert;

pub struct PowerView {
    schedule: Schedule,
    deadline: Option<Instant>,
    reminded: bool,
    notice: Option<String>,
    /// Ô số đang chọn và các chữ số đã gõ.
    editing: Option<(Field, String)>,
    /// Tháng đang xem khi lịch mở.
    calendar_month: Option<Date>,
    focus: FocusHandle,
    _ticker: Task<()>,
}

impl EventEmitter<Alert> for PowerView {}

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
        Self {
            schedule: Schedule::default(),
            deadline: None,
            reminded: false,
            notice: None,
            editing: None,
            calendar_month: None,
            focus: cx.focus_handle(),
            _ticker: ticker,
        }
    }

    pub fn is_running(&self) -> bool {
        self.deadline.is_some()
    }

    pub fn cancel(&mut self, cx: &mut Context<Self>) {
        self.deadline = None;
        self.notice = None;
        cx.notify();
    }

    /// Dòng mô tả cho tooltip ở khay; `None` khi không hẹn giờ.
    pub fn summary(&self) -> Option<String> {
        let left = self.remaining()?;
        Some(format!("{} sau {}", self.schedule.action.label(), clock(left)))
    }

    fn remaining(&self) -> Option<u64> {
        self.deadline
            .map(|d| d.saturating_duration_since(Instant::now()).as_secs_f64().ceil() as u64)
    }

    fn reminder_secs(&self) -> u64 {
        self.schedule.remind_min as u64 * 60
    }

    fn arm(&mut self) {
        let secs = self.schedule.seconds_until(&Zoned::now());
        self.deadline = secs.map(|s| Instant::now() + Duration::from_secs(s));
        // Hẹn ngắn hơn khoảng nhắc thì không cần bật lại cửa sổ.
        self.reminded = secs.is_some_and(|s| s <= self.reminder_secs());
    }

    fn tick(&mut self, cx: &mut Context<Self>) {
        let running = self.is_running();
        if let Some(left) = self.remaining() {
            if left == 0 {
                self.deadline = None;
                let action = self.schedule.action.label().to_lowercase();
                self.notice = Some(format!("Mô phỏng: đã đến giờ {action}"));
                if self.schedule.mode == Mode::Repeat {
                    self.arm();
                }
                cx.emit(Alert);
            } else if self.schedule.remind && !self.reminded && left <= self.reminder_secs() {
                self.reminded = true;
                cx.emit(Alert);
            }
        }
        if running || matches!(self.schedule.mode, Mode::At | Mode::Repeat) {
            cx.notify();
        }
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
