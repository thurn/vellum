//! The enumerating reference's model of costs to attack that are not mana (see [CR 508.1h]):
//! whether a set of attackers can be paid for with different permanents, found by trying every
//! one for each. It shares no code with `combat::attack_parts`, which matches them by augmenting
//! paths, but for which costs a creature owes and which permanents each accepts.
//!
//! [CR 508.1h]: https://yawgatog.com/resources/magic-rules/#R5081h
//!
//! Implements: none. Reference enumeration for the declaration of attackers.

use crate::bitboard::Bitboard;
use crate::casting::parts::outside_casting;
use crate::continuous::combat_rules::attack_tolls;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::State;
use crate::table::GameTable;
use vellum_card::{CostAction, Measure};

/// Who pays for the creature in `slot` to attack: the active player who controls it.
pub(super) fn payer<L: Layout>(s: &State<L>, slot: L::Slot) -> Seat {
    if s.shares_turns() {
        s.controller(slot)
    } else {
        s.turn().active()
    }
}

/// Whether the creature in `slot` owes a cost to attack that is not mana.
pub(super) fn owes<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    !costs(s, t, payer(s, slot), slot, false).is_empty()
}

fn in_combat<L: Layout>(s: &State<L>, slot: L::Slot) -> bool {
    s.object(slot).is_attacking() || s.object(slot).is_blocking()
}

/// What can pay each permanent that the creature in `slot` of `player` owes to attack or, with
/// `blocking`, to block, and whether it is tapped.
fn costs<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    blocking: bool,
) -> Vec<(Bitboard<L::Slot>, bool)> {
    let mut owed = Vec::new();
    for toll in attack_tolls::owed_by(s, t, slot, blocking) {
        if let Some((action, chosen)) = toll.cost.paid_to_attack()
            && let Measure::Count(n) = chosen.measure
        {
            let taps = action == CostAction::Tap;
            // A creature that is tapped for it is neither attacking nor blocking.
            let able = outside_casting(s, t, player, toll.source, action, chosen)
                .filter(|slot| !(taps && in_combat(s, slot)));
            let times = toll.times.saturating_mul(u64::from(n));
            let times = times.min(s.each_token(able).count().saturating_add(1));
            owed.extend((0..times).map(|_| (able, taps)));
        }
    }
    owed
}

/// How many permanents `player` owes for `chosen`, their creatures.
pub(super) fn owed<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    chosen: &[L::Slot],
) -> u32 {
    let owed = (chosen.iter())
        .flat_map(|&slot| costs(s, t, player, slot, false))
        .count();
    u32::try_from(owed).unwrap_or(u32::MAX)
}

/// Whether `player` can pay what `chosen`, their creatures, owe, each permanent once.
pub(super) fn payable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    chosen: &[L::Slot],
) -> bool {
    payable_with(s, t, (player, false), chosen, &mut |_| Some(true)).unwrap_or(true)
}

/// Whether what the creatures of `chosen` of `player` owe to attack, or with `blocking` to block, can
/// be paid so that `mana` holds of the creatures tapped for it, which make none. Nothing else that
/// pays is given to it. `None` where that isn't known.
pub(super) fn payable_with<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    (player, blocking): (Seat, bool),
    chosen: &[L::Slot],
    mana: &mut dyn FnMut(Bitboard<L::Slot>) -> Option<bool>,
) -> Option<bool> {
    let owed: Vec<_> = (chosen.iter())
        .flat_map(|&slot| costs(s, t, player, slot, blocking))
        .collect();
    let taps = owed.iter().any(|&(_, taps)| taps);
    let (mut known, mut asked) = (true, Vec::new());
    let paid = every_way(s, &owed, chosen, &mut Vec::new(), &mut |taken| {
        let mut taken: Vec<L::Slot> = if taps { taken.to_vec() } else { Vec::new() };
        vellum_kernel::sorting::sort(&mut taken);
        if asked.contains(&taken) {
            return false;
        }
        let answer = mana(taken.iter().copied().collect());
        asked.push(taken);
        known &= answer.is_some();
        answer.unwrap_or(false)
    });
    (known || paid).then_some(paid)
}

/// Whether blocking with the creature in `slot` of `player` costs permanents.
pub(super) fn owes_to_block<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
) -> bool {
    !costs(s, t, player, slot, true).is_empty()
}

/// Whether `finally` holds for some choice of a permanent for each of `owed`, those of `taken` being used. A
/// permanent that is tapped is none of the `chosen` creatures.
fn every_way<L: Layout>(
    s: &State<L>,
    owed: &[(Bitboard<L::Slot>, bool)],
    chosen: &[L::Slot],
    taken: &mut Vec<L::Slot>,
    finally: &mut dyn FnMut(&[L::Slot]) -> bool,
) -> bool {
    let Some((&(able, taps), rest)) = owed.split_first() else {
        return finally(taken);
    };
    let mut able = (s.battlefield().iter().copied()).filter(|&slot| able.contains(slot));
    able.any(|slot| {
        let times = |among: &[L::Slot]| among.iter().filter(|&&other| other == slot).count() as u64;
        let used = times(taken) + if taps { times(chosen) } else { 0 };
        if used >= s.multiplicity(slot) {
            return false;
        }
        taken.push(slot);
        let works = every_way(s, rest, chosen, taken, finally);
        taken.pop();
        works
    })
}
