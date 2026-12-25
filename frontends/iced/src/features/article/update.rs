//! Article pane messages and the pane's state transitions.

use iced::Task;

use super::Msg;
use crate::app::{Msg as App, State};

/// Handle one article message.
pub fn update(state: &mut State, msg: Msg) -> Task<App> {
    match msg {
        Msg::Close => {
            // Reset the rows to clear the selection with the article.
            let rows: Vec<appcore::query::Row> = state.results.list.iter().cloned().collect();
            state.results.list.set_items(rows);
            state.set_article(None);
        }
        Msg::Tick(now) => {
            let dt = state.pane.last_tick.map_or(0.016, |l| now.saturating_duration_since(l).as_secs_f32());
            state.pane.last_tick = Some(now);
            let t = state.slide_target();
            state.pane.slide += (t - state.pane.slide) * (1.0 - (-dt / 0.06).exp());
            if (t - state.pane.slide).abs() < 0.005 {
                state.pane.slide = t;
                state.pane.last_tick = None;
                if t == 0.0 {
                    state.pane.ghost = None;
                }
            }
        }
        m @ (Msg::DrawerGrab | Msg::DrawerMoved(_) | Msg::DrawerRelease | Msg::DrawerHot(_)) => state.pane.drawer.update(&m),
    }
    Task::none()
}

impl State {
    /// Rebuild the article for the selected row.
    pub fn refresh_article(&mut self) {
        let mode = self.mode();
        let next = self.results.list.selected().first().and_then(|&i| {
            let row = self.results.list.get(i)?;
            let dict = self.results.dict.as_ref()?;
            let entry = appcore::search::decode(dict.view(), dict.blob(), row.idx)?;
            Some(appcore::article::build(dict.view(), &entry, &self.search.query, mode))
        });
        self.set_article(next);
    }

    /// Set or clear the article; a cleared one stays as a ghost while
    /// the pane slides out.
    pub(crate) fn set_article(&mut self, next: Option<appcore::article::Article>) {
        if next.is_none() && self.pane.article.is_some() {
            self.pane.ghost = self.pane.article.take();
        } else {
            self.pane.article = next;
            if self.pane.article.is_some() {
                self.pane.ghost = None;
            }
        }
    }

    /// Slide target: 1 open, 0 closed.
    pub fn slide_target(&self) -> f32 {
        if self.pane.article.is_some() { 1.0 } else { 0.0 }
    }

    pub fn sliding(&self) -> bool {
        (self.pane.slide - self.slide_target()).abs() > f32::EPSILON
    }

}
