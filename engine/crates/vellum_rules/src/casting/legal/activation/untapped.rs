//! Whether an activation can untap its source or act on the permanent that granted the ability,
//! as its cost says.
//!
//! Implements: none. Reads the cost for the checks of CR 602.5.

use crate::bitboard::Bitboard;
use crate::card::{Ability, CostAction, CostPart, Keywords, ObjectAbility, Types};
use crate::casting::steps::granter;
use crate::layout::Layout;
use crate::state::State;
use crate::table::{Capability, GameTable};

use super::spent_by_cost;

/// Whether the permanent that granted `a` is there for a cost that exiles or taps it
/// ([`CostPart::Granter`]), and untapped for a tap (see [CR 118.3]): "a permanent that's already
/// tapped can't be tapped to pay a cost." An object that has the ability from anything else has
/// no such permanent. `true` where the cost has no such part.
///
/// [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183
#[inline]
pub(super) fn granter_payable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    ability: ObjectAbility,
    a: &Ability,
) -> bool {
    !t.can(Capability::ReadsGranter)
        || !a.cost().takes_granter()
        || granter(s, t, slot, ability, a).is_some_and(|granter| {
            let taps = a
                .cost()
                .parts()
                .contains(&CostPart::Granter(CostAction::Tap));
            !(taps && s.object(granter.slot).is_tapped())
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
    let mut spent = spent_by_cost(slot, a);
    if t.can(Capability::ReadsGranter)
        && a.cost().takes_granter()
        && let Some(granter) = granter(s, t, slot, ability, a)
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
pub(super) fn can_untap<L: Layout>(s: &State<L>, slot: L::Slot) -> bool {
    let o = s.object(slot);
    o.is_tapped()
        && !(s.derived(slot).types.intersects(Types::CREATURE)
            && o.is_summoning_sick()
            && !s.derived(slot).keywords.contains(Keywords::HASTE))
}
