//! How much choosing targets changes the total cost of the spell being cast, and whether it can
//! only raise it.
//!
//! Implements: none. Adds up the spell-cost rule changes that read what a spell targets.

use vellum_card::{Face, Governed, SpellCost, Zone};
use vellum_kernel::layout::Layout;
use vellum_kernel::rule_changes::RuleKind;

use super::changes::CostChanges;
use super::{cost_rule_holds, count_of, targeted};
use crate::filter;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::interpret;
use crate::state::{State, Target};
use crate::table::{Capability, GameTable};

/// How much the rules that change what a spell costs by what it targets add to the generic
/// mana of casting `face` of `spell` for `player` were its targets `targets`, less what they
/// take away, the spell's own abilities among them: what choosing a target would change of the total cost being determined (see
/// [CR 601.2f]), which the caster must be able to pay (see [CR 601.2h]): "The player pays the
/// total cost."
///
/// [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
/// [CR 601.2h]: https://yawgatog.com/resources/magic-rules/#R6012h
#[cold]
#[inline(never)]
pub(crate) fn target_raise<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    spell: Option<L::Slot>,
    face: &Face,
    x: u64,
    targets: &[Target<L>],
) -> Result<i64, Full> {
    let mut changes = CostChanges::default();
    if t.can(Capability::SelfCostReduction)
        && let Some(spell) = spell
    {
        for ability in face.abilities {
            if let Some(rule) = ability.rule()
                && let Governed::SpellCosts { spells, change, .. } = rule.what
                && spells.reads_spell_targets()
                && ability.zones().contains(Zone::Stack)
                && filter::is_for(&rule.players, player, player)
                && targeted(s, t, spells, face, x, spell, player, targets)
                && interpret::condition_holds_for(s, t, spell, player, ability)
            {
                let by = count_of(s, t, spell, player, player, change)?;
                changes.add(change, by);
            }
        }
    }
    let rules = t.rules_of(RuleKind::SpellCost);
    let lost = s.any_abilities_lost();
    for (slot, d) in s.permanents_with_derived() {
        for id in s.definition(slot).rules(t).common(rules).iter() {
            let rule = t.rule(id);
            let Governed::SpellCosts { spells, change, .. } = rule.what else {
                unreachable!("a rule change about what a spell costs");
            };
            if spells.reads_spell_targets()
                && filter::is_for(&rule.players, player, d.controller)
                && targeted(s, t, spells, face, x, slot, d.controller, targets)
                && cost_rule_holds(s, t, slot, id, lost)
            {
                let by = count_of(s, t, slot, d.controller, player, change)?;
                changes.add(change, by);
            }
        }
    }
    let wide = |n: u64| i64::try_from(n).unwrap_or(i64::MAX);
    Ok(wide(changes.more).saturating_sub(wide(changes.less_in_all())))
}

/// Whether every rule in the game that changes what a spell costs by what it targets can only
/// raise the cost ([`target_raise`]), so an unpayable partial target choice cannot become
/// payable by choosing more targets.
#[cold]
#[inline(never)]
pub(crate) fn targets_only_raise(t: &GameTable) -> bool {
    t.rules_of(RuleKind::SpellCost).iter().all(|id| {
        let Governed::SpellCosts { spells, change, .. } = t.rule(id).what else {
            return true;
        };
        !spells.reads_spell_targets() || matches!(change, SpellCost::More(_) | SpellCost::MoreBy(_))
    })
}
