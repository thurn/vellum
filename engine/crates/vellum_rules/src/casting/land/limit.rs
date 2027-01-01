//! Lands played under permissions that allow a number of cards between them, as "you may play one of
//! those cards" does.
//!
//! Implements: none. A permission to play cards is the casting module's (see CR 601.3).

use crate::casting::start::permission_met;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{Permitted, State};
use crate::table::GameTable;

/// Whether the permission `p` lets `player` play a land card now, whatever the card is.
#[inline]
pub(super) fn lets_play<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    p: &Permitted<L>,
) -> bool {
    p.terms.plays_land()
        && p.terms.player == player
        && p.terms.available_on(s.turn())
        && permission_met(s, t, p)
}

/// The permission of an effect that `player` plays the land in `slot` under, if one lets them. The
/// player would rather not use up a permission that allows a number of cards
/// ([`vellum_card::CastTerms::max_casts`]), so one with no limit goes first, as it does for a spell.
#[cold]
#[inline(never)]
pub(super) fn relied_on<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
) -> Option<Permitted<L>> {
    let mut fitting =
        (s.cast_permissions()).filter(|p| p.card.slot == slot && lets_play(s, t, player, p));
    let first = fitting.next()?;
    if first.terms.limit().is_none() {
        return Some(first);
    }
    fitting.find(|p| p.terms.limit().is_none()).or(Some(first))
}

/// Counts the land in `slot`, a card in exile that `player` is about to play, against the limit of the
/// permission they play it under ([`relied_on`]), if it has one.
#[cold]
#[inline(never)]
pub(super) fn use_up<L: Layout>(s: &mut State<L>, t: &GameTable, player: Seat, slot: L::Slot) {
    if let Some(limit) = relied_on(s, t, player, slot).and_then(|p| p.terms.limit()) {
        s.use_up_cast_limit(limit, Some(s.object_ref(slot)));
    }
}
