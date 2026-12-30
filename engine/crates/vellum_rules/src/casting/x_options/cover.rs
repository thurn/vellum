//! Whether a player's own resources, life and counters, cover what X takes of them.
//!
//! Implements: none. Reads the parts of a cost for the parent module.

use vellum_kernel::{Number as _, UnsignedNumber as _};

use crate::card::{Cost, CostPart};
use crate::casting::parts;
use crate::continuous::ability_cost;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{Casting, CounterKind, StackEntry, StackItem, State};
use crate::table::GameTable;

/// The cost of the activated ability `entry` where a part of it pays X of its player's own
/// resources, "Pay X life" or "Pay X {E}", or removes X counters from its source.
#[inline]
pub(super) fn resources_taking_x<'a, L: Layout>(
    t: &'a GameTable,
    entry: &StackEntry<L>,
) -> Option<&'a Cost> {
    if !matches!(entry.item, StackItem::Activated { .. }) {
        return None;
    }
    let cost = entry.ability_in(t)?.cost();
    (cost.pays_x_life() || cost.pays_x_counters().is_some() || cost.removes_x().is_some())
        .then_some(cost)
}

/// Whether `player` has the life and counters, and the object in `source` the counters, that the
/// parts of `cost`, an activated ability of that object, take with `x` as its X, beside what its other parts take of each. So X stops where the
/// player's life or counters do (see [CR 118.3]): "A player can't pay a cost without having the
/// necessary resources to pay it fully."
///
/// [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183
#[cold]
#[inline(never)]
pub(in crate::casting) fn resources_cover_x<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    source: Option<L::Slot>,
    cost: &Cost,
    x: u64,
) -> bool {
    if let Some(kind) = cost.removes_x() {
        let Some(slot) = source else {
            return false;
        };
        let mut most = s.counters_of(slot, kind).to_u64();
        // An addition to a loyalty ability's "−X" is combined with it, so X may be that much
        // more than the counters there (see CR 606.5, see CR 606.6).
        if cost.is_loyalty() {
            most = most.saturating_add_signed(ability_cost::loyalty_added(s, t, player, slot));
        }
        if most < x {
            return false;
        }
    }
    if cost.pays_x_life() && !life_covers(s, t, player, x.saturating_add(fixed_life(cost.parts())))
    {
        return false;
    }
    (cost.pays_x_counters())
        .is_none_or(|kind| counters_cover_x(s, t, player, cost.parts(), kind, x))
}

/// Whether `player` has `x` counters of `kind` to pay, beside those the fixed parts of the same
/// kind take from the same supply (see [CR 118.3]).
///
/// [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183
#[cold]
#[inline(never)]
pub(in crate::casting) fn counters_cover_x<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    parts: &[CostPart],
    kind: CounterKind,
    x: u64,
) -> bool {
    let fixed: u64 = parts
        .iter()
        .filter_map(|part| {
            if let CostPart::PayCounters(k, n) = *part
                && k == kind
            {
                Some(u64::from(n))
            } else {
                None
            }
        })
        .sum();
    let count = u32::try_from(x.saturating_add(fixed)).unwrap_or(u32::MAX);
    parts::counter_payment_fits(s, t, player, kind, count)
}

/// The life the other costs of the spell `entry` take, where its additional cost takes X life
/// ([`CostPart::LifeX`]): X stops where the player's life does, as for an ability
/// ([`resources_cover_x`]). [`super::super::owed::beside`] says which costs those are, and it counts X
/// too, so it is asked with an X of 0.
#[inline]
#[allow(clippy::disallowed_methods, reason = "reads the face being cast")]
pub(super) fn spell_life_beside_x<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    entry: &StackEntry<L>,
) -> Option<u64> {
    let StackItem::Spell { card, face, .. } = entry.item else {
        return None;
    };
    let pays_x_life = (t.def(card).face(face).additional_cost).contains(&CostPart::LifeX);
    pays_x_life.then(|| {
        let mut without = entry.clone();
        without.x = L::Count::ZERO;
        super::super::owed::beside(s, t, &without, c)
    })
}

/// Whether `player` can pay `life` life.
pub(super) fn life_covers<L: Layout>(s: &State<L>, t: &GameTable, player: Seat, life: u64) -> bool {
    L::Life::try_from_u64(life)
        .is_some_and(|life| crate::game::life::can_pay_total_to_cast(s, t, player, life))
}

/// The life that `parts` name by a number.
pub(super) fn fixed_life<'a>(parts: impl IntoIterator<Item = &'a CostPart>) -> u64 {
    (parts.into_iter())
        .map(|part| {
            if let CostPart::Life(n) = part {
                u64::from(*n)
            } else {
                0
            }
        })
        .sum()
}
