//! Whose spells a permanent's change to spell costs is for.
//!
//! Implements: none. Reads the players a spell-cost rule change names.

use vellum_card::Players;

use crate::filter;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::State;

/// Whether `players`, those a rule change of the permanent in `slot` names, has `player`, with
/// `controller` the permanent's: "you" and "each opponent" are read for the controller, and
/// "enchanted player" of what the permanent is attached to now (see [CR 303.4b]): "The object or
/// player an Aura is attached to is called enchanted."
///
/// [CR 303.4b]: https://yawgatog.com/resources/magic-rules/#R3034b
#[inline]
pub(super) fn is_for_caster<L: Layout>(
    s: &State<L>,
    slot: L::Slot,
    players: &Players,
    player: Seat,
    controller: Seat,
) -> bool {
    if matches!(players, Players::Enchanted) {
        s.object(slot).enchanted_player() == Some(player)
    } else {
        filter::is_for(players, player, controller)
    }
}
