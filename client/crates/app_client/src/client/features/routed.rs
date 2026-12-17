//! The features with no placement of their own, which the client only routes messages to: the
//! phase stops row, the full-control toggle, the pile viewer and the debug console. Each one's
//! requests become calls on the client.

use game_hud::hud::full_control::FullControl;
use game_hud::hud::steps::{self, StepRow};
use game_hud::hud::viewer::{self, Viewer};

use super::Mounted;
use crate::client::Client;

impl Mounted for StepRow {
    fn command(_: &mut Client, command: Self::Command) {
        match command {}
    }

    fn request(client: &mut Client, request: Self::Request) -> bool {
        if let steps::Message::Toggle { step, theirs } = request {
            client.toggle_stop(step, theirs);
        }
        true
    }
}

impl Mounted for FullControl {
    fn command(_: &mut Client, command: Self::Command) {
        match command {}
    }

    fn request(_: &mut Client, request: Self::Request) -> bool {
        match request {}
    }
}

impl Mounted for Viewer {
    fn command(_: &mut Client, command: Self::Command) {
        match command {}
    }

    fn request(client: &mut Client, request: Self::Request) -> bool {
        match request {
            viewer::Request::Open(pile) => client.view(Some(pile)),
            viewer::Request::Close => client.view(None),
            viewer::Request::AcknowledgeSeenCards => client.acknowledge_seen_cards(),
            viewer::Request::DismissRevealed => client.dismiss_revealed(),
        }
        false
    }
}

impl Mounted for crate::client::console::Console {
    fn command(_: &mut Client, command: Self::Command) {
        match command {}
    }

    fn request(client: &mut Client, request: Self::Request) -> bool {
        client.console_request(request)
    }
}
