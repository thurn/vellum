//! The AI effort the start screen offers: the level the player chose, kept in the settings,
//! and the level calibration measured for this machine, which is the default until the player
//! moves the effort slider. Calibration never overwrites the player's own level.

use app_screens::screens::start;

use super::{Client, Request};

impl Client {
    /// Takes calibration's result: the level a decision takes about four seconds at on this
    /// processor, and the processor's brand and core count, which a later launch compares with
    /// its own to tell whether to calibrate again. The result is saved, and the start screen
    /// shows it unless the player has chosen a level of their own.
    pub(super) fn take_calibration(&mut self, level: u8, brand: String, cores: u32) {
        self.settings.calibrated_effort = Some(level);
        self.settings.calibrated_brand = Some(brand);
        self.settings.calibrated_cores = Some(cores);
        self.requests
            .push_back(Request::SaveSettings(self.settings.clone()));
        self.show_saved_effort();
        self.show_screen();
    }

    /// Saves `level` as the player's own effort, set with the start screen's slider.
    pub(super) fn save_own_effort(&mut self, level: u8) {
        if self.settings.effort == Some(level) {
            return;
        }
        self.settings.effort = Some(level);
        self.requests
            .push_back(Request::SaveSettings(self.settings.clone()));
    }

    /// Saves the name typed in the name field of the player's own seat in a room. An empty name is no name.
    pub(super) fn save_name(&mut self, name: String) {
        let name = Some(name).filter(|name| !name.is_empty());
        if self.settings.name == name {
            return;
        }
        self.settings.name = name;
        self.requests
            .push_back(Request::SaveSettings(self.settings.clone()));
    }

    /// Gives the start screen the effort levels the settings hold.
    pub(super) fn show_saved_effort(&mut self) {
        // A saved name always wins over the operating system's.
        let name = self
            .settings
            .name
            .clone()
            .or_else(|| self.features.system_name.clone());
        self.layer.set_field(
            start::NAME,
            kit_ui::widgets::FieldState {
                text: name.clone().unwrap_or_default(),
                ..self.layer.field(start::NAME)
            },
        );
        self.update_start(&start::Message::SavedName(name));
        self.update_start(&start::Message::SavedEffort {
            own: self.settings.effort,
            calibrated: self.settings.calibrated_effort,
        });
    }
}
