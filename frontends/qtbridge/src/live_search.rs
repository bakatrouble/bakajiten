//! Search-field buffer and debounce bookkeeping, owned by Rust. Each
//! edit bumps a generation; a delayed wake-up only fires the search
//! when no newer edit superseded it.

#[derive(Default, Debug)]
pub struct LiveSearch {
    pub raw: String,
    pub cursor: usize,
    generation: u64,
}

impl LiveSearch {
    /// Record an edit; returns the generation the wake-up must carry.
    pub fn edit(&mut self, text: &str, cursor: usize) -> u64 {
        self.raw = text.to_string();
        self.cursor = cursor;
        self.generation += 1;
        self.generation
    }

    /// Programmatic replacement: cancels any pending wake-up.
    pub fn set(&mut self, text: &str) {
        self.raw = text.to_string();
        self.generation += 1;
    }

    /// Wake-up for `generation`: the text to search, or `None` when
    /// superseded or while the run at the cursor is a pending mora.
    pub fn due(&self, generation: u64, pending: bool) -> Option<&str> {
        (generation == self.generation && !pending).then_some(self.raw.as_str())
    }
}
