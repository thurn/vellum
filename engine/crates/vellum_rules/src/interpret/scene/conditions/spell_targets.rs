//! Whether the spell a cast trigger is about targets something (`Condition::Is` of
//! `Filter::Targets`).
//!
//! Implements: none. Reads the targets of a spell on the stack, or as it last was there.

use vellum_card::Recipients;

use crate::layout::{Layout, Queue as _};

use super::Scene;

impl<L: Layout> Scene<'_, L> {
    /// Whether the spell the ability triggered on targets `what`, and nothing else if `only`
    /// (see CR 115.9b), as it is on the stack or as it last was there.
    #[cold]
    #[inline(never)]
    pub(super) fn triggering_spell_targets(&self, what: &Recipients, only: bool) -> bool {
        let Some(spell) = self.subject.info.object else {
            return false;
        };
        let entry = match self.s.spell_stack_position(spell.slot) {
            Some(place) if self.s.is_current(spell) => &self.s.stack()[place],
            _ => match self.s.departed_spell(spell) {
                Some(row) => &row.entry,
                None => return false,
            },
        };
        let x = (self.subject.of.source).map_or(0, |r| crate::filter::source_as_x(r.slot));
        let targets = entry.targets.as_slice();
        crate::filter::targets_match(
            self.s,
            self.t,
            targets,
            what,
            only,
            self.you(),
            &self.words(),
            x,
        )
    }
}
