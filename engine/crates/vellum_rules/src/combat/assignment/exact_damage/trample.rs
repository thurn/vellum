//! Checking the lethal assignments that let damage trample over.

use vellum_kernel::Number as _;

use super::{assigned, assigns_now, by_defender, freely, over_planeswalkers};
use crate::bitboard::Bitboard;
use crate::card::Keywords;
use crate::combat::has;
use crate::continuous::rule_change;
use crate::layout::{Layout, Queue};
use crate::state::{AttackTarget, DamageDivision, State};
use crate::table::{Capability, GameTable};

/// Under [CR 702.19b], "When checking for assigned lethal damage, take into account damage already
/// marked on the creature and damage from other creatures that’s being assigned during the
/// same combat damage step". A trampler can leave a blocker short of lethal if another
/// attacker can make up the difference. Honor the choices that already sent excess damage to
/// a player or planeswalker when offering later shares. One point from any source with
/// deathtouch is lethal (see CR 702.2c).
///
/// [CR 702.19b]: https://yawgatog.com/resources/magic-rules/#R70219b
pub(super) fn allows<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    division: &DamageDivision<L>,
    recipient: L::Slot,
    amount: L::Count,
) -> bool {
    // Divided freely, any of it may go to any creature or to the player, lethal or not.
    let shares = division.shares.as_slice();
    if freely::divides(shares, division.source) {
        return true;
    }
    let mut other_recipients = division.recipients;
    other_recipients.remove(recipient);
    let left = division.remaining - amount;
    let spills = !left.is_zero() && other_recipients.is_empty();
    if spills && !may_spill(s, t, division.source) {
        return false;
    }
    if !s.object(division.source).is_attacking() {
        return true;
    }

    let mut required = if spills {
        freely::among(s, shares, division.source)
    } else {
        Bitboard::EMPTY
    };
    for share in division
        .shares
        .iter()
        .filter(|share| share.target.is_none() && !freely::divides(shares, share.source))
    {
        required |= freely::among(s, shares, share.source);
    }
    if required.is_empty() {
        return true;
    }
    let deathtouch_possible = t.can(Capability::Deathtouch);
    let has_deathtouch = |source| has(s, source, Keywords::DEATHTOUCH);
    let mut needs = blocker_needs(
        s,
        t,
        division,
        recipient,
        amount,
        required,
        deathtouch_possible,
    );
    if needs.is_empty() {
        return true;
    }

    let current = (division.source, left.to_i64(), other_recipients);
    let unassigned = s.battlefield().iter().copied().filter_map(|slot| {
        if slot == division.source
            || division.done.contains(slot)
            || !s.object(slot).is_attacking()
            || !assigns_now(s, slot)
        {
            return None;
        }
        Some((
            slot,
            assigned(s, t, slot).to_i64(),
            freely::among(s, shares, slot) & required,
        ))
    });
    let donors = std::iter::once(current)
        .chain(unassigned)
        .filter(|(_, amount, blockers)| *amount > 0 && !blockers.is_empty());
    let mut ordinary = Vec::new();
    let mut deathtouch = Vec::new();
    for (source, amount, targets) in donors {
        if deathtouch_possible && has_deathtouch(source) {
            deathtouch.push((amount, targets));
        } else {
            ordinary.push((amount, targets));
        }
    }
    if deathtouch.is_empty() {
        let plain: Vec<_> = needs
            .iter()
            .map(|&(slot, missing, _)| (slot, missing))
            .collect();
        return can_assign(&plain, &ordinary);
    }
    let unit_needs: Vec<_> = needs
        .iter()
        .map(|&(slot, missing, each)| (slot, missing / each + i64::from(missing % each != 0)))
        .collect();
    if can_assign(&unit_needs, &deathtouch) {
        return true;
    }
    !ordinary.is_empty() && assign_deathtouch(&mut needs, &ordinary, &mut deathtouch, 0)
}

