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

/// Counts the land in `slot`, a card in exile that `player` is about to play, against the limit of the
/// permission they play it under ([`vellum_card::CastTerms::max_casts`]). A permission with no
/// limit is used first, as it is for a spell.
#[cold]
#[inline(never)]
pub(super) fn use_up<L: Layout>(s: &mut State<L>, t: &GameTable, player: Seat, slot: L::Slot) {
    let mut limits = (s.cast_permissions())
        .filter(|p| p.card.slot == slot && lets_play(s, t, player, p))
        .map(|p| p.terms.limit());
    let Some(Some(limit)) = limits.next() else {
        return;
    };
    if limits.any(|other| other.is_none()) {
        return;
    }
    drop(limits);
    s.use_up_cast_limit(limit, Some(s.object_ref(slot)));
}
