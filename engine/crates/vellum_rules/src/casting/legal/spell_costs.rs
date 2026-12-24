//! What a spell costs for the player whose options are listed, with the rule changes in force.
//!
//! Implements: none. The parent module's rules.

use super::Situation;
use crate::card::{Castings, Face, ManaCost};
use crate::casting::costs::paid_reduction;
use crate::continuous::rule_change;
use crate::fixed::Full;
use crate::layout::Layout;
use crate::state::{RuleKind, State};
use crate::table::{Capability, GameTable};

impl<L: Layout, const TARGETS: bool> Situation<L, TARGETS> {
    #[inline]
    pub(super) fn apply_spell_cost(
        &self,
        s: &State<L>,
        t: &GameTable,
        spell: L::Slot,
        face: &Face,
        x: u64,
        cost: ManaCost<u64>,
    ) -> Result<ManaCost<u64>, Full> {
        let cost = if t.rules_of(RuleKind::SpellCost).is_empty() {
            cost
        } else {
            self.spell_costs
                .get_or_init(|| rule_change::SpellCosts::of(s, t, self.player))
                .apply(s, t, self.player, spell, face, x, cost)?
        };
        // "Mana of any type can be spent to cast those spells": the spell will be paid for so.
        if crate::casting::exiled::permission(s, t, self.player, spell).is_some_and(|p| p.any_mana)
        {
            return Ok(cost.as_any_type());
        }
        Ok(cost)
    }

    /// [`Situation::apply_spell_cost`] with `less` generic mana off for what the caster would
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
        x: u64,
        cost: ManaCost<u64>,
        less: u64,
    ) -> Result<ManaCost<u64>, Full> {
        let cost = rule_change::reduced_spell_cost(s, t, self.player, spell, face, x, cost, less)?;
        if crate::casting::exiled::permission(s, t, self.player, spell).is_some_and(|p| p.any_mana)
        {
            return Ok(cost.as_any_type());
        }
        Ok(cost)
    }

    /// [`Situation::apply_spell_cost`] of a cast with the options `costs`, with what the face
    /// takes off for a cost among them ([`paid_reduction`]).
    #[allow(clippy::too_many_arguments)]
    #[inline]
    pub(super) fn spell_cost_with(
        &self,
        s: &State<L>,
        t: &GameTable,
        spell: L::Slot,
        face: &Face,
        costs: Castings,
        x: u64,
        cost: ManaCost<u64>,
    ) -> Result<ManaCost<u64>, Full> {
        if t.can(Capability::SelfCostReduction) {
            let less = paid_reduction(face, costs, t.keyed_grants());
            if less > 0 {
                return self.reduce_spell_cost(s, t, spell, face, x, cost, less);
            }
        }
        self.apply_spell_cost(s, t, spell, face, x, cost)
    }
}
