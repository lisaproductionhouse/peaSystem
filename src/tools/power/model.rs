//! Dữ liệu và cách tính lịch, không phụ thuộc giao diện.
use jiff::{ToSpan, Zoned};

const MAX_DURATION_MIN: i32 = 99 * 60 + 59;

#[derive(Clone, Copy, PartialEq)]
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

#[derive(Clone, Copy, PartialEq)]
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

pub struct Schedule {
    pub action: PowerAction,
    pub mode: Mode,
    /// Số ngày tính từ hôm nay (chế độ Thời điểm).
    pub day_offset: i32,
    /// Phút trong ngày (Thời điểm, Lặp lại).
    pub at_min: i32,
    pub countdown_min: i32,
    pub idle_min: i32,
    pub weekly: bool,
    /// Thứ Hai đến Chủ nhật.
    pub days: [bool; 7],
    pub remind: bool,
    pub remind_min: i32,
}

impl Default for Schedule {
    fn default() -> Self {
        Self {
            action: PowerAction::Shutdown,
            mode: Mode::Countdown,
            day_offset: 0,
            at_min: 23 * 60,
            countdown_min: 60,
            idle_min: 30,
            weekly: false,
            days: [true, true, true, true, true, false, false],
            remind: true,
            remind_min: 5,
        }
    }
}

impl Schedule {
    pub fn add_at(&mut self, minutes: i32) {
        self.at_min = (self.at_min + minutes).rem_euclid(24 * 60);
    }

    pub fn add_countdown(&mut self, minutes: i32) {
        self.countdown_min = (self.countdown_min + minutes).clamp(1, MAX_DURATION_MIN);
    }

    pub fn add_idle(&mut self, minutes: i32) {
        self.idle_min = (self.idle_min + minutes).clamp(1, MAX_DURATION_MIN);
    }

    pub fn date_label(&self, now: &Zoned) -> String {
        match self.day_offset {
            0 => "Hôm nay".into(),
            1 => "Ngày mai".into(),
            n => now
                .date()
                .saturating_add(i64::from(n).days())
                .strftime("%d/%m/%Y")
                .to_string(),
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
            Mode::At => i64::from(self.day_offset) * 86_400 + at_s - now_s,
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
            Mode::Repeat => "Hãy chọn ít nhất một ngày trong tuần",
            _ => "Thời điểm này đã qua, hãy chọn lúc khác",
        }
    }
}
