//! Which spells on the stack were kicked.
//!
//! Implements: none. Reads the costs a spell was cast with; casting records them.

use vellum_card::{CastingKind, Zone};

use crate::layout::Layout;
use crate::state::State;
use crate::table::GameTable;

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
