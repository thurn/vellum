//! A permission for the top card of a graveyard alone, as "you may cast instant and sorcery spells
//! from the top of your graveyard" says ([`vellum_card::Governed::CastTopOfOwnGraveyardExiling`]).
//! The card on top is the one put there last (see CR 404.2). Its place is a condition on beginning
//! the cast only: the spell has left the graveyard once the cast has begun, so nothing asked while
//! it is cast looks for it there.
//!
//! Implements: none. A permission to cast is the casting module's (see CR 601.3).

use vellum_card::GraveyardCasts;

use crate::bitboard::Bitboard;
use crate::continuous::rule_change;
use crate::engine::collapse;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{RuleKind, State};
use crate::table::GameTable;

/// Whether a permission on `terms` lets `player` begin to cast the card in `slot`, as far as where
/// it lies goes.
pub(super) fn may_begin<L: Layout>(
    s: &State<L>,
    player: Seat,
    slot: L::Slot,
    terms: GraveyardCasts,
) -> bool {
    !terms.top_only || s.graveyard(player).last() == Some(&slot)
}

/// `cards` with one of each set of interchangeable objects, for the casts `player` is offered. While
/// a permission for the top card of their graveyard is in force, that card is not interchangeable
/// with a copy of it lower down, so it is kept beside whichever copy stands for the others.
pub(in crate::casting) fn collapsed<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    cards: Bitboard<L::Slot>,
) -> Bitboard<L::Slot> {
    if !t.rules_of(RuleKind::CastFromGraveyard).is_empty()
        && let Some(&top) = s.graveyard(player).last()
        && cards.contains(top)
        && (rule_change::permissions(s, t, player, RuleKind::CastFromGraveyard).iter())
            .any(|id| (t.rule(id).what.graveyard_casts()).is_some_and(|casts| casts.top_only))
    {
        let mut others = cards;
        others.remove(top);
        let mut kept = collapse(s, others);
        kept.insert(top);
        return kept;
    }
    collapse(s, cards)
}
