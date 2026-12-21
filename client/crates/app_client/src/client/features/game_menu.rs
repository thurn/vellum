//! How the client mounts the game menu: what its card reads, and what its concession and its requests to open Settings or the bug report do.

use app_screens::screens::Sheet;
use app_screens::screens::game_menu::{self, GameMenu};
use kit_base::data::profiles::SizeClass;

use super::{Element, Features, Mounted, ViewInputs};
use crate::client::{Client, SessionCommand};

impl Mounted for GameMenu {
    fn mounted_view<'a>(features: &'a mut Features, inputs: ViewInputs<'_>) -> Option<&'a Element> {
        let version = features.update_notice.version;
        let commit = features.settings_state().short_commit();
        Some(features.slot::<Self>().view(game_menu::Inputs {
            window: inputs.window,
            words: inputs.hud.words.clone(),
            compact: inputs.profile.size_class() == SizeClass::Compact,
            game_over: inputs.game_over,
            version,
            commit,
        }))
    }

    fn command(client: &mut Client, command: Self::Command) {
        match command {
            game_menu::Command::Concede => {
                if let Some(session) = client.session {
                    client.commands.push_back(SessionCommand::Concede(session));
                }
            }
        }
    }

    fn request(client: &mut Client, request: Self::Request) -> bool {
        match request {
            game_menu::Request::Open => client.change_sheet(Some(Sheet::GameMenu)),
            game_menu::Request::Close => client.change_sheet(None),
            game_menu::Request::Settings => client.change_sheet(Some(Sheet::Settings)),
            game_menu::Request::ReportBug => client.change_sheet(Some(Sheet::BugReport)),
            game_menu::Request::FocusFirst => {
                client.reset_menu_focus();
                true
            }
        }
    }
}
