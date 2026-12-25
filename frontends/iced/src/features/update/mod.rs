//! Application updates: the check (manual from the Help menu, silently on
//! launch and every hour) and the self update: download the build for this
//! platform with progress, replace the running executable, restart.
//!
//! A silent check that finds a newer version only announces it (the app
//! shows a toast, see `update_toast`); a manual one opens the dialog. A
//! release without a build for the platform is reported as a notice.

pub mod toast;

use appcore::settings::Memorized;
use appcore::update_check::{Found, latest_newer};
use iced::widget::{column, row, text};
use iced::{Element, Task};
use std::path::PathBuf;
use std::time::Duration;

/// How often the silent check runs.
pub const CHECK_EVERY: Duration = Duration::from_secs(60 * 60);

#[derive(Clone, Debug)]
pub enum Msg {
    Check { manual: bool },
    Checked { manual: bool, result: Result<Option<Found>, String> },
    Later,
    Skip,
    /// Toggles "ignore this version" of the announced update.
    ToggleIgnore,
    /// Download and install the newer release.
    Install,
    /// Bytes received and expected.
    Progress(u64, u64),
    Installed(Result<PathBuf, String>),
    /// Nothing: the dialog of a running install cannot be closed.
    Noop,
}

#[derive(Clone, Debug, Default)]
pub enum Status {
    #[default]
    Idle,
    Checking,
    Newer(Found),
    /// The new build is downloading (percent) and being installed.
    Installing(Found, f32),
    Message(String, String),
}

#[derive(Default)]
pub struct Update {
    pub status: Status,
    later: String,
    /// The newer release found by a silent check, for the toast.
    pub announced: Option<Found>,
    /// Whether the toast of `announced` has still to be shown or refreshed.
    pub announce: bool,
    /// "Ignore this version" for `announced`.
    pub ignore: bool,
    /// A manual check found nothing newer: the app shows a toast.
    pub up_to_date: bool,
}

pub fn current() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

impl Update {
    /// True when the status needs the dialog shown.
    pub fn visible(&self) -> bool {
        !matches!(self.status, Status::Idle | Status::Checking)
    }

    pub fn installing(&self) -> bool {
        matches!(self.status, Status::Installing(..))
    }

    pub fn update(&mut self, msg: Msg) -> Task<Msg> {
        match msg {
            Msg::Check { manual } => {
                // A silent check leaves a dialog or a running install alone.
                if !manual && (self.visible() || self.installing()) {
                    return Task::none();
                }
                if manual {
                    self.later.clear();
                }
                self.status = Status::Checking;
                Task::perform(
                    async {
                        tokio::task::spawn_blocking(|| latest_newer(current()))
                            .await
                            .unwrap_or_else(|e| Err(e.to_string()))
                    },
                    move |result| Msg::Checked { manual, result },
                )
            }
            Msg::Checked { manual, result } => {
                self.status = Status::Idle;
                match result {
                    Err(e) if manual => self.status = Status::Message("Update check failed".into(), e),
                    Err(_) => {}
                    Ok(None) if manual => self.up_to_date = true,
                    Ok(None) => {}
                    Ok(Some(found)) => {
                        let skipped = Memorized::load().skipped_update_version == found.version;
                        if manual && !skipped {
                            self.status = Status::Newer(found);
                        } else if !manual && !skipped {
                            self.ignore = false;
                            self.announced = Some(found);
                            self.announce = true;
                        }
                    }
                }
                Task::none()
            }
            Msg::Later => {
                if let Status::Newer(f) = &self.status {
                    self.later = f.version.clone();
                }
                self.status = Status::Idle;
                Task::none()
            }
            Msg::Skip => {
                if let Status::Newer(f) = &self.status {
                    Memorized::save_skipped_update_version(&f.version);
                }
                self.status = Status::Idle;
                Task::none()
            }
            Msg::ToggleIgnore => {
                if let Some(f) = &self.announced {
                    self.ignore = !self.ignore;
                    Memorized::save_skipped_update_version(if self.ignore { &f.version } else { "" });
                    self.announce = true;
                }
                Task::none()
            }
            Msg::Install => {
                let found = match &self.status {
                    Status::Newer(f) => Some(f.clone()),
                    _ => self.announced.clone(),
                };
                let Some(found) = found else { return Task::none() };
                let Some(asset) = found.asset.clone() else { return Task::none() };
                self.announced = None;
                self.status = Status::Installing(found, 0.0);
                Task::stream(install(asset))
            }
            Msg::Progress(got, total) => {
                if let Status::Installing(_, percent) = &mut self.status
                    && total > 0
                {
                    *percent = (got as f32 / total as f32 * 100.0).min(100.0);
                }
                Task::none()
            }
            Msg::Installed(Ok(exe)) => match appcore::self_update::restart(&exe) {
                Ok(()) => iced::exit(),
                Err(e) => {
                    self.status = Status::Message("Update failed".into(), e);
                    Task::none()
                }
            },
            Msg::Installed(Err(e)) => {
                self.status = Status::Message("Update failed".into(), e);
                Task::none()
            }
            Msg::Noop => Task::none(),
        }
    }
}

