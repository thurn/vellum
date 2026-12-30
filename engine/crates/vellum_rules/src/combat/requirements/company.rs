//! The other attackers that a creature can't attack without: at least one for "can't attack alone",
//! two for "can't attack unless at least two other creatures attack", or one with greater power (see
//! [CR 508.1c]): "effects that say a creature can't attack, or that it can't attack unless some
//! condition is met".
//!
//! Which of them may have to be paid for is asked here. Every function is called only in a game with
//! a card that says such a thing, or while attacking costs something.
//!
//! [CR 508.1c]: https://yawgatog.com/resources/magic-rules/#R5081c
//!
//! Implements: none. Part of the search for a declaration of attackers (CR 508.1).

use super::attack_scores::{OptionalPick, best_of};
use super::{AttackBoard, AttackPick, Chosen, company_to_attack};
use crate::bitboard::Bitboard;
use crate::combat::attack_cost::AttackCosts;
use crate::fixed::Full;
use crate::ids::SlotId;
use crate::layout::Layout;
use crate::state::State;
use crate::table::GameTable;

/// The most attackers that any creature declared or eligible needs a declaration with it to have.
pub(super) fn most_company<S: SlotId>(board: &AttackBoard<S>) -> usize {
    let eligible = (board.eligible.iter()).map(|pick| pick.company);
    usize::from(eligible.fold(board.chosen.company, u16::max))
}

/// Lists each stack of tokens in `picks` as many times as it has tokens, up to `most`: each token
/// may be sent to a place of its own, and is company for the others.
pub(super) fn list_tokens<L: Layout>(
    s: &State<L>,
    picks: &mut Vec<AttackPick<L::Slot>>,
    most: usize,
) {
    for at in 0..picks.len() {
        let pick = picks[at];
        // A stack listed more than once already is counted at its first place.
        if picks[..at].iter().any(|before| before.slot == pick.slot) {
            continue;
        }
        let listed = (picks.iter())
            .filter(|other| other.slot == pick.slot)
            .count();
        let tokens = usize::try_from(s.multiplicity(pick.slot)).unwrap_or(usize::MAX);
        for _ in listed..tokens.min(most) {
            picks.push(pick);
        }
    }
}

/// Whether `declared`, `count` creatures, are too few for one of them.
#[cold]
#[inline(never)]
pub(super) fn declared_short<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    declared: Bitboard<L::Slot>,
    count: usize,
) -> bool {
    declared.any(|slot| count < usize::from(company_to_attack(s, t, slot)))
}

/// Whether a declaration with `pick` that obeys `goal` requirements is legal once some of `payers`,
/// the creatures that owe a cost wherever they attack, are among the other attackers. None of them
/// is required to attack. Whether the player can pay for them is left to the caller.
#[cold]
#[inline(never)]
pub(super) fn can_be_completed<S: SlotId>(
    board: &AttackBoard<S>,
    payers: &[AttackPick<S>],
    pick: AttackPick<S>,
    goal: u32,
) -> bool {
    if payers.is_empty() {
        return false;
    }
    let chosen = (board.chosen).with(pick.counted());
    // Of a stack listed more than once, one token is the pick.
    let mut skipped = false;
    let others: Vec<_> = (board.eligible.iter().chain(payers))
        .filter(|other| {
            let is_pick = !skipped && other.slot == pick.slot;
            skipped |= is_pick;
            !is_pick
        })
        .map(|other| other.counted())
        .collect();
    best_of(board.limit, chosen, &others).is_some_and(|most| most >= goal)
}

/// Whether `chosen`, the creatures `attackers` of which `paying` attack at a cost, can be paid for
/// together with the attackers they can't attack without, each of which is one of `others` and pays
/// too. Another attacker never makes a declaration cheaper, so one that can't be paid for is not
/// completed.
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
pub(super) fn pays_for_the_rest<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    costs: &AttackCosts<L>,
    limit: usize,
    chosen: Chosen,
    attackers: Bitboard<L::Slot>,
    paying: u64,
    others: &[AttackPick<L::Slot>],
) -> Result<bool, Full> {
    if !costs.pays(s, t, paying, attackers)? {
        return Ok(false);
    }
    let needs_greater = chosen.needs_greater_unmet();
    let needs_partner = chosen.partners.unmet();
    if !needs_greater && !needs_partner && !chosen.short_of_company() {
        return Ok(true);
    }
    if chosen.count >= limit {
        return Ok(false);
    }
    for (at, other) in others.iter().enumerate() {
        // The one with the greatest power is looked for first, so any may follow it.
        if needs_greater && (other.needs_greater || chosen.max_power >= Some(other.power)) {
            continue;
        }
        // Then one of a kind that some creature needs beside it.
        if !needs_greater && !other.also.helps(chosen.partners) {
            continue;
        }
        let mut with_other = attackers;
        with_other.insert(other.slot);
        let after = chosen.with(OptionalPick {
            required: 0,
            ..other.counted()
        });
        let rest: Vec<_> = if needs_greater || needs_partner {
            // Those passed over may still be company.
            let rest = others.iter().enumerate();
            rest.filter(|&(place, _)| place != at)
                .map(|(_, &pick)| pick)
                .collect()
        } else {
            others[at + 1..].to_vec()
        };
        if pays_for_the_rest(s, t, costs, limit, after, with_other, paying + 1, &rest)? {
            return Ok(true);
        }
    }
    Ok(false)
}
