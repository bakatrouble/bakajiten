//! Remembered main window state, tracked in Rust (QML only reports
//! size and visibility events). A maximize resizes the window before
//! the visibility flips, so a size seen while windowed stays pending
//! and only becomes the windowed size once something else (next
//! report of a different state, or `commit`) confirms it; a flip to
//! maximized discards the pending one.

/// Window visibility as the view reports it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Vis {
    Windowed,
    Maximized,
    Other,
}

#[derive(Clone, Copy, Debug)]
pub struct WindowTrack {
    pub width: i32,
    pub height: i32,
    pub maximized: bool,
    pending: Option<(i32, i32)>,
}

impl Default for WindowTrack {
    fn default() -> Self {
        Self::new(1100, 750, false)
    }
}

impl WindowTrack {
    pub fn new(width: i32, height: i32, maximized: bool) -> Self {
        Self { width, height, maximized, pending: None }
    }

    /// The window was resized while in visibility `vis`.
    pub fn resized(&mut self, w: i32, h: i32, vis: Vis) {
        if vis == Vis::Windowed {
            self.pending = Some((w, h));
        }
    }

    /// Visibility changed. Returns the size the window must take
    /// again when leaving maximized state.
    pub fn visibility(&mut self, vis: Vis) -> Option<(i32, i32)> {
        match vis {
            Vis::Maximized => {
                self.pending = None;
                self.maximized = true;
                None
            }
            Vis::Windowed => {
                let was_max = self.maximized;
                self.maximized = false;
                if was_max { Some((self.width, self.height)) } else { None }
            }
            Vis::Other => None,
        }
    }

    /// Accept the pending windowed size (call before saving).
    pub fn commit(&mut self) {
        if let Some((w, h)) = self.pending.take() {
            self.width = w;
            self.height = h;
        }
    }
}
