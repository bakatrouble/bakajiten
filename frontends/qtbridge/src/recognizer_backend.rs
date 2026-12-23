//! Handwriting recognition backend (QML `RecognizerBackend`).
//!
//! One-to-one port of `RecognizerWidget` + `RecognizerWorker`
//! (`frontends/qt/src/ui/recognizer/` + `core/recognizer/`), built
//! on the mlkit-ink wrapper (`lib/librecognizer`): canvas strokes
//! with undo/redo, candidate strip ranked by the language pack,
//! grid toggle, match-time status. Strokes cross per query as typed
//! `[[x, y], …]` value arrays plus the size they were drawn in
//! (resize never rescales them; pen-space mapping happens per query).
//!
//! The Japanese language pack downloads from `dl.google.com` and
//! unpacks under `<data>/mlkit-ink` on first use (explicit tap on
//! the panel's Download button — nothing downloads without a
//! click); later queries load the cached artifacts and decode
//! locally. Downloads run on a worker thread with the status line
//! as progress.

mod load;

use load::load_cached;
pub use load::model_root;

use qtbridge::qobject;

use qtbridge::QModelItem;

#[derive(Clone, Default, QModelItem)]
pub struct CandidateRow {
    pub text: String,
}

#[qobject(Base = QListModel)]
pub mod backend {
    use std::sync::Arc;

    use qtbridge::QmlObject;
    use qtbridge::{QListModel, QListModelBase};

    use super::CandidateRow;
    use crate::settings::Memorized;
    pub struct RecognizerBackend {
        rows: Vec<CandidateRow>,
        /// Finished strokes in canvas pixels (resize never rescales
        /// them); mapped to pen space per query with `canvas_size`.
        strokes_data: Vec<Vec<[f32; 2]>>,
        undone_data: Vec<Vec<[f32; 2]>>,
        /// Canvas size the stored pixels were drawn in.
        canvas_w: f32,
        canvas_h: f32,
        status_text: String,
        match_ms: f64,
        grid_enabled: bool,
        model_ready: bool,
        panel_width: i32,
        panel_height: i32,
        loaded: Option<Arc<recognizer::ffi::Recognizer>>,
        downloading: bool,
        loading: bool,
    }

    impl Default for RecognizerBackend {
        fn default() -> Self {
            Self {
                rows: Vec::new(),
                strokes_data: Vec::new(),
                undone_data: Vec::new(),
                canvas_w: 0.0,
                canvas_h: 0.0,
                status_text: String::new(),
                match_ms: 0.0,
                // Widgets default: the grid toggle starts checked.
                grid_enabled: true,
                model_ready: crate::model_fetch::is_cached(
                    crate::model_fetch::HANDWRITING_TAG,
                    &super::model_root(),
                ),
                panel_width: Memorized::load().panel_w as i32,
                panel_height: Memorized::load().panel_h as i32,
                loaded: None,
                downloading: false,
                loading: false,
            }
        }
    }

    impl QListModel for RecognizerBackend {
        type Item = super::CandidateRow;

        fn len(&self) -> usize {
            self.rows.len()
        }

        fn get(&self, index: usize) -> Option<&CandidateRow> {
            self.rows.get(index)
        }

        fn push_unnotified(&mut self, value: CandidateRow) {
            self.rows.push(value);
        }

        fn remove_unnotified(&mut self, index: usize) -> CandidateRow {
            self.rows.remove(index)
        }

        fn reset_unnotified(&mut self) {}
    }

    impl RecognizerBackend {
        /// Toolbar icon glyph (`ButtonIcon` parity); `ink` is
        /// accepted for call-site compatibility and ignored.
        #[qslot]
        fn icon(&self, name: String, ink: String) -> String {
            let _ = &ink;
            crate::icons::icon_char(&name)
        }
        qproperty!(
            "statusText",
            Member = status_text,
            Write = set_status_text,
            Notify = status_text_changed
        );
        qproperty!(
            "matchMs",
            Member = match_ms,
            Write = set_match_ms,
            Notify = match_ms_changed
        );
        qproperty!(
            "gridEnabled",
            Member = grid_enabled,
            Write = set_grid_enabled,
            Notify = grid_enabled_changed
        );
        qproperty!(
            "modelReady",
            Member = model_ready,
            Write = set_model_ready,
            Notify = model_ready_changed
        );
        qproperty!(
            "panelWidth",
            Member = panel_width,
            Write = set_panel_width,
            Notify = panel_size_changed
        );
        qproperty!(
            "panelHeight",
            Member = panel_height,
            Write = set_panel_height,
            Notify = panel_size_changed
        );

