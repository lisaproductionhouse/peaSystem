//! Dữ liệu và cách tính lịch, không phụ thuộc giao diện.
use jiff::{Zoned, civil::Date};
use serde::{Deserialize, Serialize};

const DAY_MIN: i32 = 24 * 60;
const MAX_DURATION_MIN: i32 = 99 * 60 + 59;
pub const WEEKDAYS: [&str; 7] = ["T2", "T3", "T4", "T5", "T6", "T7", "CN"];

#[derive(Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum PowerAction {
    Shutdown,
    Restart,
    SignOut,
    Hibernate,
    Sleep,
    Lock,
}

impl PowerAction {
    pub const ALL: &'static [Self] = &[
        Self::Shutdown,
        Self::Restart,
        Self::SignOut,
        Self::Hibernate,
        Self::Sleep,
        Self::Lock,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Shutdown => "Tắt máy",
            Self::Restart => "Khởi động lại",
            Self::SignOut => "Đăng xuất",
            Self::Hibernate => "Ngủ đông",
            Self::Sleep => "Ngủ",
            Self::Lock => "Khóa màn hình",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Mode {
    At,
    Countdown,
    Repeat,
    Idle,
}

impl Mode {
    pub const ALL: &'static [Self] = &[Self::At, Self::Countdown, Self::Repeat, Self::Idle];

    pub fn label(self) -> &'static str {
        match self {
            Self::At => "Thời điểm",
            Self::Countdown => "Đếm ngược",
            Self::Repeat => "Lặp lại",
            Self::Idle => "Khi rảnh",
        }
    }
}

/// Các ô số gõ được.
#[derive(Clone, Copy, PartialEq)]
pub enum Field {
    Hour,
    Minute,
    Remind,
}

impl Field {
    pub fn id(self) -> &'static str {
        match self {
            Self::Hour => "hour",
            Self::Minute => "minute",
            Self::Remind => "remind-min",
        }
    }
}

#[derive(Serialize, Deserialize)]
#[serde(default)]
pub struct Schedule {
    pub action: PowerAction,
    pub mode: Mode,
    /// Ngày đã chọn (chế độ Thời điểm).
    #[serde(skip, default = "today")]
    pub date: Date,
    /// Phút trong ngày (Thời điểm, Lặp lại).
    pub at_min: i32,
    pub countdown_min: i32,
    pub idle_min: i32,
    pub weekly: bool,
    /// Thứ Hai đến Chủ nhật.
    pub days: [bool; 7],
    pub remind: bool,
    pub remind_min: i32,
    /// Buộc đóng ứng dụng khi tắt máy, khởi động lại, đăng xuất.
    pub force: bool,
}

fn today() -> Date {
    Zoned::now().date()
}

impl Default for Schedule {
    fn default() -> Self {
        Self {
            action: PowerAction::Shutdown,
            mode: Mode::Countdown,
            date: today(),
            at_min: 23 * 60,
            countdown_min: 60,
            idle_min: 30,
            weekly: false,
            days: [true, true, true, true, true, false, false],
            remind: true,
            remind_min: 5,
            force: false,
        }
    }
}

impl Schedule {
    /// Giờ trên đồng hồ (khác với khoảng thời gian).
    fn wall_clock(&self) -> bool {
        matches!(self.mode, Mode::At | Mode::Repeat)
    }

    /// Giá trị (tính bằng phút) mà hai ô giờ/phút đang chỉnh.
    fn minutes(&mut self) -> &mut i32 {
        match self.mode {
            Mode::At | Mode::Repeat => &mut self.at_min,
            Mode::Countdown => &mut self.countdown_min,
            Mode::Idle => &mut self.idle_min,
        }
    }

    pub fn value(&self, field: Field) -> i32 {
        let total = match self.mode {
            Mode::At | Mode::Repeat => self.at_min,
            Mode::Countdown => self.countdown_min,
            Mode::Idle => self.idle_min,
        };
        match field {
            Field::Hour => total / 60,
            Field::Minute => total % 60,
            Field::Remind => self.remind_min,
        }
    }

    /// Đặt giá trị gõ từ bàn phím.
    pub fn set(&mut self, field: Field, value: i32) {
        let max_hour = if self.wall_clock() { 23 } else { 99 };
        match field {
            Field::Remind => self.remind_min = value.clamp(1, 60),
            Field::Hour => {
                let total = self.minutes();
                *total = value.clamp(0, max_hour) * 60 + *total % 60;
            }
            Field::Minute => {
                let total = self.minutes();
                *total = *total / 60 * 60 + value.clamp(0, 59);
            }
        }
    }

    /// Tăng giảm bằng nút −/+ hoặc phím mũi tên.
    pub fn step(&mut self, field: Field, delta: i32) {
        if field == Field::Remind {
            self.remind_min = (self.remind_min + delta).clamp(1, 60);
            return;
        }
        let delta = if field == Field::Hour { delta * 60 } else { delta };
        let wall_clock = self.wall_clock();
        let total = self.minutes();
        *total = if wall_clock {
            (*total + delta).rem_euclid(DAY_MIN)
        } else {
            (*total + delta).clamp(1, MAX_DURATION_MIN)
        };
    }

    /// Ô kế tiếp khi bấm Tab.
    pub fn next_field(&self, field: Field) -> Field {
        match field {
            Field::Hour => Field::Minute,
            Field::Minute if self.remind => Field::Remind,
            _ => Field::Hour,
        }
    }

    /// Số giây đến lần thực hiện kế tiếp; `None` nếu lịch không hợp lệ.
    pub fn seconds_until(&self, now: &Zoned) -> Option<u64> {
        let now_s = i64::from(now.hour()) * 3600
            + i64::from(now.minute()) * 60
            + i64::from(now.second());
        let at_s = i64::from(self.at_min) * 60;
        let secs = match self.mode {
            Mode::Countdown => i64::from(self.countdown_min) * 60,
            Mode::Idle => i64::from(self.idle_min) * 60,
            Mode::At => {
                let days = now.date().until(self.date).ok()?.get_days();
                i64::from(days) * 86_400 + at_s - now_s
            }
            Mode::Repeat => {
                let today = now.weekday().to_monday_zero_offset() as usize;
                (0..=7usize)
                    .filter(|d| !self.weekly || self.days[(today + d) % 7])
                    .map(|d| d as i64 * 86_400 + at_s - now_s)
                    .find(|s| *s > 0)?
            }
        };
        u64::try_from(secs).ok().filter(|s| *s > 0)
    }

    pub fn invalid_reason(&self) -> &'static str {
        match self.mode {
            Mode::At => "Thời điểm này đã qua, hãy chọn lúc khác",
            Mode::Repeat => "Hãy chọn ít nhất một ngày trong tuần",
            _ => "Hãy đặt thời gian lớn hơn 0",
        }
    }
}
