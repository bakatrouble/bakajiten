//! Crash probe: a ring of recent breadcrumbs and a panic hook that writes
//! them with the backtrace to `<data dir>/crash.log`.

use std::collections::VecDeque;
use std::io::Write;
use std::sync::Mutex;
use std::time::Instant;

use iced::Task;

use crate::app::{Msg, State};

const KEEP: usize = 80;

struct Ring {
    start: Instant,
    last: Instant,
    lines: VecDeque<String>,
}

static RING: Mutex<Option<Ring>> = Mutex::new(None);

/// Records one breadcrumb with the time since start and the gap since the previous one.
pub fn note(text: impl Into<String>) {
    let Ok(mut guard) = RING.lock() else { return };
    let now = Instant::now();
    let ring = guard.get_or_insert_with(|| Ring { start: now, last: now, lines: VecDeque::new() });
    let line = format!("+{:.3}s (gap {:.3}s) {}", (now - ring.start).as_secs_f32(), (now - ring.last).as_secs_f32(), text.into());
    ring.last = now;
    if ring.lines.len() == KEEP {
        ring.lines.pop_front();
    }
    ring.lines.push_back(line);
}

/// Writes the breadcrumbs and a backtrace on panic, then runs the default hook.
pub fn install() {
    install_at(appcore::store::data_dir().join("crash.log"));
}

/// [`install`] with an explicit report file.
pub fn install_at(path: std::path::PathBuf) {
    let default = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let trail = RING.lock().map(|g| g.as_ref().map(|r| r.lines.iter().cloned().collect::<Vec<_>>().join("\n")).unwrap_or_default()).unwrap_or_default();
        let report = format!("panic: {info}\nbacktrace:\n{}\n\nlast events:\n{trail}\n\n", std::backtrace::Backtrace::force_capture());
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&path) {
            let _ = f.write_all(report.as_bytes());
        }
        eprintln!("crash report appended to {}", path.display());
        default(info);
    }));
}

/// `app::update` with a breadcrumb per message.
pub fn update(state: &mut State, msg: Msg) -> Task<Msg> {
    let dbg = format!("{msg:?}");
    let name: String = dbg.chars().take(60).collect();
    note(format!("{name} | dialog={:?} toasts={} drawer={}", state.dialog, state.toasts.len(), state.pane.article.is_some()));
    crate::app::update(state, msg)
}
