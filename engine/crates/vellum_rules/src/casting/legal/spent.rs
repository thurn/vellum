//! What an ability's cost takes that can't also pay for its mana.
//!
//! Implements: none. Reads the cost for the checks of CR 601.2g.

use crate::bitboard::Bitboard;
use crate::card::{Ability, CostAction};
use crate::ids::SlotId;

/// The objects that pay for an ability with themselves, and so cannot also pay for its mana:
/// a permanent, or a card its ability exiles from a graveyard or discards from a hand, which a mana
/// ability may not take first. A permanent with craft can tap for that ability's mana and then be exiled for it,
/// since the mana abilities are activated before the cost is paid (see CR 601.2g).
pub(in crate::casting) fn spent_by_cost<S: SlotId>(slot: S, a: &Ability) -> Bitboard<S> {
    let mut b = Bitboard::EMPTY;
    // An untapped source pays no mana for the ability whose {Q} untapped it: its mana
    // abilities are activated before the cost is paid (see CR 601.2g).
    if a.cost().taps_or_moves_itself()
        || a.exiles_permanent()
        || a.cost().untaps()
        || (a.cost().does(CostAction::Exile) && !a.is_craft())
    {
        b.insert(slot);
    }
    b
}
