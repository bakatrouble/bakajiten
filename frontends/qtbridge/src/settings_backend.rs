//! Settings backend (QML `SettingsBackend`).
//!
//! One-to-one port of `SettingsDialog` + `AppSettings`
//! (`frontends/qt/src/ui/settings/` + `core/settings/`): same
//! categories, same 25% scale steps (75–200), theme/icons/readings
//! combos, updates opt-out. Reports-only: QML enables Apply when
//! dirty; Rust persists on OK/Apply.

use qtbridge::qobject;

#[qobject]
pub mod backend {
    use crate::settings::{Reading, Settings as Stored};

    #[derive(Default)]
    pub struct SettingsBackend {
        scale: i32,
        style: String,
        theme: String,
        icons: String,
        reading: String,
        check_updates: bool,
        // `dirty` is derived, but qtbridge needs a backing member.
        dirty_flag: bool,
        saved_scale: i32,
        saved_style: String,
        saved_theme: String,
        saved_icons: String,
        saved_reading: String,
        saved_check_updates: bool,
        applied_scale: f64,
        applied_theme: String,
    }

    impl SettingsBackend {
        qproperty!(
            "scale",
            Member = scale,
            Write = set_scale,
            Notify = scale_changed
        );
        qproperty!(
            "style",
            Member = style,
            Write = set_style,
            Notify = style_changed
        );
        qproperty!(
            "theme",
            Member = theme,
            Write = set_theme,
            Notify = theme_changed
        );
        qproperty!(
            "icons",
            Member = icons,
            Write = set_icons,
            Notify = icons_changed
        );
        qproperty!(
            "reading",
            Member = reading,
            Write = set_reading,
            Notify = reading_changed
        );
        qproperty!(
            "checkUpdates",
            Member = check_updates,
            Write = set_check_updates,
            Notify = check_updates_changed
        );
        qproperty!(
            "dirty",
            Member = dirty_flag,
            Write = set_dirty_flag,
            Notify = dirty_changed
        );
        qproperty!(
            "appliedScale",
            Member = applied_scale,
            Write = set_applied_scale,
            Notify = applied_scale_changed
        );
        qproperty!(
            "appliedTheme",
            Member = applied_theme,
            Write = set_applied_theme,
            Notify = applied_theme_changed
        );

        fn set_scale(&mut self, v: i32) {
            self.scale = v;
            self.refresh_dirty();
            self.scale_changed();
        }
        fn set_style(&mut self, v: String) {
            self.style = v;
            self.refresh_dirty();
            self.style_changed();
        }
        fn set_theme(&mut self, v: String) {
            self.theme = v;
            self.refresh_dirty();
            self.theme_changed();
        }
        fn set_icons(&mut self, v: String) {
            self.icons = v;
            self.refresh_dirty();
            self.icons_changed();
        }
        fn set_reading(&mut self, v: String) {
            self.reading = v;
            self.refresh_dirty();
            self.reading_changed();
        }
        fn set_check_updates(&mut self, v: bool) {
            self.check_updates = v;
            self.refresh_dirty();
            self.check_updates_changed();
        }
        fn set_dirty_flag(&mut self, v: bool) {
            self.dirty_flag = v;
            self.dirty_changed();
        }
        fn set_applied_scale(&mut self, v: f64) {
            self.applied_scale = v;
            self.applied_scale_changed();
        }
        fn set_applied_theme(&mut self, v: String) {
            self.applied_theme = v;
            self.applied_theme_changed();
        }

        fn refresh_dirty(&mut self) {
            self.dirty_flag = self.scale != self.saved_scale
                || self.style != self.saved_style
                || self.theme != self.saved_theme
                || self.icons != self.saved_icons
                || self.reading != self.saved_reading
                || self.check_updates != self.saved_check_updates;
            self.dirty_changed();
        }

        #[qsignal]
        fn scale_changed(&mut self);
        #[qsignal]
        fn style_changed(&mut self);
        #[qsignal]
        fn theme_changed(&mut self);
        #[qsignal]
        fn icons_changed(&mut self);
        #[qsignal]
        fn reading_changed(&mut self);
        #[qsignal]
        fn check_updates_changed(&mut self);
        #[qsignal]
        fn dirty_changed(&mut self);
        #[qsignal]
        fn applied_scale_changed(&mut self);
        #[qsignal]
        fn applied_theme_changed(&mut self);

        fn apply_to(&self, stored: &mut Stored) {
            stored.scale = Stored::snap_scale(self.scale.max(0) as u32);
            stored.style = self.style.clone();
            stored.theme = crate::settings::Theme::parse(&self.theme);
            stored.icons = match self.icons.as_str() {
                "light" => crate::settings::Icons::Light,
                "dark" => crate::settings::Icons::Dark,
                _ => crate::settings::Icons::Auto,
            };
            stored.reading = match self.reading.as_str() {
                "hepburn" => Reading::Hepburn,
                "kunrei" => Reading::Kunrei,
                _ => Reading::Kana,
            };
            stored.check_updates = self.check_updates;
        }

        fn load_from(&mut self, stored: &Stored) {
            self.scale = stored.scale as i32;
            self.style = stored.style.clone();
            self.theme = stored.theme.render().to_string();
            self.icons = stored.icons.render().to_string();
            self.reading = stored.reading.render().to_string();
            self.check_updates = stored.check_updates;
            self.saved_scale = self.scale;
            self.saved_style = self.style.clone();
            self.saved_theme = self.theme.clone();
            self.saved_icons = self.icons.clone();
            self.saved_reading = self.reading.clone();
            self.saved_check_updates = self.check_updates;
            self.dirty_flag = false;
            self.applied_scale = stored.scale as f64 / 100.0;
            self.applied_theme = stored.theme.render().to_string();
            self.scale_changed();
            self.style_changed();
            self.theme_changed();
            self.icons_changed();
            self.reading_changed();
            self.check_updates_changed();
            self.dirty_changed();
            self.applied_scale_changed();
            self.applied_theme_changed();
        }

        /// Reload from storage (dialog open).
        #[qslot]
        fn reload(&mut self) {
            let stored = Stored::load();
            self.load_from(&stored);
        }

        /// Persist (OK and Apply alike).
        #[qslot]
        fn save(&mut self) -> bool {
            let before = Stored::load();
            let (scale_before, style_before) = (before.scale, before.style);
            let mut stored = Stored::load();
            self.apply_to(&mut stored);
            stored.save();
            // Relaunch is needed exactly when the scale or the
            // widget style changed (Quick Controls styles only
            // apply at startup).
            let needs_restart = scale_before != stored.scale || style_before != stored.style;
            self.load_from(&stored);
            needs_restart
        }

        /// Whether applying this scale needs an app restart.
        #[qslot]
        fn restart_needed(&self, scale: i32) -> bool {
            Stored::snap_scale(scale.max(0) as u32) != Stored::load().scale
        }
    }
}
