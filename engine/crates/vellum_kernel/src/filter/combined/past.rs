//! What a permanent did, or what happened to it, that the game keeps only because a card asks
//! ([`Filter::Past`](super::Filter::Past)).
//!
//! Implements: none. Reads what the stores of the kernel remember for a filter.

use vellum_card::PastFact;

use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::State;

/// Whether `fact` is true of the permanent in `slot`, with `you` as the player the filter is read
/// for. A fact about the source of the ability that asks is false here, because only a resolution
/// knows the source, but for what that source phased out: a target's reader passes the source as `x`
/// ([`object_as_x`](super::super::object_as_x)).
#[cold]
#[inline(never)]
pub(super) fn holds<L: Layout>(
    s: &State<L>,
    slot: L::Slot,
    (you, x): (Seat, u32),
    fact: PastFact,
) -> bool {
    match fact {
        PastFact::DealtDamageByThis
        | PastFact::DealtDamageToThisThisTurn
        | PastFact::TappedToPayForThis => false,
        PastFact::PhasedOutWithThis => s.was_phased_out_with(slot, x),
        PastFact::WasBlockedThisTurn => s.was_blocked_this_turn(s.object_ref(slot)),
        PastFact::AttackedDuringYourLastTurn => s.attacked_last_turn_of(slot, you),
        PastFact::AttackedDuringControllersLastTurn => {
            s.attacked_last_turn_of(slot, s.controller(slot))
        }
        PastFact::BlockedOrBecameBlockedSinceYourLastUpkeep => s.in_block_since_upkeep(slot, you),
    }
}
