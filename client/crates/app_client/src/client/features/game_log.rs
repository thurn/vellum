//! How the client mounts the game log: the table layout its view reads, and what its request to
//! dismiss the open sheet does.

use game_hud::hud::log::{self, GameLog};
use kit_ui::element::Element;

use super::{Features, Mounted, SlotOwner, ViewInputs};
use crate::client::Client;

impl Mounted for GameLog {
    fn mounted_view<'a>(features: &'a mut Features, inputs: ViewInputs<'_>) -> Option<&'a Element> {
        let view = inputs.view?;
        let slot = Self::slot_mut(&mut features.slots);
        let layout = log::Layout::for_table(
            inputs.profile,
            inputs.window,
            slot.state().open,
            view.shared.is_some(),
        )?;
        Some(slot.view(log::Inputs {
            layout,
            history: &features.log_history,
            words: inputs.hud.words,
        }))
    }

    fn command(_: &mut Client, command: Self::Command) {
        match command {}
    }

    fn request(client: &mut Client, request: Self::Request) -> bool {
        match request {
            log::Request::DismissSheet => {
                if client.features.game_log_open()
                    && matches!(
                        client.show.table().profile().size_class(),
                        kit_base::data::profiles::SizeClass::Compact
                    )
                {
                    client
                        .features
                        .inspect(&game_hud::hud::inspector::Message::Pin(None));
                }
                client.features.sheet.is_some() && client.change_sheet(None)
            }
        }
    }
}
