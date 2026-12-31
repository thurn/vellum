//! A card's own permission to be cast from a graveyard, which an ability it was granted gives it
//! ([`vellum_card::Ability::cast_this_from_graveyard_paying`]), as an ability sticker does.
//!
//! Implements: none. The rules on casting from a graveyard belong to the module above.

use vellum_card::AddedGrant;

use crate::bitboard::Bitboard;
use crate::continuous::rule_change;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::State;
use crate::table::GameTable;

/// Whether an ability that the card in `slot`, in a graveyard, has been granted asks what `grant`
/// does. Only a sticker grants one, so a game with no sticker sheets pays one test.
#[inline]
pub(in crate::casting) fn has<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    grant: AddedGrant,
) -> bool {
    s.has_sheets()
        && (s.card_grants(t, slot))
            .any(|given| given.ability(t).cast_this_from_graveyard() == Some(grant.parts))
}

/// The cards in `player`'s graveyard that such an ability may let them cast.
#[cold]
#[inline(never)]
pub(in crate::casting) fn sources<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
) -> Bitboard<L::Slot> {
    rule_change::graveyard_to_play(s, t, player).filter(|slot| {
        (s.card_grants(t, slot)).any(|given| given.ability(t).cast_this_from_graveyard().is_some())
    })
}
