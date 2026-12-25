//! The dictionary a search runs in.

use appcore::query;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scope {
    English,
    Names,
    Kokugo,
}

impl Scope {
    pub const ALL: [Scope; 3] = [Scope::English, Scope::Names, Scope::Kokugo];

    pub fn index(self) -> usize {
        self as usize
    }
}

impl std::fmt::Display for Scope {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(query::scope_name(self.index() as i32))
    }
}
