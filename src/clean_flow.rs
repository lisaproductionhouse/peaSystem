//! The steps behind the cleaner screen: scanning, closing Chrome, deleting.

use std::time::Duration;

use gpui::{AppContext as _, Context};

use crate::{
    app::PeaSystem,
    chrome::{self, Cleared},
    cleaner::{Stage, Status},
    system,
};

impl PeaSystem {
    /// Measures Chrome's folders off the UI thread, one profile at a time so
    /// that progress can be shown.
    pub fn scan_chrome(&mut self, cx: &mut Context<Self>) {
        if matches!(self.cleaner.status, Status::Scanning { .. }) {
            return;
        }
        let data = chrome::user_data_dir().filter(|data| data.join("Local State").is_file());
        let Some(data) = data else {
            self.cleaner.status = Status::Missing;
            cx.notify();
            return;
        };
        self.cleaner.status = Status::Scanning { done: 0, total: 0 };
        cx.notify();

        cx.spawn(async move |this, cx| {
            let root = data.clone();
            let profiles = cx
                .background_spawn(async move { chrome::profiles(&root) })
                .await;
            let total = profiles.len();
            let listed = profiles.clone();
            let shown = this.update(cx, |this, cx| {
                // The list can be used at once; sizes fill in after.
                this.cleaner.list(listed);
                this.refresh_pins();
                cx.notify();
            });
            if shown.is_err() {
                return;
            }
            for (done, profile) in profiles.into_iter().enumerate() {
                let shown = this.update(cx, |this, cx| {
                    this.cleaner.status = Status::Scanning { done, total };
                    cx.notify();
                });
                if shown.is_err() {
                    return;
                }
                let path = profile.path;
                let size = cx
                    .background_spawn(async move { chrome::measure_profile(&path) })
                    .await;
                this.update(cx, |this, cx| {
                    this.cleaner.measured(&profile.folder, size);
                    cx.notify();
                })
                .ok();
            }
            let (shared, ai) = cx
                .background_spawn(async move {
                    let shared = chrome::dirs_size(&data, chrome::SHARED_CACHE);
                    (shared, chrome::dirs_size(&data, chrome::AI_MODELS))
                })
                .await;
            this.update(cx, |this, cx| {
                this.cleaner.finish(shared, ai);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// The CLEAN button: ask first, and say so if Chrome is in the way.
    pub fn request_clean(&mut self, cx: &mut Context<Self>) {
        let cleaner = &mut self.cleaner;
        if cleaner.status != Status::Ready || cleaner.reclaimable() == 0 {
            return;
        }
        cleaner.chrome_running = system::chrome_running();
        cleaner.stage = if cleaner.chrome_running && !self.dry_run {
            Stage::ChromeOpen {
                background: !system::chrome_has_windows(),
                stuck: false,
            }
        } else {
            Stage::Confirming
        };
        cx.notify();
    }

    pub fn confirm_clean(&mut self, cx: &mut Context<Self>) {
        if self.dry_run {
            self.cleaner.stage = Stage::Finished {
                freed: self.cleaner.reclaimable(),
                left: 0,
                dry_run: true,
            };
            cx.notify();
        } else if system::chrome_running() {
            // Opened in the meantime.
            self.request_clean(cx);
        } else {
            self.delete_picked(cx);
        }
    }

    /// The person quits Chrome; cleaning starts once it has gone.
    pub fn wait_for_quit(&mut self, cx: &mut Context<Self>) {
        self.cleaner.stage = Stage::WaitingForQuit;
        self.cleaning = Some(cx.spawn(async move |this, cx| {
            while cx
                .background_spawn(async { system::chrome_running() })
                .await
            {
                cx.background_executor().timer(Duration::from_secs(1)).await;
            }
            this.update(cx, |this, cx| this.delete_picked(cx)).ok();
        }));
        cx.notify();
    }

    /// Closes Chrome as the script does: the windows first, so that tabs and
    /// data are saved, and only then whatever still runs in the background.
    pub fn close_chrome_and_clean(&mut self, cx: &mut Context<Self>) {
        self.cleaner.stage = Stage::Closing { seconds_left: 30 };
        self.cleaning = Some(cx.spawn(async move |this, cx| {
            let clock = cx.background_executor().clone();
            let mut closed_any = false;
            for _ in 0..20 {
                if !system::chrome_has_windows() {
                    break;
                }
                system::close_chrome_windows();
                closed_any = true;
                clock.timer(Duration::from_millis(700)).await;
            }
            if system::chrome_has_windows() {
                // Probably asking about a download or an unsaved page.
                this.update(cx, |this, cx| {
                    this.cleaner.stage = Stage::ChromeOpen {
                        background: false,
                        stuck: true,
                    };
                    cx.notify();
                })
                .ok();
                return;
            }
            // Chrome writes cookies to disk about every 30 seconds: after
            // closing windows, allow for that before forcing what is left.
            if closed_any {
                for seconds_left in (1..=30).rev() {
                    if !system::chrome_running() {
                        break;
                    }
                    let shown = this.update(cx, |this, cx| {
                        this.cleaner.stage = Stage::Closing { seconds_left };
                        cx.notify();
                    });
                    if shown.is_err() {
                        return;
                    }
                    clock.timer(Duration::from_secs(1)).await;
                }
            }
            system::end_chrome();
            clock.timer(Duration::from_secs(1)).await;
            this.update(cx, |this, cx| {
                if system::chrome_running() {
                    // Run as administrator, Chrome cannot be ended from here.
                    this.cleaner.stage = Stage::ChromeOpen {
                        background: true,
                        stuck: true,
                    };
                    cx.notify();
                } else {
                    this.delete_picked(cx);
                }
            })
            .ok();
        }));
        cx.notify();
    }

    fn delete_picked(&mut self, cx: &mut Context<Self>) {
        let Some(data) = chrome::user_data_dir() else {
            return;
        };
        let jobs = self.cleaner.jobs(&data);
        let total = jobs.len();
        self.cleaner.stage = Stage::Cleaning { done: 0, total };
        self.cleaning = Some(cx.spawn(async move |this, cx| {
            let mut sum = Cleared::default();
            for (done, (root, dirs)) in jobs.into_iter().enumerate() {
                let shown = this.update(cx, |this, cx| {
                    this.cleaner.stage = Stage::Cleaning { done, total };
                    cx.notify();
                });
                if shown.is_err() {
                    return;
                }
                let cleared = cx
                    .background_spawn(async move { chrome::clear_dirs(&root, &dirs) })
                    .await;
                sum.freed += cleared.freed;
                sum.left += cleared.left;
            }
            this.update(cx, |this, cx| {
                this.cleaner.stage = Stage::Finished {
                    freed: sum.freed,
                    left: sum.left,
                    dry_run: false,
                };
                // So that the list shows the new sizes.
                this.scan_chrome(cx);
                cx.notify();
            })
            .ok();
        }));
        cx.notify();
    }

    /// Backs out before anything is deleted, or puts the result away.
    pub fn reset_clean(&mut self, cx: &mut Context<Self>) {
        // Dropping the task stops a wait that is under way.
        self.cleaning = None;
        self.cleaner.stage = Stage::Picking;
        cx.notify();
    }
}
