//! Inputs assembled from the client for rendering screens, mounted features and stories.

use vellum_protocol::protocol::Status;

use crate::client::Client;
use crate::client::features::{Features, ViewInputs};

use app_screens::screens::ScreenIn;
use game_hud::hud::HudIn;
use game_hud::hud::placement_scene::PlacementScene;

impl Client {
    /// The settings shown on the settings sheet, with the active language resolved from the
    /// saved choice or the host's system language.
    fn screen_settings(&self) -> app_screens::settings::ScreenSettings {
        let mut screen = self.settings.screen();
        screen.locale = self.locale();
        screen
    }

    #[cfg(feature = "stories")]
    pub(crate) fn settings_story(&self) -> game_probe::story::SettingsStory {
        use crate::settings::Named;

        let settings = self.screen_settings();
        let sheet = self.features.settings_state();
        let choices = [
            ("locale", settings.locale.name()),
            ("fps-limit", settings.fps_limit.name()),
            ("window-mode", settings.window_mode.name()),
            ("render-scale", settings.render_scale.name()),
            ("window-size", settings.window_size.name()),
            ("font-scale", settings.font_scale.name()),
            ("reduce-motion", settings.reduce_motion.name()),
        ];
        game_probe::story::SettingsStory {
            scale: Some(self.window.scale),
            screen: Some(self.features.screen.name().to_owned()),
            info: sheet.info.map(|info| info.name().to_owned()),
            master: Some(settings.master),
            music: Some(settings.music),
            effects: Some(settings.effects),
            muted: Some(settings.muted),
            mute_in_background: Some(settings.mute_in_background),
            full_control: Some(settings.full_control),
            auto_tap: Some(settings.auto_tap),
            auto_order: Some(settings.auto_order),
            auto_replacement: Some(settings.auto_replacement),
            collect_crash_reports: Some(settings.collect_crash_reports),
            collect_gameplay_logs: Some(settings.collect_gameplay_logs),
            colourblind: Some(settings.colourblind),
            fps_monitor: Some(settings.fps_monitor),
            enhanced_available: Some(!sheet.enhanced_unavailable),
            graphics: Some(settings.graphics.name()),
            input: self.settings.input.clone(),
            choices: choices
                .into_iter()
                .map(|(key, value)| (key.to_owned(), value))
                .collect(),
        }
    }

    pub(super) fn with_mounted_inputs<T>(
        &mut self,
        placement_scene: Option<&PlacementScene>,
        build: impl FnOnce(&mut Features, ViewInputs<'_>) -> T,
    ) -> T {
        let sheet = self.features.sheet;
        let window = self.layout_window();
        let view = self.show.latest().map(|update| &update.view);
        let played = self.show.shown().map(|update| &update.view);
        let profile = self.show.table().profile();
        let log_panel = self.open_log_panel();
        // The features are lent to `build` below, so the hud reads a copy of the modal's choices,
        // and the room, taken out of the features until `build` returns.
        let proposing = self.features.prompts.proposing().cloned();
        let room = std::mem::take(&mut self.features.room);
        let hud = HudIn {
            data: self.show.table().data(),
            window,
            profile,
            view,
            played,
            turn: self.features.steps().turn,
            badges: self.features.shown_badges,
            pager: self.show.table().layout().pager.as_ref(),
            prompt: None,
            proposing: proposing.as_ref(),
            responding: self.features.prompts.responding(),
            browser_hidden: self.features.prompts.browser_hidden(),
            stops: vellum_protocol::StopsSetting {
                full_control: self.settings.full_control || self.full_control_held(),
                ..self.settings.stops
            },
            full_control_held: self.full_control_held(),
            sheet,
            faces: Some(self.show.faces().list()),
            viewing: self.features.viewer().open(),
            revealed: &[],
            carried: self.carried_item(),
            spinning: self.opening_spinning(),
            placement_scene,
            log_panel,
            inspector_panel: self.layer.float_rect(kit_ui::element::floats::INSPECTOR),
            fields: self.layer.fields(),
            font_scale: self.settings.font_scale.factor(),
            log_open: self.features.game_log_open(),
            words: &self.words,
            room: &room,
        };
        let feature_inputs = ViewInputs {
            explaining: self.probe.is_some(),
            mac: self.mac(),
            handheld: self.handheld(),
            profile,
            screen: self.features.screen,
            window,
            view,
            session: self.session,
            fields: self.layer.fields(),
            layer: &self.layer,
            hud: &hud,
            input: &self.settings.input,
            faces: self.show.faces().list(),
            game_over: view.is_some_and(|view| matches!(view.status, Status::Over { .. })),
            settings: self.screen_settings(),
            data: self.show.table().data(),
            start: None,
        };
        let output = build(&mut self.features, feature_inputs);
        self.features.room = room;
        output
    }

    /// Everything the screen functions read, from what the client holds now.
    pub(in crate::client) fn screen_in(&self) -> ScreenIn<'_> {
        ScreenIn {
            data: self.show.table().data(),
            screen: self.features.screen,
            window: self.layout_window(),
            profile: self.show.table().profile(),
            view: self.show.latest().map(|update| &update.view),
            played: self.show.shown().map(|update| &update.view),
            turn: self.features.steps().turn,
            badges: self.features.shown_badges,
            pager: self.show.table().layout().pager.as_ref(),
            // When the opponent won, the first spin holds back the result and any new decision.
            prompt: self
                .features
                .prompts
                .current()
                .filter(|_| !self.opening_spinning()),
            proposing: self.features.prompts.proposing(),
            responding: self.features.prompts.responding(),
            browser_hidden: self.features.prompts.browser_hidden(),
            full_control: self.settings.full_control,
            full_control_held: self.full_control_held(),
            stops: self.settings.stops,
            sheet: self.features.sheet,
            fields: self.layer.fields(),
            faces: Some(self.show.faces().list()),
            viewing: self.features.viewer().open(),
            revealed: self.features.viewer().revealed(),
            carried: self.carried_item(),
            spinning: self.opening_spinning(),
            placement_scene: None,
            log_panel: self.open_log_panel(),
            inspector_panel: self.layer.float_rect(kit_ui::element::floats::INSPECTOR),
            font_scale: self.settings.font_scale.factor(),
            log_open: self.features.game_log_open(),
            words: &self.words,
            room: &self.features.room,
        }
    }

    fn open_log_panel(&self) -> Option<kit_base::geometry::Rect> {
        let view = self.show.latest().map(|update| &update.view)?;
        game_hud::hud::log::Layout::open_column_panel(
            self.show.table().profile(),
            self.layout_window(),
            self.features.game_log_open(),
            self.features.game_log_has_entries(),
            view.shared.is_some(),
        )
    }

    fn opening_spinning(&self) -> bool {
        self.features
            .opening
            .spinning(self.features.bug().table_time(self.now))
    }
}
