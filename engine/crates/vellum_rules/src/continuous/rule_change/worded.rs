//! Rule changes whose text something has changed ([CR 612.1]): the words of each thing that makes
//! one.
//!
//! A rule change in force for a player is known by its number, which two permanents that say the
//! same share. While a text change is in force, "red spells you cast" may say another color on one
//! of them than on the other, so a reader of the filter asks each maker in turn.
//!
//! Implements: none. Finds the text changes that the filter of a rule change is read through
//! (see CR 612.1).
//!
//! [CR 612.1]: https://yawgatog.com/resources/magic-rules/#R6121

use super::player::player_rules_of;
use super::{any_maker_holds, layers};
use crate::card::Words;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{RuleId, Rules, State};
use crate::table::GameTable;

/// Whether `accepts` holds of one of `rules`, rule changes in force for `player`, given the words
/// that its filter is read through: as printed, after one test, while no text change is in force.
#[inline]
pub(crate) fn any_accepts<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    rules: Rules,
    accepts: &impl Fn(RuleId, &Words) -> bool,
) -> bool {
    if s.changes_text() {
        accepts_by_any_maker(s, t, player, rules, accepts)
    } else {
        rules.iter().any(|id| accepts(id, &Words::NONE))
    }
}

/// Whether `accepts` holds of one of `rules`, rule changes in force for `player`, read through the
/// words of something that makes it for them: a permanent's as they are now, or those a resolved
/// effect began with. An emblem's words are as printed, since it is neither a spell nor a permanent.
/// Out of line: a reader comes here only while [`State::changes_text`] holds.
#[cold]
#[inline(never)]
pub(super) fn accepts_by_any_maker<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    rules: Rules,
    accepts: &dyn Fn(RuleId, &Words) -> bool,
) -> bool {
    let mut unmade = rules;
    for (slot, d) in s.permanents_with_derived() {
        for id in player_rules_of(s, t, slot).common(rules).iter() {
            let players = &t.rule(id).players;
            let maker = (slot, d.controller);
            if !layers::rule_of_permanent_applies(s, t, players, player, maker)
                || !any_maker_holds(s, t, slot, id, None)
            {
                continue;
            }
            if accepts(id, &s.words_of(slot)) {
                return true;
            }
            unmade = unmade.without(Rules::NONE.with(id));
        }
    }
    for (id, _, words) in s.started_rules_worded(player, rules) {
        if accepts(id, &words) {
            return true;
        }
        unmade = unmade.without(Rules::NONE.with(id));
    }
    unmade.iter().any(|id| accepts(id, &Words::NONE))
}
