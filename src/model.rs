//! App state and time arithmetic. Nothing here touches the PC.
use chrono::{DateTime, Local, TimeDelta};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Action {
    Shutdown,
    Restart,
    Sleep,
    Lock,
    Hibernate,
    SignOut,
    DisplayOff,
    MuteAudio,
}

impl Action {
    pub const ALL: [Action; 8] = [
        Self::Shutdown,
        Self::Restart,
        Self::Sleep,
        Self::Lock,
        Self::Hibernate,
        Self::SignOut,
        Self::DisplayOff,
        Self::MuteAudio,
    ];

    pub fn icon(self) -> &'static str {
        match self {
            Self::Shutdown => "icons/power.svg",
            Self::Restart => "icons/restart.svg",
            Self::Sleep => "icons/moon.svg",
            Self::Lock => "icons/lock.svg",
            Self::Hibernate => "icons/laptop.svg",
            Self::SignOut => "icons/logout.svg",
            Self::DisplayOff => "icons/display-off.svg",
            Self::MuteAudio => "icons/mute.svg",
        }
    }
}

/// Seconds.
pub const PRESETS: [u32; 6] = [300, 600, 1800, 3600, 7200, 28800];

const MAX: [u32; 3] = [99, 59, 59];

pub struct TimeInput {
    /// hours, minutes, seconds
    pub parts: [u32; 3],
    /// Field being typed into: further digits append instead of replacing.
    typing: Option<usize>,
}

impl TimeInput {
    pub fn new(total: u32) -> Self {
        let mut input = Self { parts: [0; 3], typing: None };
        input.set_total(total);
        input
    }

    pub fn total(&self) -> u32 {
        self.parts[0] * 3600 + self.parts[1] * 60 + self.parts[2]
    }

    pub fn set_total(&mut self, secs: u32) {
        self.parts = [secs / 3600, secs / 60 % 60, secs % 60];
        self.typing = None;
    }

    pub fn reset_typing(&mut self) {
        self.typing = None;
    }

    /// Adds or subtracts one, wrapping around at the ends.
    pub fn step(&mut self, i: usize, up: bool) {
        let len = MAX[i] + 1;
        self.parts[i] = (self.parts[i] + if up { 1 } else { len - 1 }) % len;
        self.typing = None;
    }

    /// Returns true when the key was used by the field.
    pub fn key(&mut self, i: usize, key: &str) -> bool {
        match key {
            "up" => self.step(i, true),
            "down" => self.step(i, false),
            "delete" => {
                self.parts[i] = 0;
                self.typing = None;
            }
            "backspace" => {
                self.parts[i] /= 10;
                self.typing = Some(i);
            }
            _ => {
                let Some(digit) = key.parse::<u32>().ok().filter(|d| *d < 10) else {
                    return false;
                };
                let appended = self.parts[i] * 10 + digit;
                let append = self.typing == Some(i) && appended <= MAX[i];
                self.parts[i] = if append { appended } else { digit };
                self.typing = Some(i);
            }
        }
        true
    }
}

/// Charge at which the "full" warning goes out, while the charger is in.
pub const BATTERY_FULL: u8 = 85;
/// Charge at which the "critical" warning goes out, while on battery.
pub const BATTERY_CRITICAL: u8 = 15;

#[derive(Clone, Copy)]
pub struct Battery {
    pub percent: u8,
    pub plugged_in: bool,
}

#[derive(Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Trigger {
    BatteryFull,
    BatteryCritical,
}

impl Trigger {
    pub fn icon(self) -> &'static str {
        match self {
            Self::BatteryFull => "icons/battery-full.svg",
            Self::BatteryCritical => "icons/battery-low.svg",
        }
    }

    fn holds(self, battery: Battery) -> bool {
        match self {
            Self::BatteryFull => battery.plugged_in && battery.percent >= BATTERY_FULL,
            Self::BatteryCritical => !battery.plugged_in && battery.percent <= BATTERY_CRITICAL,
        }
    }

    /// A warning goes out once, then waits for the charger to be pulled or put
    /// back, so a charge hovering around the threshold does not repeat it.
    fn rearms(self, battery: Battery) -> bool {
        match self {
            Self::BatteryFull => !battery.plugged_in,
            Self::BatteryCritical => battery.plugged_in,
        }
    }
}

#[derive(Clone, Copy)]
pub struct BackgroundTask {
    pub trigger: Trigger,
    /// Set while its warning is out.
    pub fired: bool,
}

/// What a battery reading did to a task.
#[derive(Debug, PartialEq)]
pub enum TaskChange {
    Fired,
    Rearmed,
}

impl BackgroundTask {
    pub fn observe(&mut self, battery: Battery) -> Option<TaskChange> {
        if self.fired && self.trigger.rearms(battery) {
            self.fired = false;
            Some(TaskChange::Rearmed)
        } else if !self.fired && self.trigger.holds(battery) {
            self.fired = true;
            Some(TaskChange::Fired)
        } else {
            None
        }
    }
}

pub fn default_tasks() -> Vec<BackgroundTask> {
    [Trigger::BatteryCritical, Trigger::BatteryFull]
        .map(|trigger| BackgroundTask {
            trigger,
            fired: false,
        })
        .to_vec()
}

