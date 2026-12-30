//! UI strings for EN / VI / CN.

#[derive(Clone, Copy, PartialEq)]
pub enum Lang {
    En,
    Vi,
    Cn,
}

impl Lang {
    pub const ALL: [Lang; 3] = [Self::En, Self::Vi, Self::Cn];

    pub fn code(self) -> &'static str {
        match self {
            Self::En => "EN",
            Self::Vi => "VI",
            Self::Cn => "CN",
        }
    }

    /// Chinese gets its own font so that Simplified glyphs are used.
    pub fn font(self) -> &'static str {
        match self {
            Self::Cn => "Microsoft YaHei UI",
            _ => "Segoe UI",
        }
    }

    pub fn text(self) -> &'static Text {
        match self {
            Self::En => &EN,
            Self::Vi => &VI,
            Self::Cn => &CN,
        }
    }
}

/// A new field here will not compile until all three languages have it.
pub struct Text {
    /// Same order as `Action::ALL`.
    pub actions: [&'static str; 8],
    /// Same order as `PRESETS`.
    pub presets: [&'static str; 6],
    pub time_labels: [&'static str; 3],
    pub units: [&'static str; 3],
    pub action: &'static str,
    pub quick_presets: &'static str,
    pub custom_time: &'static str,
    pub swipe_cancel: &'static str,
    pub set_time: &'static str,
    pub start: &'static str,
    pub press_enter: &'static str,
    pub running: &'static str,
    pub press_esc: &'static str,
    pub reset: &'static str,
    pub done_sent: &'static str,
    pub done_dry_run: &'static str,
    pub done_missed: &'static str,
    pub done_failed: &'static str,
    pub missed_detail: &'static str,
    pub hibernate_off: &'static str,
    pub reminder_title: &'static str,
    pub reminder_body: &'static str,
    pub cancel_timer: &'static str,
    pub open_app: &'static str,
    pub quit: &'static str,
    pub tray_running: &'static str,
    pub scheduled: &'static str,
    pub to_action: &'static str,
    pub notify_before: &'static str,
    pub tasks_title: &'static str,
    pub tasks_help: &'static str,
    pub battery_full: &'static str,
    pub battery_critical: &'static str,
    pub notify_me: &'static str,
    pub ready: &'static str,
    pub no_tasks: &'static str,
    pub restore: &'static str,
}

static EN: Text = Text {
    actions: ["Shutdown", "Restart", "Sleep", "Lock", "Hibernate", "Sign Out", "Display Off", "Mute Audio"],
    presets: ["5 min", "10 min", "30 min", "1 hr", "2 hrs", "8 hrs"],
    time_labels: ["HOURS", "MINUTES", "SECONDS"],
    units: ["h", "m", "s"],
    action: "ACTION",
    quick_presets: "QUICK PRESETS",
    custom_time: "CUSTOM TIME",
    swipe_cancel: "Swipe to Cancel",
    set_time: "SET A TIME",
    start: "TAP TO START",
    press_enter: "or press Enter",
    running: "RUNNING",
    press_esc: "Press Esc to cancel",
    reset: "TAP TO RESET",
    done_sent: "{action}: command sent",
    done_dry_run: "Dry run: {action} skipped",
    done_missed: "Missed: {action}",
    done_failed: "{action} failed",
    missed_detail: "The PC was asleep at the scheduled time, so nothing was run.",
    hibernate_off: "Hibernation is off. To enable it, run as admin: powercfg /hibernate on",
    reminder_title: "{action} in {minutes} min",
    reminder_body: "Scheduled for {time}.",
    cancel_timer: "Cancel timer",
    open_app: "Open peaSystem",
    quit: "Quit",
    tray_running: "{action} in {time}",
    scheduled: "SCHEDULED TRIGGER",
    to_action: "to {action}",
    notify_before: "Notify 5 min before",
    tasks_title: "ACTIVE BACKGROUND TASKS",
    tasks_help: "Smart triggers watch for a condition, such as battery level. These are sample tasks.",
    battery_full: "Smart Trigger: Battery Full",
    battery_critical: "Smart Trigger: Battery Critical",
    notify_me: "— notify me",
    ready: "READY · NOTIFY ME",
    no_tasks: "No background tasks",
    restore: "Restore sample tasks",
};

static VI: Text = Text {
    actions: ["Tắt máy", "Khởi động lại", "Ngủ", "Khóa máy", "Ngủ đông", "Đăng xuất", "Tắt màn hình", "Tắt tiếng"],
    presets: ["5 phút", "10 phút", "30 phút", "1 giờ", "2 giờ", "8 giờ"],
    time_labels: ["GIỜ", "PHÚT", "GIÂY"],
    units: ["h", "p", "s"],
    action: "HÀNH ĐỘNG",
    quick_presets: "CHỌN NHANH",
    custom_time: "THỜI GIAN TÙY CHỈNH",
    swipe_cancel: "Vuốt để hủy",
    set_time: "CHỌN THỜI GIAN",
    start: "BẮT ĐẦU",
    press_enter: "hoặc nhấn Enter",
    running: "ĐANG CHẠY",
    press_esc: "Nhấn Esc để hủy",
    reset: "ĐẶT LẠI",
    done_sent: "Đã gửi lệnh: {action}",
    done_dry_run: "Chạy thử: bỏ qua {action}",
    done_missed: "Đã lỡ giờ: {action}",
    done_failed: "{action} thất bại",
    missed_detail: "Máy đang ngủ lúc đến giờ nên không chạy bù.",
    hibernate_off: "Ngủ đông đang tắt. Bật bằng lệnh (quyền Admin): powercfg /hibernate on",
    reminder_title: "{action} sau {minutes} phút",
    reminder_body: "Sẽ thực hiện lúc {time}.",
    cancel_timer: "Hủy hẹn giờ",
    open_app: "Mở peaSystem",
    quit: "Thoát",
    tray_running: "{action} sau {time}",
    scheduled: "LỊCH HẸN",
    to_action: "Hẹn: {action}",
    notify_before: "Báo trước 5 phút",
    tasks_title: "TÁC VỤ NỀN ĐANG HOẠT ĐỘNG",
    tasks_help: "Kích hoạt thông minh theo dõi một điều kiện, ví dụ mức pin. Đây là các tác vụ mẫu.",
    battery_full: "Tự động: Pin đầy",
    battery_critical: "Tự động: Pin cực yếu",
    notify_me: "— báo cho tôi",
    ready: "SẴN SÀNG · SẼ BÁO",
    no_tasks: "Không có tác vụ nền",
    restore: "Khôi phục tác vụ mẫu",
};

static CN: Text = Text {
    actions: ["关机", "重启", "睡眠", "锁定", "休眠", "注销", "关闭屏幕", "静音"],
    presets: ["5分钟", "10分钟", "30分钟", "1小时", "2小时", "8小时"],
    time_labels: ["小时", "分钟", "秒"],
    units: ["时", "分", "秒"],
    action: "操作",
    quick_presets: "快速预设",
    custom_time: "自定义时间",
    swipe_cancel: "滑动取消",
    set_time: "请设置时间",
    start: "点击开始",
    press_enter: "或按 Enter 键",
    running: "运行中",
    press_esc: "按 Esc 取消",
    reset: "点击重置",
    done_sent: "已发送指令：{action}",
    done_dry_run: "试运行：已跳过{action}",
    done_missed: "已错过：{action}",
    done_failed: "{action}失败",
    missed_detail: "到点时电脑处于睡眠状态，因此未执行。",
    hibernate_off: "休眠未启用。请以管理员身份运行：powercfg /hibernate on",
    reminder_title: "{minutes} 分钟后{action}",
    reminder_body: "计划于 {time} 执行。",
    cancel_timer: "取消定时",
    open_app: "打开 peaSystem",
    quit: "退出",
    tray_running: "{time} 后{action}",
    scheduled: "定时触发",
    to_action: "定时：{action}",
    notify_before: "提前 5 分钟提醒",
    tasks_title: "活动后台任务",
    tasks_help: "智能触发器会监测电池电量等条件。以下为示例任务。",
    battery_full: "智能触发：电池已充满",
    battery_critical: "智能触发：电量严重不足",
    notify_me: "— 通知我",
    ready: "就绪 · 通知我",
    no_tasks: "没有后台任务",
    restore: "恢复示例任务",
};
