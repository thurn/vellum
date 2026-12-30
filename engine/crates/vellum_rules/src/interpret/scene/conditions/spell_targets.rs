//! Whether the spell a cast trigger is about targets something (`Condition::Is` of
//! `Filter::Targets`).
//!
//! Implements: none. Reads the targets of a spell on the stack, or as it last was there.

use vellum_card::{Objects, Recipients};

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

    /// Whether one of the spells `names` has a target that is a commander you control: a
    /// permanent still on the battlefield, whoever owns it (see CR 903.3d): "If an effect refers to
    /// controlling a commander, it refers to a permanent on the battlefield that is a
    /// commander."
    #[cold]
    #[inline(never)]
    pub(super) fn targets_controlled_commander(&self, names: Objects) -> bool {
        let you = self.you();
        self.objects(names).any(|slot| {
            let Some(place) = self.s.spell_stack_position(slot) else {
                return false;
            };
            (self.s.stack()[place].targets.as_slice().iter())
                .filter_map(|target| target.as_object())
                .any(|object| {
                    self.s.is_current(object)
                        && self.s.object(object.slot).on_battlefield()
                        && self.s.is_commander(object.slot)
                        && self.s.controller(object.slot) == you
                })
        })
    }

    /// Whether you control none of `names`, reading a target that is illegal by now as long as
    /// it is still the object that was targeted (see CR 608.2b).
    #[cold]
    #[inline(never)]
    pub(super) fn controls_none_of(&self, names: Objects) -> bool {
        let you = self.you();
        !self
            .objects_or_illegal_targets(names)
            .any(|slot| self.s.object(slot).on_battlefield() && self.s.controller(slot) == you)
    }
}
