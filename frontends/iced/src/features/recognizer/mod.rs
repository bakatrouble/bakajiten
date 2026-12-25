//! Handwriting panel state and tasks: strokes with undo/redo, model
//! load/download and ranking (logic from `appcore::recog`).

pub mod caret;
pub mod view;

use std::sync::Arc;

use appcore::model_fetch::{HANDWRITING_TAG, ensure_pack};
use appcore::recog::{load_cached, model_ready, model_root, rank};
use iced::Task;
use recognizer::engine::Recognizer as RecognizerModel;

type Ranked = Result<(Vec<String>, f64), String>;

/// Minimum panel body (canvas floor + toolbar box / strip + status), in
/// interface units: the width is 420 px on screen at the 125% scale.
pub const MIN: (f32, f32) = (336.0, 314.0);

/// Gap kept between the panel and the window edges.
pub const MARGIN: f32 = 8.0;
/// Where the panel opens until it is moved.
pub const DEFAULT_POS: (f32, f32) = (104.0, 82.0);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Grab {
    Move,
    Resize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Left,
    Right,
    Backspace,
}

#[derive(Clone)]
pub enum Msg {
    Toggle,
    /// Cursor buttons: left, right, backspace in the search field.
    Caret(Key),

    Stroke(Vec<[f32; 2]>, f32, f32),
    Undo,
    Redo,
    Clear,
    Grid(bool),
    Press(Grab),
    Moved(f32, f32),
    Release,
    /// The pointer is over the resize grip.
    Hot(bool),
    Download,
    Downloaded(Result<(), String>),
    Loaded(Option<Arc<RecognizerModel>>),
    Ranked(Ranked),
    Pick(String),
}

impl std::fmt::Debug for Msg {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("recog::Msg")
    }
}

pub struct Recognizer {
    pub open: bool,
    /// Panel body size (persisted) and top-left in the window.
    pub size: (f32, f32),
    pub pos: Option<(f32, f32)>,
    drag: Option<(Grab, Option<(f32, f32)>)>,
    pub strokes: Vec<Vec<[f32; 2]>>,
    undone: Vec<Vec<[f32; 2]>>,
    canvas: (f32, f32),
    pub candidates: Vec<String>,
    pub status: String,
    pub grid: bool,
    pub hot: bool,
    /// Main window size, the panel's bounds.
    pub win: (f32, f32),
    pub ready: bool,
    model: Option<Arc<RecognizerModel>>,
    busy: bool,
}

impl Recognizer {
    /// Largest panel body the window allows from the panel's top-left,
    /// keeping the margin to the right and bottom edges.
    fn max_size(&self) -> (f32, f32) {
        let (x, y) = self.pos.unwrap_or(DEFAULT_POS);
        ((self.win.0 - x - MARGIN).clamp(MIN.0, 900.0), (self.win.1 - y - MARGIN).clamp(MIN.1, 900.0))
    }

    /// Follows the window size: a smaller window shrinks the panel (the
    /// shrunk size is the new size); its top-left stays where it is.
    pub fn fit(&mut self, win: (f32, f32)) {
        self.win = win;
        let max = self.max_size();
        let new = (self.size.0.min(max.0), self.size.1.min(max.1));
        if new != self.size {
            if self.canvas.0 > 0.0 {
                self.canvas = ((self.canvas.0 + new.0 - self.size.0).max(1.0), (self.canvas.1 + new.1 - self.size.1).max(1.0));
            }
            self.size = new;
            appcore::settings::Memorized::save_panel_size(new.0 as u32, new.1 as u32);
        }
    }

    /// Moving keeps the whole panel inside the window, margins included.
    fn clamp_pos(&self, x: f32, y: f32) -> (f32, f32) {
        let hi = |w: f32, min: f32| (w - min - MARGIN).max(MARGIN);
        (x.clamp(MARGIN, hi(self.win.0, self.size.0)), y.clamp(MARGIN, hi(self.win.1, self.size.1)))
    }

    pub fn can_redo(&self) -> bool {
        !self.undone.is_empty()
    }
}

impl Default for Recognizer {
    fn default() -> Self {
        Self {
            open: false,
            size: {
                let m = appcore::settings::Memorized::load();
                ((m.panel_w as f32).max(MIN.0), (m.panel_h as f32).max(MIN.1))
            },
            pos: None,
            drag: None,
            hot: false,
            win: (f32::INFINITY, f32::INFINITY),
            strokes: Vec::new(),
            undone: Vec::new(),
            canvas: (0.0, 0.0),
            candidates: Vec::new(),
            status: String::new(),
            grid: true,
            ready: model_ready(),
            model: None,
            busy: false,
        }
    }
}

