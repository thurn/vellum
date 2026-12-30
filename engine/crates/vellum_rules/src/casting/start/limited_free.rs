//! A permission to cast a few of some cards without paying their mana costs, on a card that another
//! permission also lets its player cast.
//!
//! Implements: none. The parent module declares the rules of permissions.
//!
//! "You may play that card for as long as it remains exiled ... until end of turn, you may cast a
//! spell from among cards exiled with this enchantment without paying its mana cost" (Court of
//! Locthwain) gives one card both. [`super::permission`] finds the one with no limit, and the player
//! may still choose the other (see CR 118.9), which only that cast uses up.

use crate::card::FaceIx;
use crate::continuous::rule_change;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{Permitted, State};
use crate::table::GameTable;

use super::super::permit::allows_face;
use super::permission_met;

/// The permission that lets `player` cast the card in `slot` as `face` without paying its mana cost,
/// as one of a number of cards ([`vellum_card::CastTerms::up_to`]).
#[cold]
#[inline(never)]
pub(in crate::casting) fn limited_free<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: FaceIx,
) -> Option<Permitted<L>> {
    s.cast_permissions().find(|p| {
        p.card.slot == slot
            && p.terms.is_free()
            && p.terms.limit().is_some()
            && rule_change::may_use(s, t, player, p)
            && allows_face(s, t, &p.terms, slot, face)
            && p.terms.available_on(s.turn())
            && permission_met(s, t, p)
    })
}
