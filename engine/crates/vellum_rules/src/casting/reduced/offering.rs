//! Offering (CR 702.48), and what the object chosen for any reduced cost takes off the total cost.
//!
//! Implements: CR 702.48
//!
//! Per [CR 702.48a], "“[Quality] offering” means “As an additional cost to cast this spell, you
//! may sacrifice a [quality] permanent. If you chose to pay the additional cost, this spell’s
//! total cost is reduced by the sacrificed permanent’s mana cost, and you may cast this spell any
//! time you could cast an instant.”" Per [CR 702.48b], "You choose which permanent to sacrifice as
//! you make choices for the spell (see rule 601.2b), and you sacrifice that permanent as you pay
//! the total cost (see rule 601.2h)." So offering follows emerge's steps, for the spell's own mana
//! cost. The reduction is the permanent's mana cost, symbol by symbol ([`chosen_less`]), and
//! `timing` says when the spell may be cast.
//!
//! [CR 702.48a]: https://yawgatog.com/resources/magic-rules/#R70248a
//! [CR 702.48b]: https://yawgatog.com/resources/magic-rules/#R70248b

use crate::card::{CastingOption, Castings, Face, KeyedGrants, ReducedBy, ReducingKeyword};
use crate::continuous::rule_change::Less;
use crate::ids::Seat;
use crate::layout::{Layout, Number as _, UnsignedNumber as _};
use crate::state::{Casting, State};
use crate::table::GameTable;

use super::super::power_up::mana_cost_of;
use super::both::{both, less_of_both};
use super::{candidates, of_option, reduced};

/// Whether a cast of `face` with `costs` would pay two reduced costs. Only a given emerge can be
/// paid beside another ([`super::both()`]): any other pair, of which no card has one, is refused.
#[cold]
#[inline(never)]
pub(in crate::casting) fn reduces_twice(
    face: &Face,
    costs: Castings,
    grants: &KeyedGrants,
) -> bool {
    let reduces = |option: &CastingOption| matches!(option, CastingOption::Reduced { .. });
    costs.paid(face, grants).filter(reduces).count() > 1
}

/// Whether `player` controls a permanent that `option`, a reduced cost of the card in `slot`,
/// could take.
#[cold]
#[inline(never)]
pub(in crate::casting) fn has_candidate<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    option: CastingOption,
) -> bool {
    of_option(option).is_some_and(|reduced| !candidates(s, t, player, slot, reduced).is_empty())
}

/// How much the object in `slot` reduces a cost of `keyword`: its mana value for emerge, its
/// power for harmonize, where a power less than 0 reduces nothing, and its mana cost for offering
/// (see [CR 702.48c]): "Generic mana in the sacrificed permanent’s mana cost reduces generic mana
/// in the spell’s total cost. Colored and colorless mana in the sacrificed permanent’s mana cost
/// reduces mana of the same type in spell’s total cost, and any excess reduces that much
/// generic mana in spell’s total cost."
///
/// [CR 702.48c]: https://yawgatog.com/resources/magic-rules/#R70248c
pub(super) fn less<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    keyword: ReducingKeyword,
    slot: L::Slot,
) -> Less {
    match keyword.measure() {
        ReducedBy::ManaValue => Less::generic(s.mana_value(t, slot)),
        ReducedBy::Power => Less::generic(power(s, slot)),
        ReducedBy::ManaCost => Less {
            generic: 0,
            mana: Some(mana_cost_of(s, t, slot)),
        },
    }
}

/// The power of the creature in `slot`, 0 for less than 0.
pub(super) fn power<L: Layout>(s: &State<L>, slot: L::Slot) -> u64 {
    s.derived(slot).power.to_i64().max(0).unsigned_abs()
}

/// What the object chosen for the reduced cost of the spell in `spell`, cast as `face` with `costs`,
/// takes off its total cost: an amount of generic mana kept on the casting `c`, or for
/// offering the mana cost of the permanent that `c` names or that remembers the spell. A
/// permanent chosen for good is read by its memo ([`Casting::reduced_by_mana_cost_of`]), and so
/// are both of a cast that pays two such costs.
#[cold]
#[inline(never)]
pub(in crate::casting) fn chosen_less<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    spell: L::Slot,
    face: &Face,
    costs: Castings,
    c: &Casting<L>,
) -> Less {
    if !c.activation_reduction.is_zero()
        && let Some(both) = both(face, costs)
    {
        return less_of_both(s, t, spell, both);
    }
    if !c.activation_reduction.is_zero()
        && let Some((keyword, _)) = reduced(face, costs)
        && keyword.measure() == ReducedBy::ManaCost
    {
        let chosen =
            (s.chosen_for_reduction(s.object_ref(spell))).or_else(|| c.reduced_by_mana_cost_of());
        return chosen.map_or(Less::NONE, |slot| less(s, t, keyword, slot));
    }
    Less::generic(c.activation_reduction.to_u64())
}
