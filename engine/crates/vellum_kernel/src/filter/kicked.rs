//! Which spells on the stack were kicked, and which faces print a kicker ability.
//!
//! Implements: none. Reads the costs a spell was cast with, which casting records, and the ones a
//! face prints.

use vellum_card::{CastingKind, CastingOption, Face, Zone};

use crate::layout::Layout;
use crate::state::State;
use crate::table::GameTable;

/// Whether `face` prints a kicker ability, multikicker included (see CR 702.33a and CR 702.33c).
pub fn prints_kicker(face: &Face) -> bool {
    (face.casting.iter()).any(|option| {
        matches!(
            option,
            CastingOption::Kicker { .. } | CastingOption::Multikicker(_)
        )
    })
}

impl<L: Layout> State<L> {
    /// Whether the object in `slot` is a spell on the stack that was kicked (see CR 702.33d), a
    /// copy of a kicked spell included (see CR 707.10). A spell whose multikicker cost was paid no
    /// time was not.
    #[cold]
    #[inline(never)]
    pub fn is_kicked_spell(&self, t: &GameTable, slot: L::Slot) -> bool {
        if self.object(slot).zone() != Zone::Stack {
            return false;
        }
        let object = self.object_ref(slot);
        (self.stack().iter())
            .find(|entry| entry.spell() == Some(object))
            .is_some_and(|entry| {
                let face = self.definition(slot).face(t);
                let kinds = entry.costs().kinds(face, t.keyed_grants());
                kinds.contains(CastingKind::Kicker) || kinds.contains(CastingKind::SecondKicker)
            })
    }
}
