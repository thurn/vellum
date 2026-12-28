//! The generated-scenario coverage marks that casting a spell sets.

use crate::card::{CastingIx, Castings, FaceIx};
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
    if (costs.retraces()
        || costs.has_granted_mayhem()
        || costs.pays_granted_jump_start(t.keyed_grants())
        || costs.pays_granted_beam_me_up(t.keyed_grants()))
        && from == Zone::Graveyard
    {
        super::super::legal::hit_granted(s, t, slot, costs);
    }
}

/// Marks the casting options a spell was cast with as exercised, for the generated-scenario
/// coverage check.
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face being cast (see CR 709.3b)"
)]
pub(super) fn hit_casting_options<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    card: L::Card,
    face: FaceIx,
    costs: Castings,
) {
    if face.is_face_down()
        && cfg!(debug_assertions)
        && let Some(def) = s.card_def(t, slot)
    {
        for option in def
            .front()
            .casting
            .iter()
            .filter(|o| o.face_down_cast().is_some())
        {
            crate::coverage::hit(option);
        }
    }
    let characteristics = t.def(card).face(face);
    for (option, i) in characteristics.casting.iter().zip(0..) {
        if costs.contains(CastingIx::new(i)) {
            crate::coverage::hit(option);
        }
    }
}
