//! How the client mounts the game menu: what its card reads, and what its concession, Choose for
//! me and its requests to open Settings or the bug report do.

use app_screens::screens::Sheet;
use app_screens::screens::game_menu::{self, GameMenu};
use kit_base::data::profiles::SizeClass;

use super::{Element, Features, Mounted, ViewInputs};
use crate::client::{Client, SessionCommand};

impl Mounted for GameMenu {
    fn mounted_view<'a>(features: &'a mut Features, inputs: ViewInputs<'_>) -> Option<&'a Element> {
        let commit = features.settings_state().short_commit();
        Some(features.slot::<Self>().view(game_menu::Inputs {
            window: inputs.window,
            words: inputs.hud.words.clone(),
            compact: inputs.profile.size_class() == SizeClass::Compact,
            game_over: inputs.game_over,
            can_delegate: inputs.can_delegate,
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
            game_menu::Command::Delegate => {
                // The decision the prompt answers, so that a stale press is refused by the
                // session instead of answering a newer decision.
                if let Some(decision) = client.open_decision().map(|decision| decision.id) {
                    client
                        .commands
                        .push_back(SessionCommand::Delegate(decision));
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
