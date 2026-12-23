//! The generated-scenario coverage marks that casting a spell sets.

use crate::card::{Castings, FaceIx};
use crate::layout::Layout;
use crate::state::{State, Zone};
use crate::table::GameTable;

/// Marks the abilities that let a card be cast from a graveyard as exercised, for the
/// generated-scenario coverage check: the escape it has or was granted, and the retrace or
/// mayhem it was granted.
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face being cast (see CR 709.3b)"
)]
pub(super) fn hit_graveyard_cast_coverage<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    face: FaceIx,
    costs: Castings,
    from: Zone,
    escaped: bool,
) {
    if escaped {
        if costs.escapes() {
            super::super::legal::hit_granted(s, t, slot, costs);
        } else {
            let face = s.copiable(slot).turned(t, face).face(t);
            if let Some(ability) = face.abilities.iter().find(|ability| ability.is_escape()) {
                crate::coverage::hit(ability);
            }
        }
    }
    if (costs.retraces() || costs.has_granted_mayhem()) && from == Zone::Graveyard {
        super::super::legal::hit_granted(s, t, slot, costs);
    }
}
