//! Casting a commander from the command zone, and the commander tax.
//!
//! Implements: CR 903.8
//!
//! By [CR 903.8], "A player may cast a commander they own from the command zone. A commander
//! cast from the command zone costs an additional {2} for each previous time the player casting
//! it has cast it from the command zone that game." The cast is a plain one from another zone,
//! like a cast under a permission from exile, and the tax is generic mana added where the
//! total cost is found (CR 601.2f). The cast is counted as it becomes cast (CR 601.2i), so a
//! cast that never finishes adds nothing.
//!
//! [CR 903.8]: https://yawgatog.com/resources/magic-rules/#R9038

use super::steps::top;
use crate::bitboard::Bitboard;
use crate::continuous::layers;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::Sink;
use crate::state::State;
use crate::table::{Capability, GameTable};

/// The commanders `player` owns in the command zone, which they may cast from there. Out of
/// line: only a game with a card in the command zone comes here.
#[cold]
#[inline(never)]
pub(super) fn sources<L: Layout>(s: &State<L>, player: Seat) -> Bitboard<L::Slot> {
    s.command_zone() & s.commanders_of(player)
}

/// Whether `player` may cast the card in `slot` from the command zone: a commander there
/// that they own.
#[inline]
pub(super) fn castable<L: Layout>(s: &State<L>, player: Seat, slot: L::Slot) -> bool {
    s.in_command_zone(slot) && s.is_commander(slot) && s.object(slot).owner() == Some(player)
}

/// The commander tax on the commander in `slot`: {2} for each time it has been cast from the
/// command zone before.
#[inline]
pub(super) fn tax<L: Layout>(s: &State<L>, slot: L::Slot) -> u64 {
    2 * u64::from(s.casts(slot))
}

/// Counts the cast of the spell on top of the stack, a commander just cast from the command zone.
/// In a game where a static ability may read the count, the layer results are refreshed for what
/// triggers on the cast.
#[cold]
#[inline(never)]
pub(super) fn count_cast<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
) -> Result<(), Full> {
    let Some(spell) = top(s).object() else {
        return Ok(());
    };
    s.count_commander_cast(t, spell.slot);
    if t.can(Capability::CountsCommanderCasts) {
        layers::refresh(s, t, sink)?;
    }
    Ok(())
}
