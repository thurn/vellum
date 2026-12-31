//! How a creature's combat damage is divided among the creatures it is blocked by or blocks,
//! once its controller has chosen which of them take lethal damage.
//!
//! Implements: none. The combat damage module declares the rules of dividing it.

use vellum_kernel::{Number as _, UnsignedNumber as _};

use super::over_planeswalkers::tramples;
use super::{assigned, division, lethal_damage, lethal_targets, recipients};
use crate::bitboard::Bitboard;
use crate::card::Keywords;
use crate::combat::has;
use crate::decision::{Candidates, Choice, Decision, Opt};
use crate::layout::{Layout, Queue};
use crate::state::{BATTLEFIELD, Pending, State};
use crate::table::GameTable;

type Shares<L> = <L as Layout>::Queue<(<L as Layout>::Slot, <L as Layout>::Count), BATTLEFIELD>;

/// Assigns lethal damage to the chosen creatures and distributes any remainder in battlefield
/// order. Slots reflect the deal and shuffles, so ordering by slot would make the outcome depend
/// on the seed. Each recipient gets at most one entry, so the queue fits every recipient.
///
/// An attacker with trample ([CR 702.19b]) assigns what is left once every blocker is assigned
/// lethal damage to what it attacks, a lone blocker taking lethal damage only: "Once all those
/// blocking creatures are assigned lethal damage, any excess damage is assigned as its
/// controller chooses among those blocking creatures and the player, planeswalker, or battle the
/// creature is attacking." Of those choices only the most to what it attacks is offered:
/// damage over lethal on a blocker changes nothing that the cards of the pool read. With no
/// blocker left, it all goes to what it attacks ([CR 702.19d]): "If an attacking creature with
/// trample or trample over planeswalkers is blocked, but there are no creatures blocking it when
/// damage is assigned, its damage is assigned to the defending player and/or planeswalker as
/// though all blocking creatures have been assigned lethal damage."
///
/// [CR 702.19b]: https://yawgatog.com/resources/magic-rules/#R70219b
/// [CR 702.19d]: https://yawgatog.com/resources/magic-rules/#R70219d
pub(super) fn divide_among<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    recipients: Bitboard<L::Slot>,
    mut left: L::Count,
    trample: bool,
    deathtouch: bool,
    killed: Bitboard<L::Slot>,
) -> (Shares<L>, L::Count) {
    let mut out: Shares<L> = Default::default();
    let entered = |set: Bitboard<L::Slot>| {
        s.battlefield()
            .iter()
            .copied()
            .filter(move |&b| set.contains(b))
    };
    for b in entered(killed) {
        let n = lethal_damage(s, t, b, deathtouch).min(left);
        left -= n;
        out.push_bounded((b, n));
    }
    if trample && killed == recipients {
        return (out, left);
    }
    if let Some(first) = out.as_mut_slice().first_mut() {
        first.1 += left;
        return (out, L::Count::ZERO);
    }
    for b in entered(recipients & !killed) {
        let lethal = lethal_damage(s, t, b, deathtouch).max(L::Count::ONE);
        let n = (lethal - L::Count::ONE).min(left);
        left -= n;
        if !n.is_zero() {
            out.push_bounded((b, n));
        }
    }
    (out, L::Count::ZERO)
}

type DamageShares<L> = Vec<(<L as Layout>::Slot, <L as Layout>::Count)>;

/// The division CR 510.1c will apply when the attacker "assigns its combat damage
/// to those creatures divided as its controller chooses among them" (CR 510.1d
/// gives the corresponding rule for blockers). Includes creatures receiving zero.
/// Trample damage to what was attacked is the remainder (CR 702.19b).
pub fn combat_damage_shares<L: Layout>(
    s: &State<L>,
    t: &GameTable,
) -> Option<(L::Slot, DamageShares<L>)> {
    let Pending::CombatDamage { source, lethal, .. } = s.pending() else {
        return None;
    };
    let source = *source;
    let recipients = recipients(s, source);
    let (shares, _) = divide_among(
        s,
        t,
        recipients,
        assigned(s, t, source),
        tramples(s, t, source),
        has(s, source, Keywords::DEATHTOUCH),
        lethal_targets(source, lethal.as_slice()),
    );
    let result = s
        .battlefield()
        .iter()
        .copied()
        .filter(|&slot| recipients.contains(slot))
        .map(|slot| {
            let amount = shares.iter().find(|&&(recipient, _)| recipient == slot);
            (slot, amount.map_or(L::Count::ZERO, |(_, amount)| *amount))
        })
        .collect();
    Some((source, result))
}

/// The smart-stop recommendation for the next pick. Prefer killing more creatures by taking
/// the cheapest lethal assignment first, breaking ties by power. The pick can be silent if it
/// is the only distinct lethal pick or all killable recipients fit.
pub fn preferred_damage<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    d: &Decision<L>,
) -> Option<(Choice, bool)> {
    let Pending::CombatDamage {
        source,
        lethal: chosen,
        ..
    } = s.pending()
    else {
        return None;
    };
    let Candidates::Options(options) = &d.candidates else {
        return None;
    };
    let deathtouch = has(s, *source, Keywords::DEATHTOUCH);
    let (_, unpicked, left) = division(s, t, *source, chosen.as_slice(), deathtouch);
    let cost: u64 = unpicked.one_per_stack().sum(|slot| {
        let cost = lethal_damage(s, t, slot, deathtouch).to_u64();
        if cost <= left { cost } else { 0 }
    });
    let picks = options.iter().enumerate().filter_map(|(i, option)| {
        let Opt::Lethal(slot) = *option else {
            return None;
        };
        Some((
            Choice::at(i),
            lethal_damage(s, t, slot, deathtouch),
            s.derived(slot).power,
        ))
    });
    let unambiguous = cost <= left || picks.clone().count() == 1;
    picks
        .min_by_key(|&(_, cost, power)| (cost, std::cmp::Reverse(power)))
        .map(|(pick, _, _)| (pick, unambiguous))
}
