//! The permanents that make a rule change, and the permissions to play cards in force while one of
//! them meets a condition.
//!
//! Implements: none. Reads rule changes after continuous effects have applied.

use super::{maker_of, object_rules, own_condition_holds};
use crate::filter;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{RuleId, RuleKind, Rules, State};
use crate::table::GameTable;

/// The rule changes of `kind`, which let players play cards from another zone, in force for
/// `player` now. One whose condition the layers don't read ([`GameTable::rule_condition`]), such
/// as "as long as [this] attacked this turn", is in force only while a permanent that makes it
/// for the player meets the condition.
pub(crate) fn permissions<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    kind: RuleKind,
) -> Rules {
    let in_force = s.rules_for(player).common(t.rules_of(kind));
    // A rule change whose makers have different conditions is read of each maker.
    let unconditional = |id| t.rule_condition(id).is_none() && !t.rule_conditions_differ(id);
    if in_force.iter().all(unconditional) {
        return in_force;
    }
    (in_force.iter())
        .filter(|&id| {
            unconditional(id)
                || makers(s, t, kind).any(|(_, made, controller)| {
                    made == id && filter::is_for(&t.rule(id).players, player, controller)
                })
        })
        .fold(Rules::NONE, Rules::with)
}

/// The permanents whose static ability makes a rule change of `kind`, one asked of the
/// permanents that say it, with the rule and the permanent's controller, whose condition holds
/// now. Out of line: a reader comes here only in a game with a card that says one.
#[cold]
#[inline(never)]
pub(crate) fn makers<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    kind: RuleKind,
) -> impl Iterator<Item = (L::Slot, RuleId, Seat)> {
    let of_kind = t.rules_of(kind);
    let lost = s.any_abilities_lost();
    s.permanents_with_derived().flat_map(move |(maker, d)| {
        let made = object_rules(s, t, maker).common(of_kind);
        made.iter()
            .filter(move |&id| {
                (!lost || maker_of(s, t, maker, id).is_some())
                    && own_condition_holds(s, t, maker, id)
            })
            .map(move |id| (maker, id, d.controller))
    })
}
