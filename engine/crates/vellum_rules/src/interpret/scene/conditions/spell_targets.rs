//! Whether the spell a cast trigger is about, or a target spell or ability, targets something
//! (`Condition::Is` of `Filter::Targets`).
//!
//! Implements: none. Reads the targets of a spell on the stack, or as it last was there.

use vellum_card::{Filter, Objects, Recipients};

use crate::layout::{Layout, Queue as _};
use crate::state::StackEntry;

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
        self.entry_targets(entry, what, only)
    }

    /// Whether the target `names` is a spell or ability that is still on the stack and that every
    /// part of `filter` accepts: who controls it, and what it targets ([`Filter::Targets`]). Both
    /// are read now, as the ability that asks resolves, so new targets chosen since it was activated
    /// count. The definition check refuses any other part.
    #[cold]
    #[inline(never)]
    pub(super) fn on_stack_is(&self, names: Objects, filter: Filter) -> bool {
        let spells = self.objects(names);
        let spell = spells.min(|slot| slot);
        let place = if let Some(slot) = spell {
            self.s.spell_stack_position(slot)
        } else {
            let abilities = self.abilities(names);
            (abilities != 0).then(|| abilities.trailing_zeros() as usize)
        };
        let Some(entry) = place.and_then(|place| self.s.stack().get(place)) else {
            return false;
        };
        let parts = if let Filter::All(parts) = filter {
            parts
        } else {
            core::slice::from_ref(&filter)
        };
        parts.iter().all(|&part| {
            if let Filter::Whose(players) = part {
                self.players(*players).contains(entry.controller())
            } else if let Filter::Targets { what, only } = part {
                self.entry_targets(entry, what, only)
            } else {
                unreachable!("{part:?} of a spell or ability on the stack")
            }
        })
    }

    /// Whether `entry` targets `what`, and nothing else if `only`.
    fn entry_targets(&self, entry: &StackEntry<L>, what: &Recipients, only: bool) -> bool {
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
                        && self.s.holds_commander(object.slot)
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
