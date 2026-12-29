//! UI state and mock data. Nothing here touches the real system.
use std::time::{Duration, Instant};

use chrono::{DateTime, Local, TimeDelta};

#[derive(Clone, Copy, PartialEq)]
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

    /// (label, icon path)
    pub fn meta(self) -> (&'static str, &'static str) {
        match self {
            Self::Shutdown => ("Shutdown", "icons/power.svg"),
            Self::Restart => ("Restart", "icons/restart.svg"),
            Self::Sleep => ("Sleep", "icons/moon.svg"),
            Self::Lock => ("Lock", "icons/lock.svg"),
            Self::Hibernate => ("Hibernate", "icons/laptop.svg"),
            Self::SignOut => ("Sign Out", "icons/logout.svg"),
            Self::DisplayOff => ("Display Off", "icons/display-off.svg"),
            Self::MuteAudio => ("Mute Audio", "icons/mute.svg"),
        }
    }
}

pub const PRESETS: [(&str, u32); 6] = [
    ("5 min", 300),
    ("10 min", 600),
    ("30 min", 1800),
    ("1 hr", 3600),
    ("2 hrs", 7200),
    ("8 hrs", 28800),
];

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

#[derive(Clone, Copy)]
pub struct BackgroundTask {
    pub id: usize,
    pub name: &'static str,
    pub detail: &'static str,
    pub status: &'static str,
    pub icon: &'static str,
    pub critical: bool,
}

pub fn sample_tasks() -> Vec<BackgroundTask> {
    let full = BackgroundTask {
        id: 1,
        name: "Smart Trigger: Battery Full",
        detail: "— notify me",
        status: "READY · NOTIFY ME",
        icon: "icons/battery-full.svg",
        critical: false,
    };
    let low = BackgroundTask {
        id: 0,
        name: "Smart Trigger: Battery Critical",
        icon: "icons/battery-low.svg",
        critical: true,
        ..full
    };
    vec![low, full]
}

#[derive(Clone, Copy)]
pub enum Phase {
    Idle,
    Running {
        ends: Instant,
        at: DateTime<Local>,
        action: Action,
        total: u32,
    },
    /// The mock countdown reached zero. Nothing is executed.
    Done(Action),
}

impl Phase {
    pub fn start(action: Action, total: u32) -> Self {
        Self::Running {
            ends: Instant::now() + Duration::from_secs(total.into()),
            at: clock_after(total),
            action,
            total,
        }
    }
}

pub fn clock_after(secs: u32) -> DateTime<Local> {
    Local::now() + TimeDelta::seconds(secs.into())
}

pub fn hms(secs: u32) -> String {
    format!("{:02}:{:02}:{:02}", secs / 3600, secs / 60 % 60, secs % 60)
}

/// "+1h 5m 30s", leaving out the zero parts.
pub fn span(secs: u32) -> String {
    let parts = [(secs / 3600, "h"), (secs / 60 % 60, "m"), (secs % 60, "s")];
    let text: Vec<String> = parts
        .iter()
        .filter(|(value, _)| *value > 0)
        .map(|(value, unit)| format!("{value}{unit}"))
        .collect();
    format!("+{}", text.join(" "))
}
