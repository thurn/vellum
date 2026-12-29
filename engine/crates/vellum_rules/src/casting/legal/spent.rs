//! What an ability's cost takes that can't also pay for its mana.
//!
//! Implements: none. Reads the cost for the checks of CR 601.2g.

use crate::bitboard::Bitboard;
use crate::card::{Ability, CostAction, CostPart, ZoneSet};
use crate::layout::Layout;
use crate::mana::Paying;
use crate::state::State;
use crate::table::{Capability, GameTable};

use super::super::reduced::moves_itself;

/// The objects that pay for an ability with themselves, and so cannot also pay for its mana:
/// a permanent its cost taps or untaps, or a card it exiles from a graveyard or discards from a
/// hand. A permanent the cost only sacrifices or exiles can be tapped for that ability's mana
/// first, since the mana abilities are activated before the cost is paid (see CR 601.2g). It is
/// here only where a mana ability of its own would move it ([`moves_itself`]); what another
/// permanent's mana ability may not take is [`spare_moved`]'s.
pub(in crate::casting) fn spent_by_cost<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    a: &Ability,
) -> Bitboard<L::Slot> {
    let mut b = Bitboard::EMPTY;
    // An untapped source pays no mana for the ability whose {Q} untapped it: its mana
    // abilities are activated before the cost is paid (see CR 601.2g).
    let cost = a.cost();
    let taken = cost.does(CostAction::Tap)
        || cost.does(CostAction::Discard)
        || cost.untaps()
        || (cost.does(CostAction::Exile) && a.zones() != ZoneSet::BATTLEFIELD)
        || (moves_permanent(a) && moves_itself(s, t, slot));
    if taken {
        b.insert(slot);
    }
    b
}

/// Whether the permanent in `granter`, which granted `a` and which its cost takes, pays no mana
/// for it: the cost taps it, or a mana ability of its own would move it.
pub(in crate::casting) fn granter_spent<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    granter: L::Slot,
    a: &Ability,
) -> bool {
    a.cost()
        .parts()
        .contains(&CostPart::Granter(CostAction::Tap))
        || moves_itself(s, t, granter)
}

/// Whether the cost of `a` sacrifices or exiles the permanent it is on, or puts it into a library.
fn moves_permanent(a: &Ability) -> bool {
    a.cost().does(CostAction::Sacrifice)
        || (a.cost().does(CostAction::Exile) && a.zones() == ZoneSet::BATTLEFIELD)
        || a.cost().does(CostAction::Bottom)
}

/// `paying`, a payment for activating `a` on the permanent in `slot`, in which no mana ability
/// takes what the cost still has to sacrifice, exile or unattach: that permanent, or the one that
/// `granted` the ability ([`CostPart::Granter`]), or both for an unattach. Each must be there when the cost is paid
/// (see CR 601.2h). Only an outlet takes another permanent, so a game without one reads nothing.
#[inline]
pub(crate) fn spare_moved<L: Layout>(
    paying: Paying<L>,
    t: &GameTable,
    slot: L::Slot,
    a: &Ability,
    granted: Option<L::Slot>,
) -> Paying<L> {
    if !t.can(Capability::PricedMana) {
        return paying;
    }
    spare(paying, slot, a, granted)
}

#[cold]
#[inline(never)]
fn spare<L: Layout>(
    paying: Paying<L>,
    slot: L::Slot,
    a: &Ability,
    granted: Option<L::Slot>,
) -> Paying<L> {
    let parts = a.cost().parts();
    // An Equipment is unattached from the permanent it is on, so both must still be there.
    let unattaches =
        parts.contains(&CostPart::unattach_granter()) || a.cost().unattach_from_source().is_some();
    let source = (moves_permanent(a) || unattaches).then_some(slot);
    let moved = granted.filter(|_| {
        unattaches
            || parts.iter().any(|part| {
                matches!(
                    part,
                    CostPart::Granter(CostAction::Sacrifice | CostAction::Exile)
                )
            })
    });
    match source.or(moved) {
        Some(first) => paying.sparing(first, moved.unwrap_or(first)),
        None => paying,
    }
}
