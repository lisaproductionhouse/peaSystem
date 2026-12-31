//! What the cleaner screen shows, and which parts of it are picked.

use std::{
    cmp::Reverse,
    path::{Path, PathBuf},
};

use crate::chrome::{
    AI_MODELS, PROFILE_CACHE, Profile, ProfileSize, SHARED_CACHE, WEB_APP_CACHE, name_order,
};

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

/// Where things stand between the CLEAN button and the result.
#[derive(Clone, Copy, Default, PartialEq)]
pub enum Stage {
    #[default]
    Picking,
    Confirming,
    /// Chrome has to go first. `background`: it has no window left. `stuck`:
    /// closing it did not work.
    ChromeOpen {
        background: bool,
        stuck: bool,
    },
    WaitingForQuit,
    Closing {
        seconds_left: u32,
    },
    Cleaning {
        done: usize,
        total: usize,
    },
    Finished {
        freed: u64,
        left: u64,
        dry_run: bool,
    },
}

impl Stage {
    /// Work is under way, so the app must not go away with its window.
    pub fn busy(self) -> bool {
        matches!(
            self,
            Self::WaitingForQuit | Self::Closing { .. } | Self::Cleaning { .. }
        )
    }
}

pub struct Row {
    pub profile: Profile,
    pub size: ProfileSize,
    /// False while `size` is still to be found.
    pub measured: bool,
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
    pub stage: Stage,
    /// Profile folders kept at the top of the list and offered in the tray.
    pub pinned: Vec<String>,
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
            stage: Stage::Picking,
            pinned: Vec::new(),
        }
    }
}

impl Cleaner {
    /// Lists the profiles a scan has found, before measuring them. What is
    /// already known of a profile stays.
    pub fn list(&mut self, profiles: Vec<Profile>) {
        let mut old = std::mem::take(&mut self.rows);
        self.rows = profiles
            .into_iter()
            .map(|profile| {
                let known = old
                    .iter()
                    .position(|row| row.profile.folder == profile.folder);
                match known.map(|i| old.swap_remove(i)) {
                    Some(row) => Row { profile, ..row },
                    None => Row {
                        profile,
                        size: ProfileSize::default(),
                        measured: false,
                        picked: true,
                    },
                }
            })
            .collect();
        self.sort();
    }

    pub fn measured(&mut self, folder: &str, size: ProfileSize) {
        if let Some(row) = self
            .rows
            .iter_mut()
            .find(|row| row.profile.folder == folder)
        {
            row.size = size;
            row.measured = true;
        }
    }

    /// Ends a scan: only now is the list put in order of size.
    pub fn finish(&mut self, shared: u64, ai: u64) {
        self.shared = shared;
        self.ai = ai;
        self.status = Status::Ready;
        self.sort();
    }

    /// Pinned profiles first, each group biggest first, then by name.
    fn sort(&mut self) {
        let pinned = &self.pinned;
        self.rows.sort_by_cached_key(|row| {
            let loose = !pinned.contains(&row.profile.folder);
            (
                loose,
                Reverse(row.size.total),
                name_order(&row.profile.name),
            )
        });
    }

    pub fn is_pinned(&self, folder: &str) -> bool {
        self.pinned.iter().any(|pinned| pinned == folder)
    }

    pub fn toggle_pin(&mut self, folder: &str) {
        if self.is_pinned(folder) {
            self.pinned.retain(|pinned| pinned != folder);
        } else {
            self.pinned.push(folder.to_string());
        }
        self.sort();
    }

    pub fn pick_all(&mut self, picked: bool) {
        for row in &mut self.rows {
            row.picked = picked;
        }
        self.pick_shared = picked;
    }

    /// Picks the profiles whose total size is over `bytes`.
    pub fn pick_larger_than(&mut self, bytes: u64) {
        // Until then some sizes are unknown.
        if self.status != Status::Ready {
            return;
        }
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

    /// The folders to empty for what is picked: each a root and the listed
    /// folders in it.
    pub fn jobs(&self, user_data: &Path) -> Vec<(PathBuf, Vec<&'static str>)> {
        let mut dirs = PROFILE_CACHE.to_vec();
        if self.pick_web_apps {
            dirs.extend_from_slice(WEB_APP_CACHE);
        }
        let mut jobs: Vec<_> = self
            .picked()
            .map(|row| (row.profile.path.clone(), dirs.clone()))
            .collect();
        if self.pick_shared {
            jobs.push((user_data.to_path_buf(), SHARED_CACHE.to_vec()));
        }
        if self.pick_ai {
            jobs.push((user_data.to_path_buf(), AI_MODELS.to_vec()));
        }
        jobs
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
        let show = |cleaner: &mut Cleaner, found: Vec<(Profile, ProfileSize)>| {
            cleaner.list(found.iter().map(|(profile, _)| profile.clone()).collect());
            for (profile, size) in found {
                cleaner.measured(&profile.folder, size);
            }
            cleaner.finish(4, 8);
        };
        let mut cleaner = Cleaner::default();
        show(
            &mut cleaner,
            vec![scan("small", 10, 1, 2), scan("big", 100, 20, 30)],
        );
        assert_eq!(cleaner.rows[0].profile.folder, "big");
        assert_eq!(cleaner.reclaimable(), 1 + 20 + 4);

        cleaner.pick_larger_than(50);
        assert!(cleaner.picks_larger_than(50));
        cleaner.pick_web_apps = true;
        cleaner.pick_ai = true;
        assert_eq!(cleaner.reclaimable(), 20 + 4 + 30 + 8);

        // One job per picked profile, then the shared folders and the models.
        let jobs = cleaner.jobs(Path::new("data"));
        assert_eq!(jobs.len(), 3);
        assert_eq!(jobs[0].0, Path::new("big"));
        assert_eq!(jobs[0].1.len(), PROFILE_CACHE.len() + WEB_APP_CACHE.len());
        assert_eq!(jobs[2].1, AI_MODELS);

        // A rescan keeps what was unticked.
        show(
            &mut cleaner,
            vec![scan("small", 10, 1, 2), scan("big", 100, 20, 30)],
        );
        assert!(!cleaner.rows[1].picked);

        cleaner.toggle_pin("small");
        assert_eq!(cleaner.rows[0].profile.folder, "small");
        cleaner.toggle_pin("small");
        assert_eq!(cleaner.rows[0].profile.folder, "big");

        assert_eq!(format_size(0, false), "0 MB");
        assert_eq!(format_size(1, false), "1 KB");
        assert_eq!(format_size(5 * 1024 * 1024, false), "5 MB");
        assert_eq!(format_size(1536 * 1024 * 1024, true), "1,50 GB");
    }
}