        fn set_status_text(&mut self, v: String) {
            self.status_text = v;
            self.status_text_changed();
        }
        fn set_match_ms(&mut self, v: f64) {
            self.match_ms = v;
            self.match_ms_changed();
        }
        fn set_grid_enabled(&mut self, v: bool) {
            self.grid_enabled = v;
            self.grid_enabled_changed();
        }
        fn set_model_ready(&mut self, v: bool) {
            self.model_ready = v;
            self.model_ready_changed();
        }
        fn set_panel_width(&mut self, v: i32) {
            self.panel_width = v.max(200);
            self.panel_size_changed();
        }
        fn set_panel_height(&mut self, v: i32) {
            self.panel_height = v.max(200);
            self.panel_size_changed();
        }
        /// Persist the resized panel (resize-grip parity).
        #[qslot]
        fn save_panel_size(&mut self, w: i32, h: i32) {
            self.set_panel_width(w);
            self.set_panel_height(h);
            Memorized::save_panel_size(
                self.panel_width.max(0) as u32,
                self.panel_height.max(0) as u32,
            );
        }

        #[qsignal]
        fn status_text_changed(&mut self);
        #[qsignal]
        fn match_ms_changed(&mut self);
        #[qsignal]
        fn grid_enabled_changed(&mut self);
        #[qsignal]
        fn model_ready_changed(&mut self);
        #[qsignal]
        fn panel_size_changed(&mut self);

        pub fn decode_strokes(value: &serde_json::Value) -> Vec<Vec<[f32; 2]>> {
            serde_json::from_value(value.clone()).unwrap_or_default()
        }

        fn stroke_count(&self) -> usize {
            self.strokes_data.len()
        }

        fn rank_current(&mut self) {
            let strokes = self.strokes_data.clone();
            // Pixels → pen space in the drawing-time geometry (a
            // transient zero-size layout maps nothing: no candidates
            // rather than flung points).
            let (w, h) = (self.canvas_w, self.canvas_h);
            if w.partial_cmp(&0.0) != Some(std::cmp::Ordering::Greater)
                || h.partial_cmp(&0.0) != Some(std::cmp::Ordering::Greater)
                || !w.is_finite()
                || !h.is_finite()
            {
                self.rows.clear();
                self.reset();
                return;
            }
            if strokes.iter().all(|s| s.is_empty()) {
                self.rows.clear();
                self.reset();
                self.set_status_text(String::new());
                return;
            }
            if self.loaded.is_none() {
                // Model load (16MB parse) happens on a worker:
                // doing it here froze the UI thread for seconds
                // on first stroke / right after download.
                if !self.loading {
                    self.loading = true;
                    self.set_status_text(String::from("Loading handwriting model…"));
                    let handle = self.get_thread_handle();
                    std::thread::spawn(move || {
                        let loaded = super::load_cached();
                        handle.invoke_mut(move |backend: &mut RecognizerBackend| {
                            backend.loading = false;
                            backend.loaded = loaded;
                            backend.set_model_ready(backend.loaded.is_some());
                            if backend.loaded.is_some() {
                                backend.rank_current();
                            } else {
                                backend
                                    .set_status_text(String::from("Handwriting model not downloaded."));
                            }
                        });
                    });
                }
                return;
            }
            let Some(recognizer) = self.loaded.clone() else {
                self.rows.clear();
                self.reset();
                self.set_status_text(String::from("Handwriting model not downloaded."));
                return;
            };
            let ink: Vec<Vec<recognizer::ffi::StrokePoint>> = strokes
                .into_iter()
                .map(|s| {
                    s.into_iter()
                        .filter_map(|[x, y]| {
                            (x.is_finite() && y.is_finite()).then_some(
                                recognizer::ffi::StrokePoint {
                                    x: x / w * 255.0,
                                    y: y / h * 255.0,
                                },
                            )
                        })
                        .collect()
                })
                .collect();
            let started = std::time::Instant::now();
            let hits = match recognizer.recognize(ink, 20) {
                Ok(hits) => hits,
                Err(e) => {
                    self.rows.clear();
                    self.reset();
                    self.set_status_text(format!("Recognition failed: {e}"));
                    return;
                }
            };
            let ms = started.elapsed().as_secs_f64() * 1000.0;
            self.rows = hits
                .into_iter()
                .map(|h| CandidateRow { text: h.text })
                .collect();
            self.reset();
            self.set_match_ms(ms);
            let n = self.stroke_count();
            self.set_status_text(format!(
                "{n} stroke{} · {ms:.1} ms",
                if n == 1 { "" } else { "s" }
            ));
        }

