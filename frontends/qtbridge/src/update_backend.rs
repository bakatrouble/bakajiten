//! Self-update backend (QML `UpdateBackend`): port of the C++
//! `UpdateChecker` + prompt/progress/install orchestration.
//! The checker paginates monorepo GitHub releases, selects the
//! highest stable `qt-v*` tag, and compares it against the
//! running version; downloads stream on a worker thread; the
//! installer plan (see `install`) decides the relaunch path.
//! Artifact kind is a build-time parameter
//! (`BAKAJITEN_UPDATE_ARTIFACT`, see build.rs): empty builds
//! (distro packages) never check, exactly like the C++ define.

mod check;
mod download;
mod install;

pub use check::{is_newer, matched_asset, release_version, select_release};
pub use install::unpack::{unpack_tar_gz, unpack_zip};

use qtbridge::qobject;

const RELEASES_URL: &str = "https://api.github.com/repos/bakatrouble/bakajiten/releases";
const PAGE_SIZE: usize = 100;

/// Build-time artifact kind (`appimage`, `win64`, …); empty =
/// updates disabled for this build.
pub fn artifact_kind() -> &'static str {
    env!("BAKAJITEN_UPDATE_ARTIFACT")
}

#[qobject]
pub mod backend {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};

    use qtbridge::QmlObject;

    use super::artifact_kind;
    use super::check::{fetch_best_release, is_newer, matched_asset, release_version};
    use super::download::{DownloadOutcome, Job, download_paths, spawn_download};
    use super::install;
    use crate::settings::Memorized;

    #[derive(Default)]
    pub struct UpdateBackend {
        state: String,
        version: String,
        notes: String,
        has_artifact: bool,
        message_title: String,
        message_text: String,
        progress_permille: i32,
        received_bytes: i64,
        total_bytes: i64,
        speed_bps: i64,
        eta_secs: i64,
        download_url: String,
        sums_url: String,
        asset_name: String,
        expected_size: u64,
        later_version: String,
        generation: u64,
        cancel: Arc<AtomicBool>,
        plan: Option<install::Plan>,
    }

    impl UpdateBackend {
        qproperty!("state", Member = state, Notify = state_changed);
        qproperty!("version", Member = version, Notify = version_changed);
        qproperty!("notes", Member = notes, Notify = notes_changed);
        qproperty!("hasArtifact", Member = has_artifact, Notify = has_artifact_changed);
        qproperty!("messageTitle", Member = message_title, Notify = message_title_changed);
        qproperty!("messageText", Member = message_text, Notify = message_text_changed);
        qproperty!("progressPermille", Member = progress_permille, Notify = progress_permille_changed);
        qproperty!("receivedBytes", Member = received_bytes, Notify = received_bytes_changed);
        qproperty!("totalBytes", Member = total_bytes, Notify = total_bytes_changed);
        qproperty!("speedBps", Member = speed_bps, Notify = speed_bps_changed);
        qproperty!("etaSecs", Member = eta_secs, Notify = eta_secs_changed);

        #[qsignal]
        fn state_changed(&mut self);
        #[qsignal]
        fn version_changed(&mut self);
        #[qsignal]
        fn notes_changed(&mut self);
        #[qsignal]
        fn has_artifact_changed(&mut self);
        #[qsignal]
        fn message_title_changed(&mut self);
        #[qsignal]
        fn message_text_changed(&mut self);
        #[qsignal]
        fn progress_permille_changed(&mut self);
        #[qsignal]
        fn received_bytes_changed(&mut self);
        #[qsignal]
        fn total_bytes_changed(&mut self);
        #[qsignal]
        fn speed_bps_changed(&mut self);
        #[qsignal]
        fn eta_secs_changed(&mut self);

        fn set_state(&mut self, state: &str) {
            self.state = state.to_string();
            self.state_changed();
        }

        fn fail(&mut self, title: &str, text: String) {
            self.message_title = title.to_string();
            self.message_text = text;
            self.message_title_changed();
            self.message_text_changed();
            self.set_state("failed");
        }

        pub(super) fn set_progress(&mut self, received: u64, total: u64, speed: i64, eta: i64) {
            self.received_bytes = received as i64;
            self.total_bytes = total as i64;
            self.progress_permille =
                (received.min(total) * 1000).checked_div(total).unwrap_or(0) as i32;
            self.speed_bps = speed;
            self.eta_secs = eta;
            self.received_bytes_changed();
            self.total_bytes_changed();
            self.progress_permille_changed();
            self.speed_bps_changed();
            self.eta_secs_changed();
        }

        /// Updates enabled for this build (artifact kind set).
        #[qslot]
        fn artifact_enabled(&self) -> bool {
            !artifact_kind().is_empty()
        }

        /// Running app version (crate version).
        #[qslot]
        fn current_version(&self) -> String {
            env!("CARGO_PKG_VERSION").to_string()
        }

        /// Manual checks also surface up-to-date/failure and
        /// re-arm the session "Later" dismissal.
        #[qslot]
        fn check(&mut self, manual: bool) {
            if artifact_kind().is_empty() {
                return;
            }
            if manual {
                self.later_version.clear();
            }
            self.generation += 1;
            let generation = self.generation;
            self.set_state("checking");
            let handle = self.get_thread_handle();
            std::thread::spawn(move || {
                let result = fetch_best_release();
                handle.invoke_mut(move |backend: &mut UpdateBackend| {
                    if backend.generation != generation {
                        return;
                    }
                    backend.apply_check_result(result, manual);
                });
            });
        }

        fn apply_check_result(
            &mut self,
            result: Result<Option<serde_json::Value>, String>,
            manual: bool,
        ) {
            let release = match result {
                Err(e) => {
                    if manual {
                        self.fail("Update check failed", e);
                    } else {
                        self.set_state("idle");
                    }
                    return;
                }
                Ok(None) => {
                    if manual {
                        self.fail(
                            "Update check failed",
                            String::from("No Qt release found"),
                        );
                    } else {
                        self.set_state("idle");
                    }
                    return;
                }
                Ok(Some(release)) => release,
            };
            let tag = release
                .get("tag_name")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let current = env!("CARGO_PKG_VERSION");
            if !is_newer(current, &tag) {
                if manual {
                    self.message_title = String::from("No updates");
                    self.message_text =
                        format!("bakajiten {current} is the latest version.");
                    self.message_title_changed();
                    self.message_text_changed();
                    self.set_state("upToDate");
                } else {
                    self.set_state("idle");
                }
                return;
            }
            let version = release_version(&tag).unwrap_or("").to_string();
            // "Do not notify about this version" survives restarts
            // and applies even to manual checks; "Later" only
            // dismisses for the session (re-armed by manual check).
            if Memorized::load().skipped_update_version == version
                || self.later_version == version
            {
                self.set_state("idle");
                return;
            }
            self.version = version;
            self.notes = release
                .get("body")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            self.version_changed();
            self.notes_changed();
            let assets = release
                .get("assets")
                .and_then(|v| v.as_array())
                .cloned()
                .unwrap_or_default();
            let names: Vec<String> = assets
                .iter()
                .filter_map(|a| a.get("name").and_then(|v| v.as_str()).map(String::from))
                .collect();
            match matched_asset(&names, artifact_kind()) {
                Some(name) => {
                    let asset = assets
                        .iter()
                        .find(|a| a.get("name").and_then(|v| v.as_str()) == Some(name.as_str()));
                    self.download_url = asset
                        .and_then(|a| a.get("browser_download_url"))
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string();
                    self.expected_size = asset
                        .and_then(|a| a.get("size"))
                        .and_then(|v| v.as_u64())
                        .unwrap_or(0);
                    self.sums_url = assets
                        .iter()
                        .find(|a| a.get("name").and_then(|v| v.as_str()) == Some("SHA256SUMS"))
                        .and_then(|a| a.get("browser_download_url"))
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string();
                    self.asset_name = name;
                    self.has_artifact = true;
                    self.has_artifact_changed();
                    self.set_state("update");
                }
                None => {
                    self.has_artifact = false;
                    self.has_artifact_changed();
                    self.set_state("notice");
                }
            }
        }

        /// Prompt accepted: honor the skip checkbox, then download.
        #[qslot]
        fn prompt_download(&mut self, skip: bool) {
            self.apply_skip(skip);
            self.start_download();
        }

        /// Prompt dismissed (Later/Close): skip persists, else
        /// the version is dismissed for this session only.
        #[qslot]
        fn prompt_later(&mut self, skip: bool) {
            self.apply_skip(skip);
            if !skip {
                self.later_version = self.version.clone();
            }
            self.set_state("idle");
        }

        fn apply_skip(&self, skip: bool) {
            if skip {
                Memorized::save_skipped_update_version(&self.version);
            }
        }

        /// Info/confirm dialogs dismissed without action.
        #[qslot]
        fn dismiss(&mut self) {
            self.set_state("idle");
        }

        #[qslot]
        fn cancel_download(&mut self) {
            self.cancel.store(true, Ordering::Relaxed);
        }

        fn start_download(&mut self) {
            if self.download_url.is_empty() {
                return;
            }
            let Ok((final_path, part_path)) = download_paths(&self.asset_name) else {
                self.fail("Download failed", String::from("Cannot choose a download directory"));
                return;
            };
            self.cancel.store(false, Ordering::Relaxed);
            self.set_progress(0, self.expected_size, 0, -1);
            self.set_state("downloading");
            spawn_download(
                self.get_thread_handle(),
                Job {
                    url: self.download_url.clone(),
                    sums_url: self.sums_url.clone(),
                    asset_name: self.asset_name.clone(),
                    part: part_path,
                    dest: final_path,
                    expected: self.expected_size,
                },
                self.cancel.clone(),
            );
        }

        pub(super) fn apply_download_outcome(&mut self, outcome: DownloadOutcome) {
            match outcome {
                DownloadOutcome::Cancelled => self.set_state("idle"),
                DownloadOutcome::Failed(title, text) => self.fail(title, text),
                DownloadOutcome::Ready(plan) => {
                    self.message_title = String::from("Update downloaded");
                    self.message_text = if plan.replaces_running {
                        String::from("The update is installed. Restart now to switch to it?")
                    } else {
                        format!(
                            "The update is ready ({}). Restart now to switch to it?",
                            plan.installed_path
                        )
                    };
                    self.message_title_changed();
                    self.message_text_changed();
                    self.plan = Some(plan);
                    self.set_state("ready");
                }
            }
        }

        /// Launch the planned install (detached), then the caller
        /// quits the app. Returns false (and shows failure) when
        /// the launch itself fails.
        #[qslot]
        fn restart_now(&mut self) -> bool {
            let Some(plan) = self.plan.take() else {
                return false;
            };
            match std::process::Command::new(&plan.program)
                .args(&plan.args)
                .spawn()
            {
                Ok(_) => true,
                Err(e) => {
                    self.fail(
                        "Update failed",
                        format!("Cannot start {}: {e}", plan.program),
                    );
                    false
                }
            }
        }

        /// Debug hook (C++ parity): exercise the swap path with a
        /// copy of the running binary instead of a real asset.
        #[qslot]
        fn test_replace(&mut self) {
            match install::plan_self_swap() {
                Ok(plan) => {
                    self.message_title = String::from("Test update replacement");
                    self.message_text = format!(
                        "Replace {} with a copy of the running binary and restart? \
                         (Windows swap log: %TEMP%\\bakajiten-update.log)",
                        plan.installed_path
                    );
                    self.message_title_changed();
                    self.message_text_changed();
                    self.plan = Some(plan);
                    self.set_state("ready");
                }
                Err(e) => self.fail("Update test failed", e),
            }
        }
    }
}
