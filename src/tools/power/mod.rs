//! Hẹn giờ nguồn: trạng thái, bộ đếm và thực hiện tác vụ.
mod model;
mod system;
mod view;

use std::time::Duration;

use gpui::{
    App, Context, EventEmitter, FocusHandle, SystemNotification, SystemNotificationAction, Task,
};
use jiff::{Timestamp, Zoned, civil::Date};
use serde::Deserialize;

use crate::config;
use model::{Field, Mode, Schedule};

/// Trễ hơn mức này (máy đang ngủ lúc đến giờ) thì bỏ qua, không chạy bù.
const MISSED_MS: i64 = 2 * 60 * 1000;
const TOAST_TAG: &str = "power-timer";
pub const CANCEL_ACTION: &str = "cancel";

/// Đến lúc nhắc hoặc có điều cần báo: ứng dụng sẽ hiện cửa sổ lên.
pub struct Alert;

#[derive(Clone, Copy)]
enum Deadline {
    /// Mốc giờ thật, tính bằng mili giây Unix.
    At(i64),
    /// Chờ máy rảnh đủ lâu; chỉ tính thời gian rảnh từ mốc này.
    Idle(i64),
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct Saved {
    schedule: Schedule,
    /// Lịch lặp đang bật thì bật lại khi mở app.
    repeating: bool,
}

pub struct PowerView {
    schedule: Schedule,
    deadline: Option<Deadline>,
    reminded: bool,
    notice: Option<String>,
    /// Ô số đang chọn và các chữ số đã gõ.
    editing: Option<(Field, String)>,
    /// Tháng đang xem khi lịch mở.
    calendar_month: Option<Date>,
    focus: FocusHandle,
    /// `--dry-run`: đếm đầy đủ nhưng không thực hiện thật.
    dry_run: bool,
    hibernate_available: bool,
    /// JSON ghi gần nhất, để chỉ ghi khi có thay đổi.
    saved_json: String,
    last_tick: i64,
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
        let saved: Saved = config::load("power");
        let mut view = Self {
            schedule: saved.schedule,
            deadline: None,
            reminded: false,
            notice: None,
            editing: None,
            calendar_month: None,
            focus: cx.focus_handle(),
            dry_run: std::env::args().any(|arg| arg == "--dry-run"),
            hibernate_available: system::hibernate_available(),
            saved_json: String::new(),
            last_tick: now_ms(),
            _ticker: ticker,
        };
        if saved.repeating && view.schedule.mode == Mode::Repeat {
            view.arm();
        }
        view
    }

    pub fn is_running(&self) -> bool {
        self.deadline.is_some()
    }

    pub fn cancel(&mut self, cx: &mut Context<Self>) {
        self.deadline = None;
        self.notice = None;
        self.persist();
        cx.dismiss_system_notification(TOAST_TAG);
        cx.notify();
    }

    /// Dòng mô tả cho tooltip ở khay; `None` khi không hẹn giờ.
    pub fn summary(&self) -> Option<String> {
        let left = self.remaining()?;
        Some(format!("{} sau {}", self.schedule.action.label(), clock(left)))
    }

    fn remaining(&self) -> Option<u64> {
        Some(match self.deadline? {
            Deadline::At(at) => ((at - now_ms()).max(0) as u64).div_ceil(1000),
            Deadline::Idle(since) => {
                let counted = (now_ms() - since).max(0) as u64 / 1000;
                let idle = system::idle_time().as_secs().min(counted);
                (self.schedule.idle_min.max(0) as u64 * 60).saturating_sub(idle)
            }
        })
    }

    fn reminder_secs(&self) -> u64 {
        self.schedule.remind_min.max(0) as u64 * 60
    }

    fn arm(&mut self) {
        let secs = self.schedule.seconds_until(&Zoned::now());
        self.deadline = secs.map(|secs| match self.schedule.mode {
            Mode::Idle => Deadline::Idle(now_ms()),
            _ => Deadline::At(now_ms() + secs as i64 * 1000),
        });
        // Hẹn ngắn hơn khoảng nhắc thì không cần nhắc.
        self.reminded = secs.is_some_and(|secs| secs <= self.reminder_secs());
    }

