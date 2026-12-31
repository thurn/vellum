//! What a spell costs for the player whose options are listed, with the rule changes in force.
//!
//! Implements: none. The parent module's rules.

use super::Situation;
use crate::card::{Castings, Face, ManaCost};
use crate::continuous::rule_change::{self, Less};
use crate::fixed::Full;
use crate::layout::Layout;
use crate::state::{RuleKind, State};
use crate::table::GameTable;

impl<L: Layout, const TARGETS: bool> Situation<L, TARGETS> {
    /// `cost`, the total cost before the rule changes of a cast of `face` with the options
    /// `costs`, as those rule changes leave it ([`rule_change::spell_cost`]).
    #[allow(clippy::too_many_arguments)]
    #[inline]
    pub(super) fn apply_spell_cost(
        &self,
        s: &State<L>,
        t: &GameTable,
        spell: L::Slot,
        face: &Face,
        costs: Castings,
        x: u64,
        cost: ManaCost<u64>,
    ) -> Result<ManaCost<u64>, Full> {
        let cost = if t.rules_of(RuleKind::SpellCost).is_empty() {
            cost
        } else {
            self.spell_costs
                .get_or_init(|| rule_change::SpellCosts::of(s, t, self.player))
                .apply(s, t, self.player, spell, face, costs, x, cost)?
        };
        Ok(crate::casting::any_mana::as_paid(
            s,
            t,
            self.player,
            spell,
            face,
            cost,
            self.once.get(),
        ))
    }

    /// [`Situation::apply_spell_cost`] with `less` off for what the caster would
    /// choose to sacrifice or tap ([`rule_change::reduced_spell_cost`]). Out of line: only a cast
    /// that gives something up for a lower cost comes here.
    #[cold]
    #[inline(never)]
    #[allow(clippy::too_many_arguments)]
    pub(super) fn reduce_spell_cost(
        &self,
        s: &State<L>,
        t: &GameTable,
        spell: L::Slot,
        face: &Face,
        costs: Castings,
        x: u64,
        cost: ManaCost<u64>,
        less: Less,
    ) -> Result<ManaCost<u64>, Full> {
        let cost =
            rule_change::reduced_spell_cost(s, t, self.player, spell, face, costs, x, cost, &less)?;
        Ok(crate::casting::any_mana::as_paid(
            s,
            t,
            self.player,
            spell,
            face,
            cost,
            self.once.get(),
        ))
    }
}
