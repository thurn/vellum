//! Power-up's cost reduction: a power-up ability of a permanent that entered this turn costs
//! less by the permanent's mana cost.
//!
//! Implements: CR 702.193
//!
//! Per [CR 702.193a], "'Power-up — [Cost]: [Effect]' means '[Cost]: [Effect]. If this
//! permanent entered this turn, this ability's cost is reduced by this permanent's mana cost.
//! Activate this ability only once.'" The once-only limit is checked with the others as the
//! activation is offered (`legal::activation`). Per [CR 702.193b], "Generic mana in the
//! permanent's mana cost reduces generic mana in the cost to activate its power-up ability.
//! Colored and colorless mana in the permanent's mana cost reduces mana of the same type, and
//! any excess reduces that much generic mana." [`ManaCost::reduced_by`] does that.
//!
//! A mana ability can sacrifice the permanent to help pay for its own power-up ability.
//! The payment keeps the reduced cost determined before that sacrifice (see [CR 601.2f]):
//! "Then the resulting total cost becomes 'locked in.'"
//!
//! [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
//! [CR 702.193a]: https://yawgatog.com/resources/magic-rules/#R702193a
//! [CR 702.193b]: https://yawgatog.com/resources/magic-rules/#R702193b

use crate::card::{Ability, Limit, ManaCost};
use crate::layout::Layout;
use crate::state::{State, Tracker};
use crate::table::GameTable;

/// The mana `ability` of the object in `slot` costs to activate: its printed mana cost, less the
/// object's mana cost if it is a power-up ability and the object entered the battlefield this
/// turn. Read only in a game with `Capability::AbilityCostReduction`.
#[cold]
#[inline(never)]
pub(super) fn powered_up<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    ability: &Ability,
    printed: ManaCost,
) -> ManaCost {
    if ability.limit() != Limit::PowerUp || !s.tracked(Tracker::EnteredThisTurn, slot) {
        return printed;
    }
    printed.reduced_by(&mana_cost_of(s, t, slot))
}

/// The mana cost of the permanent in `slot`, by which another cost is reduced: none for a
/// face-down permanent (see CR 708.2a) or any other with no mana cost.
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "whether the permanent has a mana cost at all is its face up's"
)]
pub(super) fn mana_cost_of<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> ManaCost {
    if s.definition(slot).face(t).has_mana_cost {
        s.copiable(slot).mana_cost(t)
    } else {
        ManaCost::NONE
    }
}
