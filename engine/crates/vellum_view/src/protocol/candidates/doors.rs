//! The label of unlocking a door of a Room.

use vellum_engine::{Decision, GameTable, Layout, Observation, Opt};
use vellum_messages::Msg;

use super::super::face_name;
use super::card_label;

/// What unlocking a door is called where the player can unlock either door of the Room: the name
/// of the half. Unlocking the only one is "Unlock".
pub(crate) fn door_label<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    d: &Decision<L>,
    o: Opt<L>,
) -> Option<Msg> {
    let Opt::Unlock { slot, door } = o else {
        return None;
    };
    let other = Opt::Unlock {
        slot,
        door: door.other(),
    };
    let either = d.candidates.options().any(|option| option == other);
    either.then(|| card_label(face_name(t, obs, slot, door.face())))
}