impl Recognizer {
    pub fn update(&mut self, msg: Msg) -> Task<Msg> {
        match msg {
            Msg::Toggle => {
                self.open = !self.open;
                Task::none()
            }
            Msg::Stroke(points, w, h) => {
                self.strokes.push(points);
                self.undone.clear();
                self.canvas = (w, h);
                self.rank()
            }
            Msg::Undo => {
                if let Some(s) = self.strokes.pop() {
                    self.undone.push(s);
                }
                self.rank()
            }
            Msg::Redo => {
                if let Some(s) = self.undone.pop() {
                    self.strokes.push(s);
                }
                self.rank()
            }
            Msg::Clear => {
                self.strokes.clear();
                self.undone.clear();
                self.candidates.clear();
                self.status.clear();
                Task::none()
            }
            Msg::Press(g) => {
                self.drag = Some((g, None));
                Task::none()
            }
            Msg::Moved(x, y) => {
                // Window-absolute pointer (global subscription while
                // dragging), so fast moves outside the grip still track.
                let Some((g, last)) = self.drag else {
                    return Task::none();
                };
                let Some((lx, ly)) = last else {
                    self.drag = Some((g, Some((x, y))));
                    return Task::none();
                };
                let (mut dx, mut dy) = (x - lx, y - ly);
                match g {
                    Grab::Move => {
                        let (px, py) = self.pos.unwrap_or_default();
                        self.pos = Some(self.clamp_pos(px + dx, py + dy));
                    }
                    Grab::Resize => {
                        let max = self.max_size();
                        let new = ((self.size.0 + dx).clamp(MIN.0, max.0), (self.size.1 + dy).clamp(MIN.1, max.1));
                        (dx, dy) = (new.0 - self.size.0, new.1 - self.size.1);
                        self.size = new;
                        // Ink stays in place; the live canvas size follows
                        // (submit reads it, as in the Qt panel).
                        if self.canvas.0 > 0.0 {
                            self.canvas = ((self.canvas.0 + dx).max(1.0), (self.canvas.1 + dy).max(1.0));
                        }
                    }
                }
                // Consume only the applied part: clamped overshoot stays
                // pending so the grip follows the cursor on return.
                self.drag = Some((g, Some((lx + dx, ly + dy))));
                Task::none()
            }
            // Edits the search field: the application handles it.
            Msg::Caret(_) => Task::none(),
            Msg::Hot(h) => {
                self.hot = h;
                Task::none()
            }
            Msg::Release => {
                let was = self.drag.take();
                if matches!(was, Some((Grab::Resize, _))) {
                    appcore::settings::Memorized::save_panel_size(self.size.0 as u32, self.size.1 as u32);
                }
                Task::none()
            }
            Msg::Grid(on) => {
                self.grid = on;
                Task::none()
            }
            Msg::Download => self.download(),
            Msg::Downloaded(result) => {
                self.busy = false;
                match result {
                    Ok(()) => {
                        self.ready = true;
                        self.model = None;
                        return self.rank();
                    }
                    Err(e) => self.status = format!("Download failed: {e}"),
                }
                Task::none()
            }
            Msg::Loaded(model) => {
                self.busy = false;
                self.ready = model.is_some();
                self.model = model;
                if self.model.is_some() {
                    self.rank()
                } else {
                    self.status = "Handwriting model not downloaded.".into();
                    Task::none()
                }
            }
            Msg::Ranked(result) => {
                match result {
                    Ok((c, ms)) => {
                        let n = self.strokes.len();
                        self.status = if c.is_empty() {
                            String::new()
                        } else {
                            format!("{n} stroke{} · {ms:.1} ms", if n == 1 { "" } else { "s" })
                        };
                        self.candidates = c;
                    }
                    Err(e) => self.status = format!("Recognition failed: {e}"),
                }
                Task::none()
            }
            Msg::Pick(_) => Task::none(),
        }
    }

    fn rank(&mut self) -> Task<Msg> {
        if self.strokes.is_empty() {
            self.candidates.clear();
            self.status.clear();
            return Task::none();
        }
        let Some(model) = self.model.clone() else {
            if self.busy || !self.ready {
                if !self.ready {
                    self.status = "Handwriting model not downloaded.".into();
                }
                return Task::none();
            }
            self.busy = true;
            self.status = "Loading handwriting model…".into();
            return Task::perform(
                async { tokio::task::spawn_blocking(load_cached).await.unwrap_or(None) },
                Msg::Loaded,
            );
        };
        let (strokes, (w, h)) = (self.strokes.clone(), self.canvas);
        Task::perform(
            async move {
                tokio::task::spawn_blocking(move || rank(&model, &strokes, w, h))
                    .await
                    .unwrap_or_else(|e| Err(e.to_string()))
            },
            Msg::Ranked,
        )
    }

    fn download(&mut self) -> Task<Msg> {
        if self.busy {
            return Task::none();
        }
        self.busy = true;
        self.status = "Downloading handwriting model…".into();
        Task::perform(
            async {
                tokio::task::spawn_blocking(|| {
                    ensure_pack(HANDWRITING_TAG, &model_root(), |_| {}).map(|_| ()).map_err(|e| e.to_string())
                })
                .await
                .unwrap_or_else(|e| Err(e.to_string()))
            },
            Msg::Downloaded,
        )
    }

    pub fn dragging(&self) -> bool {
        self.drag.is_some()
    }

    /// Global pointer feed while a drag is active.
    pub fn pointer() -> iced::Subscription<Msg> {
        iced::event::listen_with(|e, _, _| match e {
            iced::Event::Mouse(iced::mouse::Event::CursorMoved { position }) => Some(Msg::Moved(position.x, position.y)),
            iced::Event::Mouse(iced::mouse::Event::ButtonReleased(iced::mouse::Button::Left)) => Some(Msg::Release),
            _ => None,
        })
    }
}