        /// Download the Japanese pack from `dl.google.com` and
        /// unpack it under the model root, then re-rank the current
        /// strokes. Runs on a worker thread; the status line reports
        /// progress. A second tap while downloading is ignored.
        #[qslot]
        fn download_model(&mut self) {
            if self.downloading {
                return;
            }
            self.downloading = true;
            self.set_status_text(String::from("Downloading handwriting model (3 MB)…"));
            let handle = self.get_thread_handle();
            std::thread::spawn(move || {
                let root = super::model_root();
                let tag = crate::model_fetch::HANDWRITING_TAG;
                let result = crate::model_fetch::ensure_pack(tag, &root, |p| {
                    let pct = p
                        .received
                        .checked_mul(100)
                        .and_then(|r| r.checked_div(p.total))
                        .unwrap_or(0);
                    let file = p.file;
                    let (index, count) = (p.file_index, p.file_count);
                    handle.invoke_mut(move |backend: &mut RecognizerBackend| {
                        backend.set_status_text(format!(
                            "Downloading {file} ({index}/{count})… {pct}%"
                        ));
                    });
                });
                handle.invoke_mut(move |backend: &mut RecognizerBackend| {
                    backend.downloading = false;
                    match result {
                        Ok(_) => {
                            backend.loaded = None;
                            backend.set_model_ready(true);
                            backend.rank_current();
                        }
                        Err(e) => {
                            backend.set_model_ready(false);
                            backend.set_status_text(format!("Download failed: {e}"));
                        }
                    }
                });
            });
        }

        /// Candidate text for window-level kanji hover
        /// (`CandidateList` parity: item text under the cursor).
        #[qslot]
        fn candidate_text(&self, row: i32) -> String {
            self.rows
                .get(row.max(0) as usize)
                .map(|r| r.text.clone())
                .unwrap_or_default()
        }

        /// Run the pack match over the current strokes (canvas
        /// pixels plus the size they were drawn in).
        #[qslot]
        fn recognize(&mut self, strokes: serde_json::Value, w: f32, h: f32) {
            self.strokes_data = Self::decode_strokes(&strokes);
            self.canvas_w = w;
            self.canvas_h = h;
            self.undone_data.clear();
            self.rank_current();
        }

        /// Undo last stroke (plain vector move, like `Strokes.cpp`).
        /// Returns the current strokes as a value tree (arrays of
        /// [x, y] pairs) for the canvas.
        #[qslot]
        fn undo(&mut self) -> serde_json::Value {
            if let Some(stroke) = self.strokes_data.pop() {
                self.undone_data.push(stroke);
            }
            serde_json::to_value(&self.strokes_data).unwrap_or_default()
        }

        /// Redo one undone stroke.
        #[qslot]
        fn redo(&mut self) -> serde_json::Value {
            if let Some(stroke) = self.undone_data.pop() {
                self.strokes_data.push(stroke);
            }
            serde_json::to_value(&self.strokes_data).unwrap_or_default()
        }

        /// Clear all strokes (消).
        #[qslot]
        fn clear(&mut self) {
            self.strokes_data.clear();
            self.undone_data.clear();
            self.rows.clear();
            self.reset();
            self.set_status_text(String::new());
        }
    }
}
