//! Dictionaries manager: per-file status, remote manifest check,
//! downloads (data files and the handwriting pack), remove, and the
//! store reload that follows. Logic from `appcore`; blocking work
//! runs on tokio's blocking pool.

use std::collections::{HashMap, HashSet};

use appcore::data_fetch::{Expected, fetch_and_save_with, manifest_url, model_root};
use appcore::data_status::file_state;
use appcore::model_fetch::{HANDWRITING_TAG, ensure_pack, is_cached};
use appcore::net::{fetch_text, parse_manifest};
use appcore::store::{OPTIONAL_FILES, REQUIRED_FILES, data_file, display_name, load_missing, store};
use super::Status;
use iced::Task;

pub const HANDWRITING: &str = "handwriting";

#[derive(Clone, Debug)]
pub struct Row {
    pub file: String,
    pub label: String,
    pub present: bool,
    pub optional: bool,
    pub version: String,
    pub update: String,
}

#[derive(Clone, Debug)]
pub enum Msg {
    Check,
    Checked(Result<String, String>),
    Download(String),
    DownloadRequired,
    UpdateAll,
    Done(String, Result<(), String>),
    /// Percent of a running download.
    Progress(String, f32),
    Remove(String),
    ClearCached,
    OpenDir,
    Reloaded,
}

#[derive(Default)]
pub struct Manager {
    pub rows: Vec<Row>,
    pub status: Status,
    /// Percent of the running downloads, by file.
    pub progress: HashMap<String, f32>,
    pub busy: HashSet<String>,
    /// A manifest check is in flight.
    pub checking: bool,
    sizes: HashMap<String, u64>,
    sums: HashMap<String, String>,
    remote: HashMap<String, String>,
}

fn blocking<T: Send + 'static>(
    work: impl FnOnce() -> T + Send + 'static,
    on: impl Fn(T) -> Msg + Send + 'static,
    fallback: impl Fn(String) -> T + Send + 'static,
) -> Task<Msg> {
    Task::perform(
        async move { tokio::task::spawn_blocking(work).await.unwrap_or_else(|e| fallback(e.to_string())) },
        on,
    )
}

impl Manager {
    pub fn new() -> Self {
        let mut m = Self::default();
        m.refresh();
        m
    }

    /// Whether a required data file is not installed.
    pub fn missing_required(&self) -> bool {
        self.rows.iter().any(|r| !r.present && REQUIRED_FILES.contains(&r.file.as_str()))
    }

    /// Whether the listed file (or the handwriting pack) is installed.
    pub fn present(&self, file: &str) -> bool {
        self.rows.iter().any(|r| r.file == file && r.present)
    }

    /// Download size the manifest promised, 0 when unknown.
    pub fn download_size(&self, file: &str) -> u64 {
        self.sizes.get(file).copied().unwrap_or(0)
    }

    pub fn refresh(&mut self) {
        let mut rows = Vec::new();
        for file in REQUIRED_FILES.iter().chain(OPTIONAL_FILES.iter()) {
            let (present, version, _) = file_state(file);
            let update = self
                .remote
                .get(*file)
                .filter(|w| present && !w.is_empty() && !version.contains(w.as_str()))
                .cloned()
                .unwrap_or_default();
            rows.push(Row {
                file: file.to_string(),
                label: display_name(file).to_string(),
                present,
                optional: OPTIONAL_FILES.contains(file),
                version,
                update,
            });
            if *file == "kanji.bin" {
                rows.push(Row {
                    file: HANDWRITING.into(),
                    label: "Handwriting model".into(),
                    present: is_cached(HANDWRITING_TAG, &model_root()),
                    optional: false,
                    version: String::new(),
                    update: String::new(),
                });
            }
        }
        self.rows = rows;
        let missing = self.rows.iter().filter(|r| !r.present && !r.optional).count();
        if self.busy.is_empty() {
            self.status = if missing == 0 { Status::Ready } else { Status::Missing(missing) };
        }
    }

