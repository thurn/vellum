//! Spell-cost rule changes made by abilities that other objects grant to permanents: "Creatures and
//! enchantments you control have 'Spells your opponents cast that target this permanent cost {1}
//! more to cast.'"
//!
//! Implements: none. Finds the rule changes its parent adds up.

use vellum_card::{Face, Governed};
use vellum_kernel::layout::Layout;
use vellum_kernel::listener::prices_spells_that_target_it;
use vellum_kernel::rule_changes::{RuleId, Rules};

use super::casters::is_for_caster;
use super::changes::CostChanges;
use super::{Spelled, targeted};
use crate::ids::Seat;
use crate::state::{State, Target};
use crate::table::{Capability, GameTable};

/// A rule change that an ability granted to the permanent in `source`, which `you` controls, makes.
pub(super) struct GrantedRule<L: Layout> {
    pub(super) id: RuleId,
    pub(super) source: L::Slot,
    pub(super) you: Seat,
}

/// The changes among `rules` to what `player`'s spells cost that abilities granted to permanents
/// make, one for each instance: a permanent to which two objects grant the ability has it twice.
/// Such an ability is on no face, so the rules of a permanent's definition don't include it. One
/// test in a game with no card that grants a rule change, and two where none also changes what a
/// spell costs by its targets.
#[inline]
pub(super) fn granted_rules<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    rules: Rules,
    player: Seat,
) -> Vec<GrantedRule<L>> {
    if t.can(Capability::GrantsRule) && t.can(Capability::PricesByTargets) {
        found(s, t, rules, player)
    } else {
        Vec::new()
    }
}

#[cold]
#[inline(never)]
fn found<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    rules: Rules,
    player: Seat,
) -> Vec<GrantedRule<L>> {
    let mut found = Vec::new();
    let mut rows = s.grant_rows().iter();
    if !rows.any(|row| row.ability(t).is_some_and(prices_spells_that_target_it)) {
        return found;
    }
    for (source, d) in s.permanents_with_derived() {
        for (_, ability) in s.granted_abilities(t, source) {
            if !prices_spells_that_target_it(ability) {
                continue;
            }
            let Some(rule) = ability.rule() else {
                continue;
            };
            if let Some(id) = t.rule_id(rule).filter(|&id| rules.contains(id))
                && is_for_caster(s, source, &rule.players, player, d.controller)
            {
                crate::coverage::hit(ability);
                found.push(GrantedRule {
                    id,
                    source,
                    you: d.controller,
                });
            }
        }
    }
    found
}

/// Adds the granted changes among `rules` that apply to a spell `player` casts with these
/// `targets`, `face` being what it is cast as.
#[inline]
#[allow(clippy::too_many_arguments)]
pub(super) fn add_granted<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    rules: Rules,
    (player, targets): (Seat, &[Target<L>]),
    face: &Face,
    spelled: Option<&Spelled>,
    x: u64,
    changes: &mut CostChanges,
) {
    for GrantedRule { id, source, you } in granted_rules(s, t, rules, player) {
        if let Governed::SpellCosts { spells, change, .. } = t.rule(id).what
            && targeted(s, t, spells, face, spelled, x, source, you, targets)
        {
            changes.add(change, 0);
        }
    }
}
