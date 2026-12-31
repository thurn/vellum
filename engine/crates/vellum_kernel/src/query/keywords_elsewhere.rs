//! The keywords of an object that is not on the battlefield.
//!
//! Implements: none. Reads what the layers and counters give an object in another zone.

use vellum_card::Keywords;

use crate::layout::Layout;
use crate::object::Flag;
use crate::state::{State, Zone};
use crate::table::{Capability, GameTable};

impl<L: Layout> State<L> {
    /// [`State::keywords`] of an object off the battlefield: those of the face it has there, those
    /// of the counters on it, and those that effects give it.
    #[inline]
    pub(super) fn keywords_elsewhere(&self, t: &GameTable, slot: L::Slot) -> Keywords {
        let o = self.object(slot);
        let mut base = if t.can(Capability::ReachesElsewhere) && self.reaches_elsewhere() {
            self.elsewhere(t, slot).keywords
        } else if t.can(Capability::Split) || o.flags.has(Flag::Copy) {
            self.copiable(slot).keywords(t)
        } else {
            self.definition(slot).face(t).keywords
        };
        if t.can(Capability::KeepsCounters) {
            base = base.union(self.counter_keywords_elsewhere(t, slot));
        }
        if self.has_sheets() {
            base = base.union(self.sticker_keywords_elsewhere(t, slot));
        }
        if o.zone() == Zone::Stack && self.keyed.contains(slot) && self.has_layer_effects() {
            base.union(self.spell_keywords(slot))
        } else {
            base
        }
    }
}
