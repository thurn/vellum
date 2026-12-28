//! The changes that emblems make to what spells cost.
//!
//! Implements: none. Reads the emblems' static abilities (see CR 114.4).

use vellum_card::{Filter, Governed};
use vellum_kernel::rule_changes::{RuleId, Rules};

use super::changes::CostChanges;
use super::would_be_the_nth;
use crate::filter;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::State;
use crate::table::GameTable;

/// Adds the spell-cost rule changes of each player's emblems that apply to `player` (see
/// [CR 114.4]): "Abilities of emblems function in the command zone." Returns `false` if `active`
/// overflows so the caller falls back to [`super::changed_cost`].
///
/// [CR 114.4]: https://yawgatog.com/resources/magic-rules/#R1144
#[cold]
#[inline(never)]
#[allow(clippy::disallowed_methods, reason = "an emblem's one face")]
pub(super) fn add_emblem_rules<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    rules: Rules,
    any: &mut CostChanges,
    active: &mut [Option<(RuleId, L::Slot)>; 8],
    len: &mut usize,
) -> bool {
    for holder in s.players().in_seat_order() {
        for (at, &card) in s.player(holder).emblems().iter().enumerate() {
            for ability in t.def(card).faces.iter().flat_map(|face| face.abilities) {
                let (vellum_card::AbilityKind::Static, Some(rule)) =
                    (ability.kind(), ability.rule())
                else {
                    continue;
                };
                let Some(id) = t.rule_id(rule).filter(|&id| rules.contains(id)) else {
                    continue;
                };
                if !filter::is_for(&rule.players, player, holder)
                    || !would_be_the_nth(s, t, id, player)
                {
                    continue;
                }
                crate::coverage::hit(ability);
                let Governed::SpellCosts { spells, change, .. } = rule.what else {
                    unreachable!("a rule change about what a spell costs");
                };
                if matches!(spells, Filter::Any) {
                    any.add(change, 0);
                } else {
                    if *len == active.len() {
                        return false;
                    }
                    let object = s
                        .emblem_object(holder, at)
                        .expect("each emblem is an object in the command zone");
                    active[*len] = Some((id, object.slot));
                    *len += 1;
                }
            }
        }
    }
    true
}

/// Adds the spell-cost changes of each player's emblems whose rule is in `matching` and applies
/// to `player` (see CR 114.4).
#[cold]
#[inline(never)]
#[allow(clippy::disallowed_methods, reason = "an emblem's one face")]
pub(super) fn add_emblem_changes<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    matching: Rules,
    changes: &mut CostChanges,
) {
    for holder in s.players().in_seat_order() {
        for &card in s.player(holder).emblems() {
            for ability in t.def(card).faces.iter().flat_map(|face| face.abilities) {
                let (vellum_card::AbilityKind::Static, Some(rule)) =
                    (ability.kind(), ability.rule())
                else {
                    continue;
                };
                let Some(id) = t.rule_id(rule).filter(|&id| matching.contains(id)) else {
                    continue;
                };
                let Governed::SpellCosts { change, .. } = rule.what else {
                    unreachable!("a rule change about what a spell costs");
                };
                if filter::is_for(&rule.players, player, holder)
                    && would_be_the_nth(s, t, id, player)
                {
                    crate::coverage::hit(ability);
                    changes.add(change, 0);
                }
            }
        }
    }
}