/// Remaining damage each blocker in `required` still needs for lethal, together with the lethal
/// damage one token of its stack requires. Each point of deathtouch damage covers one token of a
/// stack (see CR 702.2c).
fn blocker_needs<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    division: &DamageDivision<L>,
    recipient: L::Slot,
    amount: L::Count,
    required: Bitboard<L::Slot>,
    deathtouch_possible: bool,
) -> Vec<(L::Slot, i64, i64)> {
    let has_deathtouch = |source| has(s, source, Keywords::DEATHTOUCH);
    s.battlefield()
        .iter()
        .copied()
        .filter_map(|slot| {
            if !required.contains(slot) {
                return None;
            }
            let each = (rule_change::lethal_total(s, t, slot, s.derived(slot).toughness)
                - vellum_kernel::Number::to_i64(s.object(slot).damage()))
            .max(0);
            let tokens = i64::try_from(s.multiplicity(slot)).unwrap_or(i64::MAX);
            let (mut dt_assigned, mut ord_assigned) = (0_i64, 0_i64);
            if slot == recipient {
                let written = amount.to_i64();
                if deathtouch_possible && has_deathtouch(division.source) {
                    dt_assigned = dt_assigned.saturating_add(written);
                } else {
                    ord_assigned = ord_assigned.saturating_add(written);
                }
            }
            for share in division
                .shares
                .iter()
                .filter(|share| share.target == Some(slot))
            {
                let n = share.amount.to_i64();
                if deathtouch_possible && has_deathtouch(share.source) {
                    dt_assigned = dt_assigned.saturating_add(n);
                } else {
                    ord_assigned = ord_assigned.saturating_add(n);
                }
            }
            let tokens_left = tokens.saturating_sub(dt_assigned);
            let missing = each.saturating_mul(tokens_left) - ord_assigned;
            (missing > 0).then_some((slot, missing, each))
        })
        .collect()
}

/// Whether damage of `source` past its blockers has somewhere to go: it has trample, what it attacks
/// is still there or its controller is, and no other player divides its damage "among any of the
/// creatures blocking it" ([`by_defender`]).
fn may_spill<L: Layout>(s: &State<L>, t: &GameTable, source: L::Slot) -> bool {
    over_planeswalkers::tramples(s, t, source)
        && by_defender::assigner(s, t, source).is_none()
        && (!(s.object(source).attack_target()).is_none_or(AttackTarget::is_removed)
            || over_planeswalkers::past_blockers(s, t, source).is_some())
}

/// Tries the blockers that can take a deathtouch point. Each point covers one token of a
/// blocker's stack (reducing its remaining need by one token's lethal damage), and can only do so
/// once. For each such assignment, check whether ordinary damage can supply the remaining needs.
fn assign_deathtouch<S: crate::ids::SlotId>(
    needs: &mut [(S, i64, i64)],
    ordinary: &[(i64, Bitboard<S>)],
    deathtouch: &mut [(i64, Bitboard<S>)],
    first: usize,
) -> bool {
    if let [(blocker, missing, each)] = needs {
        let dt: i64 = deathtouch
            .iter()
            .filter(|(_, targets)| targets.contains(*blocker))
            .map(|(amount, _)| *amount)
            .sum();
        let left = (*missing - dt.saturating_mul(*each)).max(0);
        return left == 0 || can_assign(&[(*blocker, left)], ordinary);
    }
    let plain: Vec<_> = needs
        .iter()
        .map(|&(slot, missing, _)| (slot, missing))
        .collect();
    if can_assign(&plain, ordinary) {
        return true;
    }
    for i in first..needs.len() {
        let (blocker, missing, each) = needs[i];
        if missing == 0 {
            continue;
        }
        for j in 0..deathtouch.len() {
            let (power, targets) = deathtouch[j];
            if power == 0 || !targets.contains(blocker) {
                continue;
            }
            needs[i].1 = (missing - each).max(0);
            deathtouch[j].0 -= 1;
            let next = if needs[i].1 > 0 { i } else { i + 1 };
            if assign_deathtouch(needs, ordinary, deathtouch, next) {
                return true;
            }
            deathtouch[j].0 = power;
            needs[i].1 = missing;
        }
    }
    false
}

