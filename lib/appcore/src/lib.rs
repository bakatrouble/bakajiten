//! Toolkit-independent application logic shared by the frontends:
//! the cursor-anchored IME step, search-buffer debounce bookkeeping
//! and the remembered window state. No UI toolkit types in here.

pub mod article;
pub mod checksum;
pub mod data_fetch;
pub mod data_status;
pub mod fonts;
pub mod ime;
pub mod kanji;
pub mod live_search;
pub mod model_fetch;
pub mod net;
pub mod self_update;
pub mod update_check;
pub mod window_track;
pub mod query;
pub mod recog;
pub mod search;
pub mod settings;
pub mod store;