    pub fn update(&mut self, msg: Msg) -> Task<Msg> {
        match msg {
            Msg::Check => {
                if self.checking {
                    return Task::none();
                }
                self.checking = true;
                self.status = Status::Checking;
                blocking(|| fetch_text(&manifest_url()), Msg::Checked, Err)
            }
            Msg::Checked(result) => {
                self.checking = false;
                self.checked(result)
            }
            Msg::Download(file) => self.start(vec![file]),
            Msg::DownloadRequired => {
                let files = self.rows.iter().filter(|r| !r.present && !r.optional).map(|r| r.file.clone());
                self.start(files.collect())
            }
            Msg::UpdateAll => {
                let files = self.rows.iter().filter(|r| !r.update.is_empty()).map(|r| r.file.clone());
                self.start(files.collect())
            }
            Msg::Progress(file, percent) => {
                self.progress.insert(file, percent);
                Task::none()
            }
            Msg::Done(file, result) => {
                self.busy.remove(&file);
                self.progress.remove(&file);
                self.status = match &result {
                    Ok(()) => Status::Downloaded(file.clone()),
                    Err(e) => Status::DownloadFailed(e.clone()),
                };
                self.refresh_info_keep(result.is_ok());
                if result.is_ok() { reload(file) } else { Task::none() }
            }
            Msg::Remove(file) => {
                if file == HANDWRITING {
                    let _ = std::fs::remove_dir_all(model_root());
                } else {
                    let _ = std::fs::remove_file(data_file(&file));
                }
                self.refresh();
                self.status = Status::Removed(file);
                Task::none()
            }
            Msg::ClearCached => {
                for f in REQUIRED_FILES.iter().chain(OPTIONAL_FILES.iter()) {
                    let _ = std::fs::remove_file(data_file(f));
                }
                let _ = std::fs::remove_dir_all(model_root());
                self.refresh();
                self.status = Status::Cleared;
                Task::none()
            }
            Msg::OpenDir => {
                let dir = appcore::store::data_dir();
                let opener = if cfg!(target_os = "macos") {
                    "open"
                } else if cfg!(windows) {
                    "explorer"
                } else {
                    "xdg-open"
                };
                if let Err(e) = std::process::Command::new(opener).arg(dir).spawn() {
                    self.status = Status::OpenFailed(e.to_string());
                }
                Task::none()
            }
            Msg::Reloaded => {
                self.refresh();
                Task::none()
            }
        }
    }

    fn refresh_info_keep(&mut self, _ok: bool) {
        let status = std::mem::take(&mut self.status);
        self.refresh();
        self.status = status;
    }

    fn checked(&mut self, result: Result<String, String>) -> Task<Msg> {
        let remote = match result.and_then(|t| parse_manifest(&t).filter(|r| !r.is_empty()).ok_or("bad manifest".into())) {
            Ok(r) => r,
            Err(e) => {
                self.status = Status::CheckFailed(e);
                return Task::none();
            }
        };
        for (file, entry) in &remote {
            entry.record(file, &mut self.sizes, &mut self.sums);
            if !entry.version.is_empty() {
                self.remote.insert(file.clone(), entry.version.clone());
            }
        }
        self.refresh();
        let stale = self.rows.iter().filter(|r| !r.update.is_empty()).count();
        // Missing files come first: nothing is "up to date" without them.
        let missing = self.rows.iter().filter(|r| !r.present && !r.optional).count();
        self.status = match (missing, stale) {
            (0, 0) => Status::UpToDate,
            (0, n) => Status::Updates(n),
            (n, _) => Status::Missing(n),
        };
        Task::none()
    }

    fn start(&mut self, files: Vec<String>) -> Task<Msg> {
        let fresh: Vec<String> = files.into_iter().filter(|f| self.busy.insert(f.clone())).collect();
        let tasks: Vec<_> = fresh.into_iter().map(|f| self.job(f)).collect();
        if !tasks.is_empty() {
            self.status = Status::Downloading;
        }
        Task::batch(tasks)
    }

    fn job(&self, file: String) -> Task<Msg> {
        let name = file.clone();
        let expect = Expected {
            gz_size: self.sizes.get(&file).copied().unwrap_or(0),
            sha256: self.sums.get(&file).cloned(),
        };
        Task::stream(download(name, file, expect))
    }
}

/// The messages of one download: its progress in percent, then the result.
fn download(name: String, file: String, expect: Expected) -> impl iced::futures::Stream<Item = Msg> {
    use iced::futures::SinkExt;
    iced::stream::channel(32, move |mut out: iced::futures::channel::mpsc::Sender<Msg>| async move {
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        let key = name.clone();
        let work = tokio::task::spawn_blocking(move || {
            // One message per percent.
            let mut last = u32::MAX;
            let mut report = |percent: f32| {
                if percent as u32 != last {
                    last = percent as u32;
                    let _ = tx.send(Msg::Progress(key.clone(), percent));
                }
            };
            if file == HANDWRITING {
                ensure_pack(HANDWRITING_TAG, &model_root(), |p| {
                    // The pack is several files: the share of the whole.
                    let part = p.received as f32 / p.total.max(1) as f32;
                    report(((p.file_index - 1) as f32 + part) / p.file_count.max(1) as f32 * 100.0);
                })
                .map(|_| ())
                .map_err(|e| format!("Download failed: {e}"))
            } else {
                fetch_and_save_with(&file, &data_file(&file), &expect, |got, total| {
                    if total > 0 {
                        report(got as f32 / total as f32 * 100.0);
                    }
                })
            }
        });
        // The channel closes when the work ends (or panics).
        while let Some(msg) = rx.recv().await {
            let _ = out.send(msg).await;
        }
        let result = work.await.unwrap_or_else(|e| Err(e.to_string()));
        let _ = out.send(Msg::Done(name, result)).await;
    })
}

/// Load the freshly downloaded dictionary into the store.
fn reload(file: String) -> Task<Msg> {
    if file == HANDWRITING {
        return Task::done(Msg::Reloaded);
    }
    blocking(
        move || {
            let loaded = load_missing();
            let mut s = store().lock().unwrap_or_else(|e| e.into_inner());
            s.assign_loaded(&loaded, &[file]);
        },
        |()| Msg::Reloaded,
        |_| (),
    )
}