/// Finds a legal allocation of the power still available to the blockers that must
/// receive lethal damage. Each unit assigned uses only one attacker's power.
fn can_assign<S: crate::ids::SlotId>(needs: &[(S, i64)], donors: &[(i64, Bitboard<S>)]) -> bool {
    if let [(blocker, need)] = needs {
        return donors
            .iter()
            .filter(|(_, targets)| targets.contains(*blocker))
            .map(|(amount, _)| *amount)
            .sum::<i64>()
            >= *need;
    }

    let mut available: Vec<_> = donors.iter().map(|(amount, _)| *amount).collect();
    let mut assigned = vec![vec![0_i64; needs.len()]; donors.len()];
    let mut visited = vec![false; donors.len()];
    for (target, &(_, mut needed)) in needs.iter().enumerate() {
        while needed > 0 {
            visited.fill(false);
            let added = supply(
                needs,
                donors,
                &mut assigned,
                &mut available,
                &mut visited,
                target,
                needed,
            );
            if added == 0 {
                return false;
            }
            needed -= added;
        }
    }
    true
}

/// Supplies up to `limit` damage to one blocker. If the only attacker who can supply
/// it was already assigned elsewhere, try to replace that assignment with another
/// attacker's damage.
fn supply<S: crate::ids::SlotId>(
    needs: &[(S, i64)],
    donors: &[(i64, Bitboard<S>)],
    assigned: &mut [Vec<i64>],
    available: &mut [i64],
    visited: &mut [bool],
    target: usize,
    limit: i64,
) -> i64 {
    for (donor, &(_, legal)) in donors.iter().enumerate() {
        if visited[donor] || !legal.contains(needs[target].0) {
            continue;
        }
        visited[donor] = true;
        let free = available[donor].min(limit);
        if free > 0 {
            available[donor] -= free;
            assigned[donor][target] += free;
            return free;
        }
        for other in 0..needs.len() {
            let replace = assigned[donor][other].min(limit);
            if other == target || replace == 0 {
                continue;
            }
            let supplied = supply(needs, donors, assigned, available, visited, other, replace);
            if supplied > 0 {
                assigned[donor][other] -= supplied;
                assigned[donor][target] += supplied;
                return supplied;
            }
        }
    }
    0
}

#[cfg(test)]
mod tests {
    use super::{assign_deathtouch, can_assign};
    use crate::bitboard::Bitboard;
    use crate::ids::{Slot, SlotId as _};

    #[test]
    fn one_deathtouch_point_only_covers_one_blocker_for_trample() {
        let first = Slot::from_index(0);
        let second = Slot::from_index(1);
        let both = Bitboard::single(first) | Bitboard::single(second);
        let needs = [(first, 2, 2), (second, 5, 5)];
        assert!(assign_deathtouch(
            &mut { needs },
            &[(2, both)],
            &mut [(1, both)],
            0
        ));
        assert!(!assign_deathtouch(
            &mut { needs },
            &[(1, both)],
            &mut [(1, both)],
            0
        ));
    }

    #[test]
    fn one_deathtouch_point_covers_only_one_token_of_a_stack() {
        let stack = Slot::from_index(0);
        let only = Bitboard::single(stack);
        // Three 2/2 tokens need 6 ordinary damage; 1 deathtouch point covers one token, leaving 4.
        let needs = [(stack, 6, 2)];
        assert!(assign_deathtouch(
            &mut { needs },
            &[(4, only)],
            &mut [(1, only)],
            0
        ));
        assert!(!assign_deathtouch(
            &mut { needs },
            &[(3, only)],
            &mut [(1, only)],
            0
        ));
    }

    #[test]
    fn one_trampler_can_replace_anothers_assignment_to_free_damage() {
        let first = Slot::from_index(0);
        let second = Slot::from_index(1);
        let needs = [(first, 2), (second, 3)];
        let both = Bitboard::single(first) | Bitboard::single(second);
        assert!(can_assign(
            &needs,
            &[(3, both), (2, Bitboard::single(first))]
        ));
        assert!(!can_assign(
            &needs,
            &[(2, both), (3, Bitboard::single(first))]
        ));
    }
}
