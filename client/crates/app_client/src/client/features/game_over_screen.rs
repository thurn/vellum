//! How the client mounts the game-over screen: what its result reads, and what leaving the
//! table does.

use app_screens::screens::Screen;
use app_screens::screens::start::{self, StartScreen};
use game_hud::screens::game_over::{self, GameOver};
use kit_ui::element::Element;
use vellum_protocol::match_play::SideboardReply;

use super::{Features, Mounted, ViewInputs, update};
use crate::client::{Client, SessionCommand};

impl Client {
    pub(in crate::client) fn take_sideboard_reply(&mut self, reply: SideboardReply) {
        if update::<GameOver>(self, &game_over::Message::Submission(reply)) {
            self.show_screen();
        }
    }
}

impl Mounted for GameOver {
    fn mounted_view<'a>(features: &'a mut Features, inputs: ViewInputs<'_>) -> Option<&'a Element> {
        let result_intro = features.result_intro.holds_editor(inputs.view);
        let slot = features.slot::<Self>();
        if let Some(view) = inputs.view.and_then(|v| v.match_view.as_ref()) {
            slot.update(&game_over::Message::Match(Box::new(view.clone())));
        }
        let inputs = game_over::Inputs::new(
            inputs.profile,
            inputs.view,
            inputs.faces,
            inputs.hud.words,
            inputs.hud.room,
            result_intro,
        )?;
        Some(slot.view(inputs))
    }

    fn command(client: &mut Client, command: Self::Command) {
        match command {
            game_over::Command::SubmitSideboard(request) => {
                client
                    .commands
                    .push_back(SessionCommand::SubmitSideboard(request));
            }
            game_over::Command::Leave => {
                if let Some(session) = client.session {
                    client.commands.push_back(SessionCommand::Concede(session));
                }
            }
        }
    }

    fn request(client: &mut Client, _: Self::Request) -> bool {
        update::<StartScreen>(client, &start::Message::Open(Screen::Start))
    }
}
