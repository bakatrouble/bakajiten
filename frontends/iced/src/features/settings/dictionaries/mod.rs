//! Settings > Dictionaries: the manager (status, manifest check, downloads,
//! removal) and the page that shows it.

mod manager;
mod status;
pub mod page;

pub use manager::*;
pub use status::Status;
