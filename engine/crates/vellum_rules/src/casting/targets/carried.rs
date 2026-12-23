//! Targets limited to what the player a triggered ability carries controls or owns.
//!
//! Implements: none. Narrows the candidates; the parent module owns the rules.

use crate::bitboard::Bitboard;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{State, Zone};

/// The members of `within` that `carried`, the player a triggered ability carries, controls,
/// or that are cards in their graveyard.
#[cold]
#[inline(never)]
pub(super) fn controlled_by_carried<L: Layout>(
    s: &State<L>,
    within: Bitboard<L::Slot>,
    carried: Option<Seat>,
) -> Bitboard<L::Slot> {
    match carried {
        // "From that player's graveyard" (see CR 404.1): the graveyard their cards go to,
        // which in the shared-deck format is the one both players share.
        Some(player) => {
            let graveyard = s.zone(vellum_kernel::state::ZoneKey::Of(player, Zone::Graveyard));
            (within & graveyard)
                | within
                    .filter(|slot| s.object(slot).on_battlefield() && s.controller(slot) == player)
        }
        None => Bitboard::EMPTY,
    }
}
