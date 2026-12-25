//! Boot the app and drive its view through the simulator, feeding the
//! produced messages back through `update` (tasks are dropped: they
//! need a runtime and the network).

use bakajiten_iced::app::{Msg, State, update};
use bakajiten_iced::app::view::view;
use iced_test::Simulator;

/// Point the store at the repo's packed data once; `false` when the
/// artifacts are not built (data-backed tests skip themselves).
pub fn data() -> bool {
    static READY: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *READY.get_or_init(|| {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
        let ok = dir.join("jmdict.bin").is_file() && dir.join("kanji.bin").is_file();
        if ok {
            // SAFETY: set once before any other thread reads it.
            unsafe { std::env::set_var("BAKAJITEN_DATA_DIR", &dir) };
        }
        ok
    })
}

pub fn boot() -> State {
    data();
    // Settings edits save at once: keep them out of the real file.
    static SETTINGS: std::sync::Once = std::sync::Once::new();
    SETTINGS.call_once(|| {
        let dir = std::env::temp_dir().join("opencode");
        let _ = std::fs::create_dir_all(&dir);
        // SAFETY: set once before the app reads it.
        unsafe { std::env::set_var("BAKAJITEN_SETTINGS", dir.join("bakajiten-iced-test-settings.yaml")) };
    });
    State::boot().0
}

pub fn ui(state: &State) -> Simulator<'_, Msg> {
    // The app loads the bundled fonts and the icon font in `run`; the simulator needs them too.
    let settings = iced::Settings { fonts: shadcn_iced_core::font::all().into_iter().chain([bakajiten_iced::widgets::icons::BYTES.into()]).collect(), default_font: shadcn_iced_core::font::sans(), ..Default::default() };
    Simulator::with_settings(settings, view(state))
}

/// Messages the simulated interaction produced (ends the borrow).
pub fn messages(sim: Simulator<'_, Msg>) -> Vec<Msg> {
    sim.into_messages().collect()
}

pub fn apply(state: &mut State, messages: Vec<Msg>) {
    for message in messages {
        let _ = update(state, message);
    }
}

/// Type into the search field one key at a time: each key goes to a
/// fresh view after the previous message was applied, like a user.
pub fn type_into_search(state: &mut bakajiten_iced::app::State, keys: &str) {
    for key in keys.chars() {
        let mut sim = ui(state);
        sim.click(iced::widget::Id::new(bakajiten_iced::features::search::toolbar::SEARCH_ID)).expect("search field");
        sim.typewrite(&key.to_string());
        let out = messages(sim);
        apply(state, out);
    }
}
