//! How the client mounts the Settings card, on the main menu and over a game: what its view reads, and what its requests to open,
//! close and change settings do.

use std::sync::Arc;

use app_screens::screens::settings::{self, SettingsSheet};
use app_screens::screens::{Screen, Sheet};
use kit_ui::element::Element;

use super::{Features, Mounted, ViewInputs};
use crate::client::Client;

impl Mounted for SettingsSheet {
    fn mounted_view<'a>(features: &'a mut Features, inputs: ViewInputs<'_>) -> Option<&'a Element> {
        let input_section = features.input_section.clone();
        Some(features.slot::<Self>().view(settings::Inputs {
            screen: inputs.screen,
            window: inputs.window,
            words: inputs.hud.words.clone(),
            settings: inputs.settings,
            layout: settings::Layout::new(inputs.profile),
            data: Arc::clone(inputs.data),
            input: inputs.input.clone(),
            input_section,
            mac: inputs.mac,
            handheld: inputs.handheld,
        }))
    }

    fn command(_: &mut Client, command: Self::Command) {
        match command {}
    }

    fn request(client: &mut Client, request: Self::Request) -> bool {
        match request {
            settings::Request::Open => client.change_sheet(Some(Sheet::Settings)),
            // In a game, Settings open from the game menu and close back to it.
            settings::Request::Close if client.features.screen == Screen::Game => {
                client.change_sheet(Some(Sheet::GameMenu))
            }
            settings::Request::Close => client.change_sheet(None),
            settings::Request::Change(setting) => {
                client.set(setting);
                true
            }
            settings::Request::Bind { action, device } => client.press_input_cell(action, device),
            settings::Request::ResetInput => client.reset_input_bindings(),
            settings::Request::PrivacyPolicy => {
                client.open_privacy_policy();
                false
            }
        }
    }
}
