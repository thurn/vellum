//! Whether an object has a given mana cost, or {X} in its mana cost.
//!
//! Implements: none. Reads the copiable mana cost, whose rules `query` implements.

#[cfg(doc)]
use vellum_card::Filter;
use vellum_card::mana::devotion_symbols;
use vellum_card::{Colors, FaceIx, Zone};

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
    mana_cost_has(s, t, slot, &|cost| cost.x > 0)
}

/// Whether the object in `slot` has a Phyrexian mana symbol in its mana cost
/// ([`Filter::HasPhyrexianMana`]), read as [`mana_cost_has_x`] reads it (see [CR 107.4f]):
/// "Phyrexian mana symbols are colored mana symbols".
///
/// [CR 107.4f]: https://yawgatog.com/resources/magic-rules/#R1074f
#[cold]
#[inline(never)]
pub fn mana_cost_has_phyrexian<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    mana_cost_has(s, t, slot, &|cost| cost.phyrexian() > 0)
}

/// Whether the object in `slot` has a mana symbol of one of `colors` in its mana cost
/// ([`Filter::ManaCostHasColor`]), read as [`mana_cost_has_x`] reads it. The symbols are those
/// that devotion counts.
#[cold]
#[inline(never)]
pub fn mana_cost_has_color<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    colors: Colors,
) -> bool {
    mana_cost_has(s, t, slot, &|cost| devotion_symbols(*cost, colors) > 0)
}

/// Whether the mana cost of `face` has a mana symbol of one of `colors`
/// ([`Filter::ManaCostHasColor`]).
pub fn face_cost_has_color(face: &vellum_card::Face, colors: Colors) -> bool {
    face.has_mana_cost && devotion_symbols(face.cost, colors) > 0
}

/// [`face_cost_has_color`] of either half of a split card (see CR 709.4b), or of a card's one face.
pub(super) fn either_cost_has_color(
    front: &vellum_card::Face,
    back: Option<&vellum_card::Face>,
    colors: Colors,
) -> bool {
    face_cost_has_color(front, colors) || back.is_some_and(|back| face_cost_has_color(back, colors))
}

fn mana_cost_has<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    has: &dyn Fn(&vellum_card::ManaCost) -> bool,
) -> bool {
    let has_it = |face: &vellum_card::Face| face.has_mana_cost && has(&face.cost);
    let object = s.object(slot);
    let definition = t.def(object.card);
    if definition.shape.is_split()
        && !matches!(object.zone, Zone::Stack | Zone::Battlefield)
        && !object.face.is_face_down()
    {
        return has_it(definition.front()) || has_it(definition.face(FaceIx::BACK));
    }
    has_it(s.definition(slot).face(t))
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
