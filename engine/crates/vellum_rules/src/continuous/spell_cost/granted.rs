//! Cost changes granted to individual permanents in layer 6.
//!
//! Implements: none. Reads grants for the spell-cost calculation.

use super::{
    CostChanges, Face, GameTable, Governed, Layout, RuleId, Seat, Spelled, State, chosen,
    is_for_caster, targeted,
};

/// Each permanent with a grant makes a separate cost change, even when two grant the same rule. A
/// change to only the nth spell of a turn counts the turn's spells, those cast before the permanent
/// had the ability among them.
pub(super) fn granted_taxes<'a, L: Layout>(
    s: &'a State<L>,
    t: &'a GameTable,
    player: Seat,
) -> impl Iterator<Item = (RuleId, L::Slot)> + 'a {
    use crate::state::AbilityMask as _;
    s.grant_rows()
        .iter()
        .enumerate()
        .filter_map(move |(index, row)| {
            let ability = row.ability(t)?;
            let rule = ability.rule()?;
            matches!(rule.what, Governed::SpellCosts { .. }).then_some((
                index,
                ability,
                rule,
                t.rule_id(rule)?,
            ))
        })
        .filter(move |&(.., id)| super::would_be_the_nth(s, t, id, player))
        .flat_map(move |(index, ability, rule, id)| {
            s.permanents_with_derived()
                .filter(move |(slot, d)| {
                    d.granted.has_row(index)
                        && is_for_caster(s, *slot, &rule.players, player, d.controller)
                })
                .map(move |(slot, _)| {
                    crate::coverage::hit(ability);
                    (id, slot)
                })
        })
}

/// Apply the same taxes as the cache when the number of cost changes exceeds its capacity.
#[allow(
    clippy::too_many_arguments,
    reason = "the same inputs as the ordinary spell-cost calculation"
)]
pub(super) fn apply<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    spell: L::Slot,
    face: &Face,
    costs: vellum_card::Castings,
    spelled: Option<&Spelled>,
    x: u64,
    changes: &mut CostChanges,
) {
    for (id, slot) in granted_taxes(s, t, player) {
        let words = s.words_of(slot);
        if let Governed::SpellCosts { spells, change, .. } = t.rule(id).what
            && super::changes::for_cast(change, t, face, costs)
            && targeted(
                s,
                t,
                spells,
                face,
                spelled,
                x,
                (slot, s.derived(slot).controller, &words),
                chosen(s, spell),
            )
        {
            changes.add(change, 0);
        }
    }
}