/// How late a timer may still run. Any later means the PC slept through it.
const GRACE: TimeDelta = TimeDelta::minutes(2);
/// How long before the end the reminder goes out.
const REMINDER_SECS: u32 = 5 * 60;

#[derive(Clone, Copy)]
pub struct Countdown {
    pub action: Action,
    pub total: u32,
    /// A wall-clock time, so that a nap in between does not push it back.
    pub at: DateTime<Local>,
}

/// Whether a countdown should run now.
pub enum Due {
    NotYet,
    Now,
    /// The PC was asleep when the time came.
    Missed,
}

impl Countdown {
    pub fn new(action: Action, total: u32, now: DateTime<Local>) -> Self {
        Self {
            action,
            total,
            at: now + TimeDelta::seconds(total.into()),
        }
    }

    /// Rounded up, so that 00:00:00 only shows once the time is reached.
    pub fn seconds_left(&self, now: DateTime<Local>) -> u32 {
        let ms = (self.at - now).num_milliseconds().max(0);
        (ms as u64).div_ceil(1000) as u32
    }

    /// Countdowns no longer than the notice itself get none: it would pop up at
    /// once.
    pub fn in_reminder_window(&self, now: DateTime<Local>) -> bool {
        self.total > REMINDER_SECS && self.seconds_left(now) <= REMINDER_SECS
    }

    pub fn due(&self, now: DateTime<Local>) -> Due {
        let late = now - self.at;
        if late < TimeDelta::zero() {
            Due::NotYet
        } else if late <= GRACE {
            Due::Now
        } else {
            Due::Missed
        }
    }
}

#[derive(Clone)]
pub enum Phase {
    Idle,
    Running(Countdown),
    Done(Action, Outcome),
}

/// How a countdown ended.
#[derive(Clone)]
pub enum Outcome {
    /// Windows was asked to do it.
    Sent,
    /// Started with `--dry-run`, so nothing was run.
    DryRun,
    Missed,
    /// What Windows answered.
    Failed(String),
}

pub fn hms(secs: u32) -> String {
    format!("{:02}:{:02}:{:02}", secs / 3600, secs / 60 % 60, secs % 60)
}

/// "+1h 5m 30s", leaving out the zero parts.
pub fn span(secs: u32, units: [&str; 3]) -> String {
    let values = [secs / 3600, secs / 60 % 60, secs % 60];
    let text: Vec<String> = values
        .iter()
        .zip(units)
        .filter(|(value, _)| **value > 0)
        .map(|(value, unit)| format!("{value}{unit}"))
        .collect();
    format!("+{}", text.join(" "))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn countdown_is_due_at_its_time_and_missed_after_the_grace_period() {
        let start = Local::now();
        let countdown = Countdown::new(Action::Sleep, 90, start);
        let after = |ms| start + TimeDelta::milliseconds(ms);

        assert_eq!(countdown.seconds_left(start), 90);
        assert_eq!(countdown.seconds_left(after(89_001)), 1);
        assert_eq!(countdown.seconds_left(after(90_000)), 0);
        assert!(matches!(countdown.due(after(89_999)), Due::NotYet));
        assert!(matches!(countdown.due(after(90_000)), Due::Now));
        assert!(matches!(countdown.due(after(210_000)), Due::Now));
        assert!(matches!(countdown.due(after(210_001)), Due::Missed));
    }

    #[test]
    fn reminder_starts_five_minutes_before_the_end_of_longer_countdowns() {
        let start = Local::now();
        let after = |secs| start + TimeDelta::seconds(secs);

        let long = Countdown::new(Action::Shutdown, 600, start);
        assert!(!long.in_reminder_window(after(299)));
        assert!(long.in_reminder_window(after(300)));

        let short = Countdown::new(Action::Shutdown, 300, start);
        assert!(!short.in_reminder_window(start));
    }

    #[test]
    fn battery_warnings_fire_once_until_the_charger_changes() {
        let battery = |percent, plugged_in| Battery {
            percent,
            plugged_in,
        };
        let [mut low, mut full]: [BackgroundTask; 2] =
            default_tasks().try_into().ok().unwrap();

        assert_eq!(full.observe(battery(90, false)), None);
        assert_eq!(full.observe(battery(84, true)), None);
        assert_eq!(full.observe(battery(85, true)), Some(TaskChange::Fired));
        assert_eq!(full.observe(battery(84, true)), None);
        assert_eq!(full.observe(battery(85, true)), None);
        assert_eq!(full.observe(battery(85, false)), Some(TaskChange::Rearmed));
        assert_eq!(full.observe(battery(85, true)), Some(TaskChange::Fired));

        assert_eq!(low.observe(battery(16, false)), None);
        assert_eq!(low.observe(battery(15, true)), None);
        assert_eq!(low.observe(battery(15, false)), Some(TaskChange::Fired));
        assert_eq!(low.observe(battery(14, false)), None);
        assert_eq!(low.observe(battery(14, true)), Some(TaskChange::Rearmed));
    }
}
