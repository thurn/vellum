//! The counts of the turn that the conditions and amounts of a game's cards read.
//!
//! Implements: none. Finds the state a game's abilities read.

use vellum_card::{
    Ability, AbilityKind, Amount, Condition, Filter, Governed, Node, Players, Span, ZoneSet,
};

use super::super::{Capabilities, Capability};
use crate::rule_changes::RuleKind;
use crate::trackers::Count;

/// A visitor that adds to `reads` each count and span a tally node reads, with the kinds of spell
/// and attacker a condition asks about ([`Count::SpellKindsCast`], [`Count::AttackerKinds`]) and of source of combat
/// damage ([`Count::CombatDamagerKinds`], [`Count::CombatDamageDealtKinds`]), skipping the tally of a comparison read
/// from its flag, and sets `seen` if any [`Amount::Tally`] is visited.
#[allow(
    clippy::too_many_lines,
    reason = "one branch per node that reads a count"
)]
pub(super) fn tally_reader<'a>(
    reads: &'a mut Vec<(Count, Span)>,
    seen: &'a mut bool,
) -> impl FnMut(Node<'_>) + 'a {
    let mut flagged: Option<*const Amount> = None;
    move |node| {
        if let Node::Condition(Condition::Compare(
            left @ Amount::Tally(_, tally, span),
            cmp,
            Amount::Fixed(n),
        )) = node
            && tally.reads_flag(*span, *cmp, i64::from(*n)).is_some()
        {
            *seen = true;
            flagged = Some(core::ptr::from_ref(left));
        } else if matches!(node, Node::Condition(Condition::CastSpellThisTurn(..))) {
            // A static ability's "as long as you've cast" may begin to apply with the cast.
            *seen = true;
            let read = (Count::SpellKindsCast, Span::ThisTurn);
            if !reads.contains(&read) {
                reads.push(read);
            }
        } else if let Node::Condition(Condition::AttackedWith(..)) = node {
            let read = (Count::AttackerKinds, Span::ThisTurn);
            if !reads.contains(&read) {
                reads.push(read);
            }
        } else if let Node::Condition(&Condition::EnteredThisTurnUnder { another, .. }) = node {
            // A static ability's "as long as you had another creature enter" may begin to apply
            // with the entry, which is noted only after the layers have applied to the arrivals.
            *seen = true;
            read_this_turn(reads, Count::EnteredKinds);
            if another {
                read_this_turn(reads, Count::EnteredKindsAgain);
            }
        } else if let Node::Condition(&Condition::EnteredLastTurnUnder { another, .. }) = node {
            read_last_turn(reads, Count::EnteredKinds);
            if another {
                read_last_turn(reads, Count::EnteredKindsAgain);
            }
        } else if let Node::Condition(Condition::AttackedWithAtLeast(..)) = node {
            // Counted at a place of its own (`Tallies::met_counts`). A static ability that asks may
            // begin to apply with the attack.
            *seen = true;
        } else if let Node::Condition(Condition::PutCounterOnThisTurn(..)) = node {
            *seen = true;
            read_this_turn(reads, Count::CounteredKinds);
        } else if let Node::Condition(Condition::AttackedWithThisCombat(..)) = node {
            read_this_turn(reads, Count::AttackerKindsThisCombat);
        } else if let Node::Condition(Condition::AttackedWithTotalPower(..)) = node {
            read_this_turn(reads, Count::AttackedPowerThisCombat);
        } else if let Node::Condition(Condition::AttackedAlongside(..)) = node {
            read_this_turn(reads, Count::AttackersDeclaredThisCombat);
        } else if let Node::Condition(Condition::SacrificedThisTurn(..)) = node {
            read_this_turn(reads, Count::SacrificedKinds);
        } else if let Node::Condition(
            Condition::DealtExcessDamage(_) | Condition::ReceivedExcessThisTurn(_),
        ) = node
        {
            read_this_turn(reads, Count::ExcessDamaged);
        } else if let Node::Condition(&Condition::FirstCastThisTurn { besides_this, .. }) = node {
            read_this_turn(reads, Count::SpellKindsCast);
            if besides_this {
                read_this_turn(reads, Count::SpellKindsCastAgain);
            }
        } else if let Node::Condition(Condition::DealtCombatDamageBy { .. }) = node {
            read_this_turn(reads, Count::CombatDamagerKinds);
        } else if let Node::Condition(
            Condition::DealtCombatDamageWith { .. } | Condition::DealtCombatDamageWithTypeOfThis,
        ) = node
        {
            read_this_turn(reads, Count::CombatDamageDealtKinds);
        } else if let Node::Filter(Filter::SharesColorWithLastSpellCast) = node {
            read_this_turn(reads, Count::LastSpellColors);
        } else if let Node::Players(Players::OpponentsWhoAttackedYou) = node {
            *seen = true;
            read_this_turn(reads, Count::AttackedPlayers);
        } else if let Node::Players(Players::OpponentsWho(deed)) = node {
            *seen = true;
            let count = match deed {
                vellum_card::TurnDeed::CastASpell => Count::SpellsCast,
                vellum_card::TurnDeed::AttackedWithACreature => Count::CreaturesAttacked,
            };
            read_this_turn(reads, count);
        } else if let Node::Condition(Condition::AttackedPlayerThisTurn { .. }) = node {
            *seen = true;
            read_this_turn(reads, Count::AttackedPlayersThemselves);
        } else if let Node::Condition(Condition::AttackedYouThisCombat(_)) = node {
            read_this_turn(reads, Count::AttackedPlayersThisCombat);
        } else if let Node::Condition(Condition::AttackedYouLastTurn(_)) = node {
            // The turn's own set is what the end of the turn keeps.
            read_this_turn(reads, Count::AttackedPlayersThemselves);
            read_this_turn(reads, Count::AttackedPlayersOwnTurn);
        } else if let Node::Condition(Condition::FaceDownPlay(_)) = node {
            read_this_turn(reads, Count::FaceDownPlays);
        } else if let Node::Amount(
            Amount::YourInstantsAndSorceriesCastBefore | Amount::InstantsAndSorceriesCastBefore,
        ) = node
        {
            read_this_turn(reads, Count::InstantsAndSorceriesCast);
        } else if let Node::Amount(Amount::GreatestDamageThisTurn) = node {
            read_this_turn(reads, Count::GreatestDamage);
        } else if let Node::Condition(Condition::BentAll(_)) = node {
            read_this_turn(reads, Count::Bends);
        } else if let Node::Amount(amount @ Amount::Tally(_, tally, span)) = node {
            *seen = true;
            // A count of its own, which the turns between leave as it is.
            if *span == Span::SinceYourLastTurn {
                read_this_turn(reads, Count::CombatDamageSinceOwnTurn);
            } else if *span == Span::LastOwnTurn {
                // The turn's own count is what the end of the turn keeps.
                let turn = Count::of_tally(*tally);
                let kept = turn.and_then(Count::of_own_last_turn);
                for count in turn.into_iter().chain(kept) {
                    read_this_turn(reads, count);
                }
            } else if flagged != Some(core::ptr::from_ref(amount))
                && let Some(count) = Count::of_tally(*tally)
                && *span != Span::ThisGame
                && !reads.contains(&(count, *span))
            {
                reads.push((count, *span));
            }
        }
    }
}

/// Adds the count of last turn to `reads`, once. It is kept of this turn too, since last turn's is
/// this turn's as the turn ended.
fn read_last_turn(reads: &mut Vec<(Count, Span)>, count: Count) {
    if !reads.contains(&(count, Span::LastTurn)) {
        reads.push((count, Span::LastTurn));
    }
}

/// Whether `ability` changes a rule for players on a condition that reads a tally: "you may cast
/// creature spells as though they had flash" while you haven't cast one this turn. The layers
/// find the rule changes in force for each player, the condition among what they read, so each
/// change of a tally must mark their results stale ([`crate::trackers::Tallies::in_layers`]).
/// A permission to play whose condition is asked as it is used, and a spell's change of its own
/// cost, are read by no layer.
pub(super) fn player_rule_asks_tally(ability: &Ability) -> bool {
    let (Some(rule), Some(condition)) = (ability.rule(), ability.condition()) else {
        return false;
    };
    let asked_as_used = |kind: RuleKind| {
        kind.permits_playing() && crate::static_ability::reads_as_asked(condition)
            || matches!(rule.what, Governed::SpellCosts { .. }) && ability.zones() == ZoneSet::STACK
    };
    if ability.kind() != AbilityKind::Static
        || !RuleKind::of(rule).is_ok_and(|kind| kind.of_players() && !asked_as_used(kind))
    {
        return false;
    }
    let (mut reads, mut asks) = (Vec::new(), false);
    condition.walk(&mut tally_reader(&mut reads, &mut asks));
    asks || !reads.is_empty()
}

/// Adds the count of this turn to `reads`, once.
pub(super) fn read_this_turn(reads: &mut Vec<(Count, Span)>, count: Count) {
    if !reads.contains(&(count, Span::ThisTurn)) {
        reads.push((count, Span::ThisTurn));
    }
}

/// The capability of an amount that reads what a permanent devoured (see CR 702.82b), and none for
/// any other `node`.
pub(super) fn devoured_facts(node: Node<'_>) -> Capabilities {
    if let Node::Amount(Amount::Devoured(_) | Amount::DevouredMatching(..)) = node {
        Capability::ReadsDevoured.bit()
    } else {
        Capabilities::NONE
    }
}
