//! What the cleaner screen shows, and which parts of it are picked.

use crate::chrome::{Profile, ProfileSize};

#[derive(Clone, Copy, Default, PartialEq)]
pub enum Status {
    #[default]
    Idle,
    Scanning {
        done: usize,
        total: usize,
    },
    Ready,
    /// There is no Chrome data on this PC.
    Missing,
}

pub struct Row {
    pub profile: Profile,
    pub size: ProfileSize,
    pub picked: bool,
}

pub struct Cleaner {
    pub status: Status,
    pub rows: Vec<Row>,
    /// Bytes of shared cache and of AI models.
    pub shared: u64,
    pub ai: u64,
    pub pick_shared: bool,
    /// Off unless asked for, on every run.
    pub pick_web_apps: bool,
    pub pick_ai: bool,
    pub chrome_running: bool,
}

impl Default for Cleaner {
    fn default() -> Self {
        Self {
            status: Status::Idle,
            rows: Vec::new(),
            shared: 0,
            ai: 0,
            pick_shared: true,
            pick_web_apps: false,
            pick_ai: false,
            chrome_running: false,
        }
    }
}

impl Cleaner {
    /// Takes in a finished scan, biggest first, keeping what was unticked.
    pub fn show(&mut self, scan: Vec<(Profile, ProfileSize)>, shared: u64, ai: u64) {
        let unticked: Vec<&str> = self
            .rows
            .iter()
            .filter(|row| !row.picked)
            .map(|row| row.profile.folder.as_str())
            .collect();
        let mut rows: Vec<Row> = scan
            .into_iter()
            .map(|(profile, size)| Row {
                picked: !unticked.contains(&profile.folder.as_str()),
                profile,
                size,
            })
            .collect();
        rows.sort_by_key(|row| std::cmp::Reverse(row.size.total));
        self.rows = rows;
        self.shared = shared;
        self.ai = ai;
        self.status = Status::Ready;
    }

    pub fn pick_all(&mut self, picked: bool) {
        for row in &mut self.rows {
            row.picked = picked;
        }
        self.pick_shared = picked;
    }

    /// Picks the profiles whose total size is over `bytes`.
    pub fn pick_larger_than(&mut self, bytes: u64) {
        for row in &mut self.rows {
            row.picked = row.size.total > bytes;
        }
    }

    /// Whether the picked profiles are exactly those over `bytes`.
    pub fn picks_larger_than(&self, bytes: u64) -> bool {
        self.rows
            .iter()
            .all(|row| row.picked == (row.size.total > bytes))
    }

    pub fn picked(&self) -> impl Iterator<Item = &Row> {
        self.rows.iter().filter(|row| row.picked)
    }

    /// Web app data of the picked profiles.
    pub fn web_app_bytes(&self) -> u64 {
        self.picked().map(|row| row.size.web_apps).sum()
    }

    /// What cleaning what is picked would free.
    pub fn reclaimable(&self) -> u64 {
        let mut bytes: u64 = self.picked().map(|row| row.size.cache).sum();
        if self.pick_shared {
            bytes += self.shared;
        }
        if self.pick_web_apps {
            bytes += self.web_app_bytes();
        }
        if self.pick_ai {
            bytes += self.ai;
        }
        bytes
    }
}

/// GB with two decimals, whole MB, or KB rounded up.
pub fn format_size(bytes: u64, decimal_comma: bool) -> String {
    const KB: u64 = 1024;
    const MB: u64 = KB * 1024;
    const GB: u64 = MB * 1024;
    if bytes >= GB {
        let text = format!("{:.2} GB", bytes as f64 / GB as f64);
        if decimal_comma {
            text.replace('.', ",")
        } else {
            text
        }
    } else if bytes >= MB {
        format!("{:.0} MB", bytes as f64 / MB as f64)
    } else if bytes > 0 {
        format!("{} KB", bytes.div_ceil(KB))
    } else {
        "0 MB".to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picking_by_size_and_totals() {
        let scan = |folder: &str, total, cache, web_apps| {
            let profile = Profile {
                folder: folder.into(),
                name: folder.into(),
                account: String::new(),
                path: folder.into(),
            };
            let size = ProfileSize {
                total,
                cache,
                web_apps,
            };
            (profile, size)
        };
        let mut cleaner = Cleaner::default();
        cleaner.show(
            vec![scan("small", 10, 1, 2), scan("big", 100, 20, 30)],
            4,
            8,
        );
        assert_eq!(cleaner.rows[0].profile.folder, "big");
        assert_eq!(cleaner.reclaimable(), 1 + 20 + 4);

        cleaner.pick_larger_than(50);
        assert!(cleaner.picks_larger_than(50));
        cleaner.pick_web_apps = true;
        cleaner.pick_ai = true;
        assert_eq!(cleaner.reclaimable(), 20 + 4 + 30 + 8);

        // A rescan keeps what was unticked.
        cleaner.show(
            vec![scan("small", 10, 1, 2), scan("big", 100, 20, 30)],
            4,
            8,
        );
        assert!(!cleaner.rows[1].picked);

        assert_eq!(format_size(0, false), "0 MB");
        assert_eq!(format_size(1, false), "1 KB");
        assert_eq!(format_size(5 * 1024 * 1024, false), "5 MB");
        assert_eq!(format_size(1536 * 1024 * 1024, true), "1,50 GB");
    }
}
