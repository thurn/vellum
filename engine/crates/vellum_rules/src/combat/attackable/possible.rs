//! Which creatures could attack as a declare attackers step begins, for a card that spares those that
//! couldn't ([`vellum_card::Filter::CouldHaveAttackedThisTurn`]).
//!
//! Implements: none. The combat module declares the rules of declaring attackers (CR 508.1).

use vellum_card::Stat;

use super::super::{attack_cost, eligible_attackers, requirements};
use crate::bitboard::Bitboard;
use crate::fixed::Full;
use crate::layout::{Layout, Queue as _};
use crate::state::{RuleKind, State};
use crate::table::{Capability, GameTable};

/// Notes each creature that could be declared as an attacker as this declare attackers step begins
/// ([`State::note_could_attack`]), in a game with a card that asks. What was tapped or had summoning
/// sickness by then couldn't (see CR 508.1a), and neither could one that a restriction holds back
/// (see CR 508.1c), whatever its controller could have done about it.
#[inline]
pub(crate) fn note<L: Layout>(s: &mut State<L>, t: &GameTable) -> Result<(), Full> {
    if t.can(Capability::ReadsPossibleAttackers) {
        note_each(s, t)?;
    }
    Ok(())
}

#[cold]
#[inline(never)]
fn note_each<L: Layout>(s: &mut State<L>, t: &GameTable) -> Result<(), Full> {
    let eligible: Bitboard<L::Slot> = eligible_attackers::<L, false>(s, t).collect();
    for i in 0..s.battlefield().len() {
        let slot = s.battlefield()[i];
        if eligible.contains(slot) && could_attack(s, t, slot, eligible)? {
            s.note_could_attack(slot)?;
        }
    }
    Ok(())
}

/// Whether the creature in `slot`, one of the `eligible` attackers, could attack something: a
/// player, planeswalker or battle that nothing bars it from, at a cost its controller can pay, and
/// with the creatures beside it that it can't attack without.
fn could_attack<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    eligible: Bitboard<L::Slot>,
) -> Result<bool, Full> {
    if !t.rules_of(RuleKind::Alone).is_empty() && !has_company(s, t, slot, eligible) {
        return Ok(false);
    }
    if attack_cost::possible(t) {
        return super::payable(s, t, slot);
    }
    Ok(!super::targets(s, t, slot)?.as_slice().is_empty())
}

/// Whether the creature in `slot` needs no other attacker, or has enough of them among `eligible`: as
/// many as it can't attack without, and one with greater power or of some kind if it can't attack
/// without one. A
/// creature that can only attack alone is no company for another (see CR 508.1c).
fn has_company<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    eligible: Bitboard<L::Slot>,
) -> bool {
    let needed = requirements::company_to_attack(s, t, slot);
    let needs_greater = requirements::needs_greater_power_to_attack(s, t, slot);
    if needed < 2 && !needs_greater {
        return true;
    }
    if requirements::only_attacks_alone(s, t, slot) {
        return false;
    }
    let company =
        |other: L::Slot| eligible.contains(other) && !requirements::only_attacks_alone(s, t, other);
    // The tokens of one stack are company for each other.
    let count: u64 = (s.battlefield().iter())
        .filter(|&&other| company(other))
        .map(|&other| s.multiplicity(other))
        .sum();
    let power = |slot| s.filter_stat(t, slot, Stat::Power);
    count >= u64::from(needed)
        && (!needs_greater || eligible.any(|other| company(other) && power(other) > power(slot)))
        && requirements::has_partners(s, t, slot, &company)
}