    fn tick(&mut self, cx: &mut Context<Self>) {
        self.persist();
        let now = now_ms();
        // Hai nhịp cách nhau xa nghĩa là máy vừa ngủ dậy: đo thời gian rảnh lại từ đầu.
        if let Some(Deadline::Idle(since)) = &mut self.deadline {
            if now - self.last_tick > 10_000 {
                *since = now;
            }
        }
        self.last_tick = now;

        let running = self.is_running();
        if let Some(left) = self.remaining() {
            if left == 0 {
                self.fire(cx);
            } else if left > self.reminder_secs() {
                // Người dùng quay lại máy thì lần rảnh sau vẫn nhắc.
                if matches!(self.deadline, Some(Deadline::Idle(_))) {
                    self.reminded = false;
                }
            } else if self.schedule.remind && !self.reminded {
                self.reminded = true;
                self.remind(left, cx);
            }
        }
        if running || matches!(self.schedule.mode, Mode::At | Mode::Repeat) {
            cx.notify();
        }
    }

    fn fire(&mut self, cx: &mut Context<Self>) {
        let late = match self.deadline.take() {
            Some(Deadline::At(at)) => now_ms() - at,
            _ => 0,
        };
        if self.schedule.mode == Mode::Repeat {
            self.arm();
        }
        self.persist();
        let (action, force) = (self.schedule.action, self.schedule.force);
        let name = action.label().to_lowercase();
        if late > MISSED_MS {
            self.report(format!("Đã bỏ lỡ giờ {name} vì máy đang ngủ"), cx);
        } else if self.dry_run {
            self.report(format!("Đã đến giờ {name} (không thực hiện thật)"), cx);
        } else {
            self.notice = Some(format!("Đã gửi lệnh {name}"));
            // Chạy ở luồng nền vì lệnh ngủ chỉ trả về sau khi máy thức dậy.
            let task = cx
                .background_executor()
                .spawn(async move { system::run(action, force) });
            cx.spawn(async move |this, cx| {
                if let Err(error) = task.await {
                    let _ = this.update(cx, |this, cx| {
                        this.report(format!("Không thể {name}: {error}"), cx);
                    });
                }
            })
            .detach();
        }
    }

    fn remind(&mut self, left: u64, cx: &mut Context<Self>) {
        let cancel = SystemNotificationAction {
            id: CANCEL_ACTION.into(),
            label: "Hủy hẹn giờ".into(),
        };
        let action = self.schedule.action.label();
        let body = format!("{action} sau {}. Hãy lưu công việc.", clock(left));
        toast(body, vec![cancel], cx);
        cx.emit(Alert);
    }

    /// Báo trên thẻ trạng thái, bằng toast và mở cửa sổ.
    fn report(&mut self, message: String, cx: &mut Context<Self>) {
        toast(message.clone(), Vec::new(), cx);
        self.notice = Some(message);
        cx.emit(Alert);
        cx.notify();
    }

    /// Ghi cấu hình khi có thay đổi.
    fn persist(&mut self) {
        let repeating = self.is_running() && self.schedule.mode == Mode::Repeat;
        let json = serde_json::json!({ "schedule": self.schedule, "repeating": repeating });
        let json = json.to_string();
        if json != self.saved_json {
            config::save("power", &json);
            self.saved_json = json;
        }
    }
}

fn toast(body: String, actions: Vec<SystemNotificationAction>, cx: &mut App) {
    cx.show_system_notification(SystemNotification {
        tag: TOAST_TAG.into(),
        title: "peaSystem".into(),
        body: body.into(),
        actions,
    });
}

fn now_ms() -> i64 {
    Timestamp::now().as_millisecond()
}

fn clock(secs: u64) -> String {
    let (d, h, m, s) = (secs / 86_400, secs / 3600 % 24, secs / 60 % 60, secs % 60);
    if d > 0 {
        format!("{d} ngày {h:02}:{m:02}:{s:02}")
    } else {
        format!("{h:02}:{m:02}:{s:02}")
    }
}
