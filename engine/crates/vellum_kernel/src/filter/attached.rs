//! The filters about what is attached to a permanent: "equipped", "enchanted" and "modified".
//!
//! Implements: CR 700.9

use vellum_card::Subtype;

use crate::layout::Layout;
use crate::state::State;
use crate::table::GameTable;

/// Whether the permanent in `slot` is modified ([CR 700.9]): "A permanent is modified if it
/// has one or more counters on it (see rule 122), if it is equipped (see rule 301.5), or if it
/// is enchanted by an Aura that is controlled by that permanent's controller (see rule
/// 303.4)." A card in any other zone is no permanent, so it is never modified.
///
/// [CR 700.9]: https://yawgatog.com/resources/magic-rules/#R7009
#[cold]
#[inline(never)]
pub(super) fn modified<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    s.object(slot).on_battlefield()
        && (s.counters(slot).any()
            || attached(s, t, slot, Subtype::Equipment, |_| true)
            || attached(s, t, slot, Subtype::Aura, |aura| {
                s.controller(aura) == s.controller(slot)
            }))
}

/// Whether a permanent with `subtype`, as the layers left its subtypes, is attached to the
/// permanent in `slot`: an Equipment for "equipped" (see CR 301.5a: "The creature an Equipment
/// is attached to is called the “equipped creature.”"), an Aura for "enchanted" (see CR 303.4:
/// "An Aura enters the battlefield attached to an object or player."). `counts` accepts it, by
/// who controls it (see CR 303.4e: "An Aura's controller is separate from the enchanted object's
/// controller or the enchanted player"). Nothing lists what is attached to a permanent, so this
/// scans the battlefield; only these filters ask it.
#[cold]
#[inline(never)]
pub(super) fn attached<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    subtype: Subtype,
    counts: impl Fn(L::Slot) -> bool,
) -> bool {
    if !s.object(slot).on_battlefield() {
        return false;
    }
    let has = t.subtypes().has(subtype);
    s.battlefield().iter().any(|&other| {
        s.object(other).attached_to() == Some(slot)
            && has.of(s.derived(other).subtypes)
            && counts(other)
    })
}
