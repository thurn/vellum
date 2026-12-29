//! Whether an activation can untap its source or act on the permanent that granted the ability,
//! as its cost says.
//!
//! Implements: none. Reads the cost for the checks of CR 602.5.

use crate::bitboard::Bitboard;
use crate::card::{Ability, CostAction, CostPart, ObjectAbility};
use crate::casting::steps::granter;
use crate::continuous::rule_change;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::State;
use crate::table::{Capability, GameTable};

use super::super::granter_spent;
use super::spent_by_cost;

/// Whether the permanent that granted `a` is there for a cost of `player`'s that exiles,
/// taps, sacrifices or unattaches it ([`CostPart::Granter`]), attached to something for an
/// unattach, and untapped for a tap (see [CR 118.3]): "a
/// permanent that's already tapped can't be tapped to pay a cost." To sacrifice it, `player` must
/// control it (see CR 701.21a), and it must be one that can be sacrificed. An object that has the ability from anything else has
/// no such permanent. `true` where the cost has no such part.
///
/// [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183
#[inline]
pub(super) fn granter_payable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    ability: ObjectAbility,
    a: &Ability,
) -> bool {
    // The words are read only for a cost with such a part, which few have.
    if a.cost().unattach_from_source().is_some()
        && !crate::casting::parts::unattach_from_source::payable(
            s,
            t,
            player,
            slot,
            a,
            s.ability_words(t, slot, ability),
        )
    {
        return false;
    }
    !t.can(Capability::ReadsGranter)
        || !a.cost().takes_granter()
        || granter(s, t, slot, ability, a).is_some_and(|granter| {
            let does = |action| a.cost().parts().contains(&CostPart::Granter(action));
            let slot = granter.slot;
            if (does(CostAction::Tap) && s.object(slot).is_tapped())
                || (does(CostAction::Unattach) && s.object(slot).attachment().is_none())
            {
                return false;
            }
            !does(CostAction::Sacrifice)
                || (s.controller(slot) == player
                    && !rule_change::cant_sacrifice_to_pay(s, t, player, slot))
        })
}

/// [`spent_by_cost`] with the permanent that granted `a`, where its cost takes it: what the
/// payment itself keeps from the mana (`spent_by_entry`).
#[inline]
pub(super) fn spent_with_granter<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    ability: ObjectAbility,
    a: &Ability,
) -> Bitboard<L::Slot> {
    let mut spent = spent_by_cost(s, t, slot, a);
    if t.can(Capability::ReadsGranter)
        && a.cost().takes_granter()
        && let Some(granter) = granter(s, t, slot, ability, a)
        && granter_spent(s, t, granter.slot, a)
    {
        spent.insert(granter.slot);
    }
    spent
}

/// Whether the source in `slot` can be untapped to pay a {Q} (see [CR 107.6]): "A permanent that's
/// already untapped can't be untapped again to pay the cost. A creature's activated ability
/// with the untap symbol in its activation cost can't be activated unless the creature has
/// been under its controller's control continuously since their most recent turn began." Haste
/// lifts that, as it does for {T} (see CR 702.10c). Out of line: only an ability with {Q} asks.
///
/// [CR 107.6]: https://yawgatog.com/resources/magic-rules/#R1076
#[cold]
#[inline(never)]
pub(super) fn can_untap<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    let o = s.object(slot);
    o.is_tapped()
        && !crate::continuous::rule_change::too_new_to_tap(s, t, slot, s.derived(slot))
        && !crate::continuous::rule_change::cant_untap(s, t, slot)
        && (!crate::continuous::rule_change::permanent_cant_remove_counters(
            s,
            t,
            slot,
            vellum_card::CounterKind::Stun,
        ) || s.counters_of(slot, vellum_card::CounterKind::Stun) == L::Count::default())
}
