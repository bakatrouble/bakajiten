use bakajiten_iced::app::Msg;

use crate::support::{boot};

#[test]
fn article_pane_slides_out_to_closed() {
    let mut state = boot();
    state.pane.slide = 1.0;
    assert!(state.sliding(), "no article: target is closed");
    let mut now = std::time::Instant::now();
    for _ in 0..200 {
        now += std::time::Duration::from_millis(16);
        let _ = bakajiten_iced::app::update(&mut state, Msg::Article(bakajiten_iced::features::article::Msg::Tick(now)));
    }
    assert_eq!(state.pane.slide, 0.0);
    assert!(!state.sliding());
}
