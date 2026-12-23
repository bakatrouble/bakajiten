//! Download finishing: size verification, atomic rename into
//! place, executable bit, install planning. Runs on the worker
//! thread; the backend marshals the outcome back to the UI.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use super::backend::UpdateBackend;
use super::install;
use crate::data_backend::fetch::fetch_to_file;

/// Spawn the streaming download on a worker thread: progress
/// marshals back per chunk; finish_download decides the outcome.
pub(crate) fn spawn_download(
    handle: qtbridge::QThreadHandle<UpdateBackend>,
    url: String,
    part: PathBuf,
    dest: PathBuf,
    expected: u64,
    cancel: std::sync::Arc<AtomicBool>,
) {
    std::thread::spawn(move || {
        let started = std::time::Instant::now();
        // Throttle UI marshaling: per-chunk invokes flood the
        // event queue and starve input. Report at most every
        // 256KB or 100ms, whichever comes first.
        let last = std::cell::Cell::new((0u64, std::time::Instant::now()));
        let on_progress = {
            let handle = &handle;
            move |received: u64, total: u64| {
                let (last_recv, last_at) = last.get();
                if received.saturating_sub(last_recv) < 256 * 1024
                    && last_at.elapsed() < std::time::Duration::from_millis(100)
                {
                    return;
                }
                last.set((received, std::time::Instant::now()));
                let secs = started.elapsed().as_secs_f64().max(0.001);
                let speed = received as f64 / secs;
                let eta = if total > received && speed > 0.5 {
                    ((total - received) as f64 / speed).round() as i64
                } else {
                    -1
                };
                handle.invoke_mut(move |b: &mut UpdateBackend| {
                    b.set_progress(received, total, speed as i64, eta);
                });
            }
        };
        let result = fetch_to_file(
            &url,
            &part,
            &[("User-Agent", "bakajiten-update")],
            expected,
            &cancel,
            on_progress,
        );
        let outcome = finish_download(result, &part, &dest, expected, &cancel);
        handle.invoke_mut(move |backend: &mut UpdateBackend| {
            backend.apply_download_outcome(outcome);
        });
    });
}

pub(crate) enum DownloadOutcome {
    Cancelled,
    Failed(&'static str, String),
    Ready(install::Plan),
}

pub(crate) fn finish_download(
    result: Result<u64, String>,
    part: &Path,
    dest: &Path,
    expected: u64,
    cancel: &AtomicBool,
) -> DownloadOutcome {
    if cancel.load(Ordering::Relaxed) {
        let _ = std::fs::remove_file(part);
        return DownloadOutcome::Cancelled;
    }
    let received = match result {
        Ok(n) => n,
        Err(e) => {
            let _ = std::fs::remove_file(part);
            return DownloadOutcome::Failed("Download failed", e);
        }
    };
    if expected > 0 && received != expected {
        let _ = std::fs::remove_file(part);
        return DownloadOutcome::Failed(
            "Download failed",
            format!("Incomplete download (got {received} of {expected} bytes)"),
        );
    }
    let _ = std::fs::remove_file(dest);
    if let Err(e) = std::fs::rename(part, dest) {
        return DownloadOutcome::Failed(
            "Download failed",
            format!("Cannot move {} into place: {e}", dest.display()),
        );
    }
    install::make_executable(dest);
    match install::plan(&dest.to_string_lossy()) {
        Ok(plan) => DownloadOutcome::Ready(plan),
        Err(reason) => DownloadOutcome::Failed("Update failed", reason),
    }
}

/// `(final, part)` download paths: beside the running executable
/// when writable, else the platform download directory.
pub(crate) fn download_paths(asset: &str) -> Result<(PathBuf, PathBuf), String> {
    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()))
        .unwrap_or_default();
    let dir = if install::dir_writable(&exe_dir) {
        exe_dir
    } else {
        downloads_dir()
    };
    let dest = dir.join(asset);
    let mut part = dest.clone().into_os_string();
    part.push(".part");
    Ok((dest, PathBuf::from(part)))
}

fn downloads_dir() -> PathBuf {
    if let Some(home) = std::env::var_os("HOME") {
        let dir = PathBuf::from(home).join("Downloads");
        if dir.is_dir() {
            return dir;
        }
    }
    std::env::temp_dir()
}
