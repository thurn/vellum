//! The rule changes in force for a player but for those whose makers they all ignore.
//!
//! A rule change in force for a player is known by its number, which two permanents that say the
//! same share, and a player ignores the effect of one permanent ([`crate::game::ignoring`]). So the
//! rule stays in force while something else makes it for them.
//!
//! Implements: none. The special actions module owns ignoring an effect (see CR 116.2d).

use super::player::player_rules_of;
use super::{any_maker_holds, layers};
use crate::game::ignoring;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{RuleId, RuleKind, Rules, State};
use crate::table::GameTable;

/// Those of `rules`, rule changes in force for `player`, that they don't ignore. Two tests in a game
/// with no card whose effect a player may ignore.
#[inline]
pub(in crate::continuous) fn unignored<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    rules: Rules,
) -> Rules {
    if rules.is_empty() || t.rules_of(RuleKind::Ignored).is_empty() {
        rules
    } else {
        made_by_another(s, t, player, rules)
    }
}

#[cold]
#[inline(never)]
fn made_by_another<L: Layout>(s: &State<L>, t: &GameTable, player: Seat, rules: Rules) -> Rules {
    (rules.iter())
        .filter(|&id| !only_from_ignored(s, t, player, id))
        .fold(Rules::NONE, Rules::with)
}

/// Whether `player` ignores a permanent that makes the rule change `id`, and nothing else makes it for
/// them: no other permanent and no resolved effect.
fn only_from_ignored<L: Layout>(s: &State<L>, t: &GameTable, player: Seat, id: RuleId) -> bool {
    let mut ignored = false;
    for (slot, d) in s.permanents_with_derived() {
        if !player_rules_of(s, t, slot).contains(id) {
            continue;
        }
        if ignoring::ignores(s, t, slot, player) {
            ignored = true;
        } else if layers::rule_of_permanent_applies(
            s,
            t,
            &t.rule(id).players,
            player,
            (slot, d.controller),
        ) && any_maker_holds(s, t, slot, id, None)
        {
            return false;
        }
    }
    ignored
        && (s.started_rules_each(player, Rules::NONE.with(id)))
            .next()
            .is_none()
}
