//! Neighbouring values of the conditions that ask what a player did earlier in the turn.

use vellum_card::{Condition, Filter, Players};

use super::super::super::targets::{self, Scope};
use super::super::super::{Neighbours, leak};
use super::player_condition;

/// The neighbours of "[who] cast a spell [filter] this turn" and "[who] attacked with a
/// [filter] this turn", which `condition` builds: its players and its filter, whose objects are
/// in `scope`.
pub(super) fn history_parts(
    who: Players,
    filter: &'static Filter,
    condition: impl Fn(Players, &'static Filter) -> Condition,
    scope: Scope,
    rebuild: &dyn Fn(Condition) -> Condition,
    valid: &dyn Fn(Condition) -> bool,
) -> Neighbours<Condition> {
    let players = |p| condition(p, filter);
    let spell = |f| condition(who, leak(f));
    let mut out = player_condition(who, players, rebuild, valid);
    out.extend(
        targets::filters_matching(*filter, scope, &|f| valid(rebuild(spell(f))))
            .into_iter()
            .map(|(name, f)| (name, spell(f))),
    );
    out
}

/// [`Condition::AttackedWithAtLeast`] of another player or filter, or of one attacker more or
/// less.
pub(super) fn attacked_with_at_least_parts(
    who: Players,
    filter: &'static Filter,
    least: u8,
    rebuild: &dyn Fn(Condition) -> Condition,
    valid: &dyn Fn(Condition) -> bool,
) -> Neighbours<Condition> {
    let attacked = |who, filter| Condition::AttackedWithAtLeast(who, filter, least);
    let mut out = history_parts(who, filter, attacked, Scope::Battlefield, rebuild, valid);
    for n in [least.checked_sub(1), least.checked_add(1)]
        .into_iter()
        .flatten()
    {
        let changed = Condition::AttackedWithAtLeast(who, filter, n);
        if valid(rebuild(changed)) {
            out.push((format!("{n} attackers"), changed));
        }
    }
    out
}