/// The messages of an install: progress while the file downloads, then the
/// result (the executable to start again).
fn install(asset: appcore::self_update::Asset) -> impl iced::futures::Stream<Item = Msg> {
    use iced::futures::SinkExt;
    iced::stream::channel(32, move |mut out: iced::futures::channel::mpsc::Sender<Msg>| async move {
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        tokio::task::spawn_blocking(move || {
            let dir = appcore::store::data_dir().join("update");
            let mut last = u64::MAX;
            let file = appcore::self_update::download(&asset, &dir, |got, total| {
                // One message per percent.
                let step = if total > 0 { got * 100 / total } else { 0 };
                if step != last {
                    last = step;
                    let _ = tx.send(Msg::Progress(got, total));
                }
            });
            let _ = tx.send(Msg::Installed(file.and_then(|f| appcore::self_update::install(&f))));
        });
        while let Some(msg) = rx.recv().await {
            let _ = out.send(msg).await;
        }
    })
}

/// Dialog title for the current status.
pub fn title(u: &Update) -> &'static str {
    match &u.status {
        Status::Newer(_) => "Update available",
        Status::Installing(..) => "Updating bakajiten",
        Status::Message(t, _) if t == "Update failed" => "Update failed",
        _ => "Update check failed",
    }
}

pub fn view(u: &Update) -> Element<'_, crate::app::Msg> {
    use crate::app::Msg as App;
    use crate::ui::button::{self, button};
    use self::{Msg as U, Status, current};
    match &u.status {
        Status::Newer(f) => {
            let intro = if f.asset.is_some() {
                format!("bakajiten {} is available (you have {}).", f.version, current())
            } else {
                format!("bakajiten {} is available (you have {}), but it has no build for this platform yet.", f.version, current())
            };
            let mut actions = row![
                button("Do not notify about this version")
                    .variant(button::Variant::Ghost)
                    .on_press(App::Update(U::Skip)),
                iced::widget::space::horizontal(),
                button("Later").variant(button::Variant::Secondary).on_press(App::Update(U::Later)),
            ]
            .spacing(8);
            if f.asset.is_some() {
                actions = actions.push(button("Update now").on_press(App::Update(U::Install)));
            }
            column![
                text(intro),
                crate::ui::scroll_area::scroll_area(text(f.notes.as_str()).size(12)).height(200),
                actions,
            ]
            .spacing(10)
            .into()
        }
        Status::Installing(f, percent) => column![
            crate::ui::progress::progress_with_label(format!("Downloading bakajiten {}", f.version), *percent),
            text("bakajiten restarts when the download is done.").size(12),
        ]
        .spacing(10)
        .into(),
        Status::Message(_, t) => text(t.as_str()).into(),
        _ => text("").into(),
    }
}
