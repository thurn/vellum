//! What a creature counts as when it saddles a Mount or crews a Vehicle, as "This creature saddles
//! Mounts and crews Vehicles as though its power were 2 greater." and "... using its toughness
//! rather than its power." say.
//!
//! Implements: CR 609.4 only, CR 609.4a

use vellum_card::{CrewPower, Governed};
use vellum_kernel::Number as _;

use super::{maker_of, object_rules, own_condition_holds};
use crate::layout::Layout;
use crate::state::{RuleKind, Rules, State};
use crate::table::GameTable;

/// What the creature in `slot` adds to the total power of a crew or a saddle cost it is tapped
/// for (see CR 702.122a, see CR 702.171a): its power, or what its static abilities say it crews
/// with instead ([CR 609.4]): "For purposes of that effect, treat the game exactly as if the
/// stated condition were true." Less than 0 counts as 0, once everything is added. Read from the
/// layer results of now, so a creature that has lost its abilities crews with its power. One test
/// while no card of the game says it.
///
/// [CR 609.4]: https://yawgatog.com/resources/magic-rules/#R6094
#[inline]
pub fn crew_power<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> u64 {
    let of_kind = t.rules_of(RuleKind::CrewsWith);
    let power = if of_kind.is_empty() {
        s.derived(slot).power.to_i64()
    } else {
        raised_power(s, t, slot, of_kind)
    };
    power.max(0).unsigned_abs()
}

/// [`crew_power`] in a game with a card that changes it, which may be below 0. Every change
/// applies ([CR 609.4a]): "If one “as though” effect satisfies the requirements for another “as
/// though” effect, then both effects will apply."
///
/// [CR 609.4a]: https://yawgatog.com/resources/magic-rules/#R6094a
#[cold]
#[inline(never)]
fn raised_power<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot, of_kind: Rules) -> i64 {
    let known = s.derived(slot);
    let mut base = known.power.to_i64();
    let mut plus = 0_i64;
    for id in object_rules(s, t, slot).common(of_kind).iter() {
        let Governed::CrewsWith { by, .. } = t.rule(id).what else {
            unreachable!("a rule change of the kind that says how creatures crew");
        };
        if (s.abilities_may_be_lost() && maker_of(s, t, slot, id).is_none())
            || !own_condition_holds(s, t, slot, id)
        {
            continue;
        }
        match by {
            CrewPower::Plus(n) => plus += i64::from(n),
            CrewPower::Toughness => base = known.toughness.to_i64(),
        }
    }
    base.saturating_add(plus)
}
