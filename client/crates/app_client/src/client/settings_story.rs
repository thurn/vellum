//! Capture and playback of the editable Settings sheet.

use std::sync::Arc;

use app_screens::screens::{
    Screen,
    settings::{self, BindingTarget, InputSectionState, SettingsSheet},
};
use app_screens::settings::{ScreenSettings, Settings};
#[cfg(feature = "stories")]
use game_probe::story::InputEdit;
use game_probe::story::SettingsStory;
use game_table::profiles::Profile;
use game_table::settings::Platform;
use kit_base::{data::Data, geometry::Window};
use kit_scene::{Feature, rebinds::Rebinds};
use kit_ui::element::Element;

#[cfg(feature = "stories")]
use super::Client;
use super::input_section::binding_conflict;

// Both directions use the same fields. Constructing ScreenSettings in full makes a new control a
// compile error until it has a place in the story.
macro_rules! controls {
    ($($field:ident),* $(,)?) => {
        #[cfg(feature = "stories")]
        fn capture(settings: ScreenSettings) -> SettingsStory {
            SettingsStory {
                $($field: Some(settings.$field),)*
                ..SettingsStory::default()
            }
        }

        fn screen_settings(input: &SettingsStory) -> ScreenSettings {
            let defaults = Settings::default().screen();
            ScreenSettings {
                $($field: input.$field.unwrap_or(defaults.$field),)*
            }
        }
    };
}

controls! {
    master, music, effects, muted, mute_in_background, full_control, auto_tap, auto_order,
    auto_replacement, collect_crash_reports, collect_gameplay_logs, colourblind, fps_monitor,
    always_relay, graphics, locale, fps_limit, window_mode, render_scale, window_size, font_scale,
    reduce_motion,
}

#[cfg(feature = "stories")]
impl Client {
    pub(crate) fn settings_story(&self) -> SettingsStory {
        let sheet = self.features.settings_state();
        let mut story = capture(self.screen_settings());
        story.scale = Some(self.window.scale);
        story.screen = Some(self.features.screen.name().to_owned());
        story.info = sheet.info.map(|info| info.name().to_owned());
        story.enhanced_available = Some(!sheet.enhanced_unavailable);
        story.input = self.settings.input.clone();
        story.host = Some(self.platform);
        let edit = |target: &BindingTarget, conflict| InputEdit {
            action: target.action.clone(),
            device: target.device,
            conflict,
        };
        story.edit = match &self.features.input_section {
            InputSectionState::Capturing(target) => Some(edit(target, None)),
            InputSectionState::Conflict {
                target, binding, ..
            } => Some(edit(target, Some(binding.clone()))),
            InputSectionState::Idle
            | InputSectionState::Saved { .. }
            | InputSectionState::Reset(_) => None,
        };
        story
    }
}

/// Draws an authored settings story using the registered settings feature's view function.
#[must_use]
pub fn settings_element(input: &SettingsStory, window: Window, data: &Arc<Data>) -> Element {
    settings_element_with_words(input, window, data, game_table::words::english())
}

/// Reads the interface font scale recorded in a settings story.
#[must_use]
pub fn settings_story_font_scale(input: &SettingsStory) -> crate::settings::FontScale {
    screen_settings(input).font_scale
}

/// Draws an authored settings story formatting its labels with `words`.
#[must_use]
pub fn settings_element_with_words(
    input: &SettingsStory,
    window: Window,
    data: &Arc<Data>,
    words: game_table::words::Words,
) -> Element {
    let screen = Screen::ALL
        .into_iter()
        .find(|screen| Some(screen.name()) == input.screen.as_deref())
        .unwrap_or(Screen::Game);
    let platform = input.host.unwrap_or_default();
    let mac = platform == Platform::Mac;
    let input_section = input
        .edit
        .as_ref()
        .map_or_else(InputSectionState::default, |edit| {
            let target = BindingTarget {
                action: edit.action.clone(),
                device: edit.device,
            };
            let Some(binding) = &edit.conflict else {
                return InputSectionState::Capturing(target);
            };
            let bindings = Rebinds::borrow(&data.input.actions, &input.input);
            binding_conflict(&bindings, &target, binding, &words, mac).unwrap_or_default()
        });
    SettingsSheet::view(
        &settings::State {
            dropdown: None,
            enhanced_unavailable: input.enhanced_available == Some(false),
            info: input.info.as_deref().and_then(settings::Info::from_name),
            build: None,
        },
        settings::Inputs {
            window,
            words,
            screen,
            settings: screen_settings(input),
            layout: settings::Layout::new(Profile::for_window(&data.profiles, window)),
            data: Arc::clone(data),
            input: input.input.clone(),
            input_section,
            mac,
            handheld: platform == Platform::Handheld,
        },
    )
}
