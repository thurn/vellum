//! Selective defender waivers ([`vellum_card::Governed::AttackDespiteDefenderAgainst`],
//! [`RuleKind::IgnoresDefenderAgainst`]): a creature with defender can attack only the named
//! players as though it didn't have defender (see [CR 702.3b], see [CR 508.1c]).
//!
//! [CR 702.3b]: https://yawgatog.com/resources/magic-rules/#R7023b
//! [CR 508.1c]: https://yawgatog.com/resources/magic-rules/#R5081c
//!
//! Implements: none. Reads selective defender waivers for the declaration of attackers.

use vellum_card::{Governed, Keywords, Players};

use crate::PlayerSet;
use crate::continuous::rule_change::{maker_of, object_rules, own_condition_holds_against};
use crate::layout::Layout;
use crate::state::{RuleKind, State};
use crate::table::GameTable;

/// The defending players that a [`RuleKind::IgnoresDefenderAgainst`] ability on `slot` allows it
/// to attack as though it didn't have defender (see [CR 702.3b], see [CR 508.1c]). Each defending
/// player is checked individually against the ability's condition and its [`Players`] expression.
///
/// [CR 702.3b]: https://yawgatog.com/resources/magic-rules/#R7023b
/// [CR 508.1c]: https://yawgatog.com/resources/magic-rules/#R5081c
#[cold]
#[inline(never)]
pub(crate) fn defender_waived_against<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
) -> PlayerSet {
    let of_kind = t.rules_of(RuleKind::IgnoresDefenderAgainst);
    if of_kind.is_empty() {
        return PlayerSet::NOBODY;
    }
    let own = object_rules(s, t, slot).common(of_kind);
    if own.is_empty() {
        return PlayerSet::NOBODY;
    }
    let lost = s.any_abilities_lost();
    let mut allowed = PlayerSet::NOBODY;
    for id in own.iter() {
        let Governed::AttackDespiteDefenderAgainst(who) = t.rule(id).what else {
            continue;
        };
        if lost && maker_of(s, t, slot, id).is_none() {
            continue;
        }
        for defending in s.defending_players().in_seat_order() {
            if allowed.contains(defending) {
                continue;
            }
            if !own_condition_holds_against(s, t, slot, id, Some(defending)) {
                continue;
            }
            let matches = who == Players::DefendingPlayer
                || crate::interpret::static_players_against(s, t, slot, who, Some(defending))
                    .contains(defending);
            if matches {
                allowed.insert(defending);
            }
        }
    }
    allowed
}

/// When `slot` has defender and is not granted a full [`RuleKind::IgnoresDefender`] waiver, returns
/// `Some(allowed)` with the defending players it may attack via [`RuleKind::IgnoresDefenderAgainst`]
/// (and no planeswalkers or battles). Returns `None` when no selective waiver applies.
#[inline]
pub(crate) fn partial_defender_waiver<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
) -> Option<PlayerSet> {
    let of_kind = t.rules_of(RuleKind::IgnoresDefenderAgainst);
    if of_kind.is_empty() || !s.derived(slot).keywords.contains(Keywords::DEFENDER) {
        return None;
    }
    let full = t.rules_of(RuleKind::IgnoresDefender);
    if !full.is_empty() && super::ignores_defender(s, t, slot, full) {
        return None;
    }
    Some(defender_waived_against(s, t, slot))
}
