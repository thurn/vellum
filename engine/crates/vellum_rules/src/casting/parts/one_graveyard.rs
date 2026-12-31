//! A part of a cost paid with cards that are all in one graveyard
//! ([`CostAction::ExileFromOneGraveyard`](vellum_card::CostAction::ExileFromOneGraveyard)), as
//! "Exile two creature cards from a single graveyard" is. Whose graveyard is the payer's choice,
//! made by the first card they pick.
//!
//! Everything here is out of line and runs only for a cost with such a part.
//!
//! Implements: none. Counts the objects of a part the parent module declares.

use crate::bitboard::Bitboard;
use crate::layout::Layout;
use crate::state::State;

/// The cards of `able` in the graveyard that holds the card in `slot`, that one among them. A
/// card is in its owner's graveyard.
fn beside<L: Layout>(s: &State<L>, able: Bitboard<L::Slot>, slot: L::Slot) -> Bitboard<L::Slot> {
    let owner = s.object(slot).owner();
    able.filter(|other| s.object(other).owner() == owner)
}

/// Whether one graveyard holds `n` cards of `able` (see [CR 118.3]): "A player can't pay a cost
/// without having the necessary resources to pay it fully."
///
/// [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183
#[cold]
#[inline(never)]
pub(super) fn payable<L: Layout>(s: &State<L>, able: Bitboard<L::Slot>, n: u8) -> bool {
    able.any(|slot| s.each_token(beside(s, able, slot)).count() >= u64::from(n))
}

/// The cards of `able` that may be picked next, with `picked` taken already and `left` still to
/// pick, this one among them: once one is picked, those in its graveyard, and before that those
/// of each graveyard that holds enough. So no order of picks ends with the cost half paid.
#[cold]
#[inline(never)]
pub(super) fn next<L: Layout>(
    s: &State<L>,
    able: Bitboard<L::Slot>,
    picked: Bitboard<L::Slot>,
    left: u8,
) -> Bitboard<L::Slot> {
    match picked.min(|slot| slot) {
        Some(first) => beside(s, able, first) & !picked,
        None => able.filter(|slot| s.each_token(beside(s, able, slot)).count() >= u64::from(left)),
    }
}
