//! Whether an object has a given mana cost, or {X} in its mana cost.
//!
//! Implements: none. Reads the copiable mana cost, whose rules `query` implements.

#[cfg(doc)]
use vellum_card::Filter;
use vellum_card::{FaceIx, Zone};

use crate::layout::Layout;
use crate::state::{Flag, State};
use crate::table::GameTable;

/// Whether the object in `slot` has a mana cost and it is one of `costs`
/// ([`Filter::ManaCostIs`]): its copiable one, so a copy has the cost of what it copies and a
/// face-down permanent, which has no mana cost (see CR 708.2a), has none of them, nor has a
/// copy made "except it has no mana cost". Out of line: few cards ask it, and it stays out of
/// the match every filter test runs.
#[inline(never)]
pub fn mana_cost_is<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    costs: &[vellum_card::ManaCost],
) -> bool {
    let face = s.definition(slot).face(t);
    face.has_mana_cost
        && costs.contains(&face.cost)
        && !(s.object(slot).flags.has(Flag::Copy) && copy_lacks_mana_cost(s, t, slot))
}

/// Whether the object in `slot` has {X} in its mana cost ([`Filter::ManaCostHasX`]), read of
/// its copiable mana cost as [`mana_cost_is`] reads it. A split card that is neither a spell nor a
/// permanent has the {X} of either half (see [CR 709.4b]): "The mana cost of a split card is the
/// combined mana costs of its two halves."
///
/// [CR 709.4b]: https://yawgatog.com/resources/magic-rules/#R7094b
#[cold]
#[inline(never)]
pub fn mana_cost_has_x<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    let has_x = |face: &vellum_card::Face| face.has_mana_cost && face.cost.x > 0;
    let object = s.object(slot);
    let definition = t.def(object.card);
    if definition.shape.is_split()
        && !matches!(object.zone, Zone::Stack | Zone::Battlefield)
        && !object.face.is_face_down()
    {
        return has_x(definition.front()) || has_x(definition.face(FaceIx::BACK));
    }
    has_x(s.definition(slot).face(t))
        && !(s.object(slot).flags.has(Flag::Copy) && copy_lacks_mana_cost(s, t, slot))
}

/// Whether the copy in `slot` was made "except it has no mana cost"
/// ([`crate::query::Copiable::lacks_mana_cost`]). Out of line, so that a mana cost filter pays one
/// flag test for it.
#[cold]
#[inline(never)]
fn copy_lacks_mana_cost<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    s.copiable(slot).lacks_mana_cost(t)
}
