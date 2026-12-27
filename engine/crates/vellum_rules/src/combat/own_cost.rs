//! Costs of mana that a creature's own rules put on attacking and blocking with it
//! ([`Governed::CombatCost`]), as "This creature can't attack or block unless you pay {2}." makes
//! one. Its controller pays once for each such creature declared as an attacker (see
//! [CR 508.1h]) or as a blocker (see [CR 509.1d]), whatever it attacks and however many
//! attackers it blocks. A creature put onto the battlefield attacking or blocking was never
//! declared, so nothing is paid for it.
//!
//! These costs are part of the total that [`super::attack_cost`] and [`super::block_cost`] find
//! payable and then have paid. A creature that owes one is offered only while the total with it
//! can be paid, and no requirement makes its controller declare it (see [CR 508.1d], see
//! [CR 509.1c]).
//!
//! A game with no such cost asks one test of its table ([`possible`]).
//!
//! [CR 508.1d]: https://yawgatog.com/resources/magic-rules/#R5081d
//! [CR 508.1h]: https://yawgatog.com/resources/magic-rules/#R5081h
//! [CR 509.1c]: https://yawgatog.com/resources/magic-rules/#R5091c
//! [CR 509.1d]: https://yawgatog.com/resources/magic-rules/#R5091d
//!
//! Implements: none. The combat module declares the rules of declaring attackers and blockers.

use vellum_card::{Governed, ManaCost};

use super::attack_cost::plus;
use super::attackable;
use crate::bitboard::Bitboard;
use crate::continuous::combat_rules::{
    add_checked, combat_requirement_count, combat_rules_on, times,
};
use crate::fixed::Full;
use crate::layout::Layout;
use crate::state::{RuleKind, Rules, State};
use crate::table::GameTable;

/// Whether some card of the game makes a creature cost mana to attack or block with.
#[inline]
pub(crate) fn possible(t: &GameTable) -> bool {
    !t.rules_of(RuleKind::CombatCost).is_empty()
}

/// Whether the creature in `slot` can't attack or block unless its controller pays mana.
#[inline]
pub(crate) fn owes<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    possible(t) && !of(s, t, slot).is_ok_and(ManaCost::is_zero)
}

/// What declaring the creature in `slot` as an attacker or a blocker costs its controller: the sum
/// over each ability that says so, its own or of an Aura or Equipment attached to it.
#[cold]
#[inline(never)]
pub(super) fn of<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> Result<ManaCost, Full> {
    let mut sum = ManaCost::NONE;
    let in_force = combat_rules_on(s, t, slot).common(t.rules_of(RuleKind::CombatCost));
    for id in in_force.iter() {
        let Governed::CombatCost(_, cost) = t.rule(id).what else {
            unreachable!("a rule of kind `CombatCost`");
        };
        // A rule is numbered once for the game, so what makes it is counted, not the rule.
        for _ in 0..combat_requirement_count(s, t, slot, Rules::NONE.with(id)) {
            sum = add_checked(sum, cost)?;
        }
    }
    Ok(sum)
}

/// What the creatures of `declared` cost their controller together. Of a stack of tokens not
/// attacking or blocking yet, one is about to be declared.
#[cold]
#[inline(never)]
pub(super) fn total<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    declared: Bitboard<L::Slot>,
) -> Result<ManaCost<L::Mana>, Full> {
    let mut sum = times(ManaCost::NONE, 0)?;
    if !possible(t) {
        return Ok(sum);
    }
    for &slot in (s.battlefield().iter()).filter(|&&slot| declared.contains(slot)) {
        let cost = of(s, t, slot)?;
        if cost.is_zero() {
            continue;
        }
        let in_combat = s.object(slot).is_attacking() || s.object(slot).is_blocking();
        let creatures = if in_combat { s.multiplicity(slot) } else { 1 };
        sum = plus(sum, times(cost, creatures)?)?;
    }
    Ok(sum)
}

/// The creatures of `slots`, each token of a stack listed by itself, up to more of one stack than
/// any player pays for.
pub(super) fn each<L: Layout>(s: &State<L>, slots: Bitboard<L::Slot>) -> Vec<L::Slot> {
    const MOST: u64 = 64;
    let tokens = |slot| usize::try_from(s.multiplicity(slot).min(MOST)).unwrap_or(1);
    (s.battlefield().iter().copied())
        .filter(|&slot| slots.contains(slot))
        .flat_map(|slot| std::iter::repeat_n(slot, tokens(slot)))
        .collect()
}

/// What `payers` cost their controller together, a stack being listed once for each of its tokens
/// that is declared.
#[cold]
#[inline(never)]
pub(super) fn of_each<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    payers: &[L::Slot],
) -> Result<ManaCost<L::Mana>, Full> {
    let mut sum = times(ManaCost::NONE, 0)?;
    for &slot in payers {
        sum = plus(sum, times(of(s, t, slot)?, 1)?)?;
    }
    Ok(sum)
}

/// Whether the creature in `slot` can't be declared as an attacker because its controller can't
/// pay for it beside the attackers already chosen, for a client to say why.
pub(super) fn cant_attack<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    owes(s, t, slot) && attackable::payable(s, t, slot).is_ok_and(|payable| !payable)
}
