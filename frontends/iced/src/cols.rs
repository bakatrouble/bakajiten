//! Resizable Heading/Reading column widths, shared with the Qt table
//! through the memorized `col0`/`col1`.

use appcore::settings::Memorized;

#[derive(Clone, Debug)]
pub enum Msg {
    Set(usize, f32),
    Save,
}

pub struct Cols {
    pub w: [f32; 2],
}

impl Default for Cols {
    fn default() -> Self {
        let m = Memorized::load();
        Self { w: [m.col0 as f32, m.col1 as f32] }
    }
}

impl Cols {
    pub fn update(&mut self, m: Msg) {
        match m {
            Msg::Set(col, w) => {
                if let Some(slot) = self.w.get_mut(col) {
                    *slot = w.max(crate::ui::virtual_table::MIN_COLUMN);
                }
            }
            Msg::Save => {
                let mut mem = Memorized::load();
                mem.col0 = self.w[0] as u32;
                mem.col1 = self.w[1] as u32;
                mem.save();
            }
        }
    }
}
