//! How much damage is lethal to a creature, where a rule change says that its power tells rather
//! than its toughness ([`PermanentRule::LethalDamageByPower`]).
//!
//! Implements: none. The modules that compare damage with what is lethal declare those rules.

use vellum_card::{Governed, Objects, PermanentRule};
use vellum_kernel::Number as _;

use super::makers::makers;
use crate::filter::Evaluate as _;
use crate::layout::Layout;
use crate::state::{RuleKind, State};
use crate::table::GameTable;

/// The total marked damage that is lethal to the creature in `slot` (see CR 120.6 and see CR 704.5g):
/// `toughness`, which is its toughness, or its power where a rule change says so, and then at least
/// 1, since a creature "isn't destroyed unless it has at least 1 damage marked on it" (Zilortha,
/// Strength Incarnate's ruling). One test in a game with no such card.
#[inline]
pub fn lethal_total<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    toughness: L::Pt,
) -> i64 {
    if !t.rules_of(RuleKind::LethalByPower).is_empty() && judged_by_power(s, t, slot) {
        s.power(t, slot).to_i64().max(1)
    } else {
        toughness.to_i64()
    }
}

/// Whether some permanent says that the power of the creature in `slot` tells what damage is lethal
/// to it. Its filter is read for that permanent's controller.
#[cold]
#[inline(never)]
pub(crate) fn judged_by_power<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    makers(s, t, RuleKind::LethalByPower).any(|(maker, id, you)| {
        matches!(t.rule(id).what, Governed::OfPermanents {
            permanents: Objects::All { filter, .. },
            rule: PermanentRule::LethalDamageByPower,
        } if filter.matches(s, t, slot, you, &s.words_of(maker)))
    })
}
