//! What the spells on the stack change of another spell's cost, as "As long as this spell is on
//! the stack, spells that target it cost {2} more to cast." does.
//!
//! Implements: none. Adds up the changes of the rules `spell_cost` names.

use vellum_card::{Ability, Castings, Face, Governed, RuleChange};
use vellum_kernel::layout::Layout;

use super::casters::is_for_caster;
use super::changes::{self, CostChanges, chosen};
use super::{count_of, targeted};
use crate::continuous::rule_change::Spelled;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::state::{StackEntry, State};
use crate::table::{Capability, GameTable};

/// The spells on the stack other than `spell` that have such an ability, each with its rule
/// (see [CR 113.6b]): "An ability that states which zones it functions in functions only from
/// those zones." Its controller is the spell's, and "it" the spell. Nothing in a game without a
/// card that has one.
///
/// [CR 113.6b]: https://yawgatog.com/resources/magic-rules/#R1136b
pub(super) fn rules<'a, L: Layout>(
    s: &'a State<L>,
    t: &'a GameTable,
    spell: Option<L::Slot>,
) -> impl Iterator<Item = (L::Slot, &'static Ability, &'static RuleChange)> + 'a {
    let on_stack = t
        .can(Capability::TaxesFromStack)
        .then(|| s.stack().iter().filter_map(StackEntry::spell))
        .into_iter()
        .flatten();
    on_stack
        .map(|object| object.slot)
        .filter(move |&slot| Some(slot) != spell)
        .flat_map(move |slot| {
            s.abilities(t, slot)
                .filter(|(_, ability)| ability.taxes_spells_that_target_it())
                .filter_map(move |(_, ability)| Some((slot, ability, ability.rule()?)))
        })
}

/// The `Governed::SpellCosts` that `rule` is, which [`rules`] yields alone.
pub(super) fn costs(rule: &RuleChange) -> (vellum_card::Filter, vellum_card::SpellCost) {
    let Governed::SpellCosts { spells, change, .. } = rule.what else {
        unreachable!("a rule change about what a spell costs");
    };
    (spells, change)
}

/// Adds what the spells on the stack change of what casting `spell` as `face` costs `player`,
/// read once its targets are chosen (see [CR 601.2f]): "The player determines the total cost of
/// the spell."
///
/// [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
#[inline(never)]
#[allow(clippy::too_many_arguments)]
pub(super) fn add<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    spell: L::Slot,
    face: &Face,
    costs: Castings,
    spelled: Option<&Spelled>,
    x: u64,
    changes: &mut CostChanges,
) -> Result<(), Full> {
    for (slot, _, rule) in rules(s, t, Some(spell)) {
        let (spells, change) = self::costs(rule);
        let (controller, words) = (s.controller(slot), s.words_of(slot));
        let maker = (slot, controller, &words);
        if changes::for_cast(change, t, face, costs)
            && is_for_caster(s, slot, &rule.players, player, controller)
            && targeted(s, t, spells, face, spelled, x, maker, chosen(s, spell))
        {
            let spell = Some(spell);
            let by = count_of(s, t, slot, controller, player, spell, face, spelled, change)?;
            changes.add(change, by);
        }
    }
    Ok(())
}
