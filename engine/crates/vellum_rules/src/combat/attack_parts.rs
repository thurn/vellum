//! Costs to attack that are not mana (see [CR 508.1h]), as "This creature can't attack unless you
//! return an enchantment you control to its owner's hand." makes one
//! ([`Governed::AttackCostPart`]): "Costs may include paying mana, tapping permanents,
//! sacrificing permanents, discarding cards, and so on."
//!
//! Each attacker that says so owes its own cost, whatever it attacks, and one permanent pays for
//! only one of them. A creature is offered as an attacker only while its cost can be paid beside
//! those of the attackers already chosen ([`cant_pay`]), so a declaration never has to be undone.
//! Once the attackers have tapped and any mana they cost is paid ([`super::attack_cost`]), the
//! active player chooses the permanents one at a time ([`decision`], [`answer`]). They pay
//! together, and then the attack is announced (see [CR 508.1j]): "Once the player has enough mana
//! in their mana pool, they pay all costs in any order. Partial payments are not allowed."
//!
//! A game with no such cost asks one test of its table.
//!
//! [CR 508.1h]: https://yawgatog.com/resources/magic-rules/#R5081h
//! [CR 508.1j]: https://yawgatog.com/resources/magic-rules/#R5081j
//!
//! Implements: none. The combat module declares the rules of declaring attackers.

use vellum_card::{Chosen, CostAction, Governed, Measure};

use super::attack_cost::attacking;
use super::defenders::attack_cost_most;
use crate::bitboard::Bitboard;
use crate::card::Prompt;
use crate::casting::parts;
use crate::continuous::combat_rules::combat_rules_on;
use crate::continuous::layers;
use crate::decision::{Decision, DecisionKind};
use crate::engine::collapse;
use crate::fixed::Full;
use crate::layout::Layout;
use crate::replacement::event::Sink;
use crate::state::{Pending, RuleKind, State};
use crate::table::GameTable;

/// One permanent owed: the attacker whose cost it is part of, what is done to it, and which
/// permanents can pay it. A cost of two permanents is owed as two of these.
#[derive(Clone, Copy)]
struct Owed<L: Layout> {
    attacker: L::Slot,
    action: CostAction,
    chosen: &'static Chosen,
    able: Bitboard<L::Slot>,
}

/// Whether the creature in `slot` can't attack unless its controller pays a cost that is not
/// mana. No requirement to attack makes a player pay it (see [CR 508.1d]): "If a creature can't
/// attack unless a player pays a cost, that player is not required to pay that cost, even if
/// attacking with that creature would increase the number of requirements being obeyed."
///
/// [CR 508.1d]: https://yawgatog.com/resources/magic-rules/#R5081d
#[inline]
pub(crate) fn owes<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    let of_kind = t.rules_of(RuleKind::AttackCostPart);
    !of_kind.is_empty() && !combat_rules_on(s, t, slot).common(of_kind).is_empty()
}

/// Whether the creature in `slot` owes such a cost that can't be paid beside those of the
/// attackers already chosen (see [CR 508.1c]): "effects that say a creature can't attack, or that
/// it can't attack unless some condition is met".
///
/// [CR 508.1c]: https://yawgatog.com/resources/magic-rules/#R5081c
#[inline]
pub(super) fn cant_pay<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    owes(s, t, slot) && !payable_with(s, t, slot)
}

#[cold]
#[inline(never)]
fn payable_with<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    let mut attackers = attacking(s);
    attackers.insert(slot);
    let owed = owed(s, t, attackers);
    let most = attack_cost_most(s);
    // No more than the active player has not refused to pay for this attack.
    (most == u8::MAX || owed.len() <= usize::from(most)) && payable(s, &owed)
}

/// The permanents the creatures of `attackers` owe, in battlefield order of the attackers.
fn owed<L: Layout>(s: &State<L>, t: &GameTable, attackers: Bitboard<L::Slot>) -> Vec<Owed<L>> {
    let of_kind = t.rules_of(RuleKind::AttackCostPart);
    let mut owed = Vec::new();
    if of_kind.is_empty() {
        return owed;
    }
    let player = s.turn().active();
    for &attacker in (s.battlefield().iter()).filter(|&&slot| attackers.contains(slot)) {
        for id in combat_rules_on(s, t, attacker).common(of_kind).iter() {
            let Governed::AttackCostPart { cost, .. } = t.rule(id).what else {
                unreachable!("a rule of kind `AttackCostPart`");
            };
            let Some((action, chosen)) = cost.paid_to_attack() else {
                unreachable!("the card table refuses any other cost to attack");
            };
            let Measure::Count(n) = chosen.measure else {
                unreachable!("a cost to attack pays with a number of permanents");
            };
            let able = parts::outside_casting(s, t, player, attacker, action, chosen);
            for _ in 0..n {
                owed.push(Owed {
                    attacker,
                    action,
                    chosen,
                    able,
                });
            }
        }
    }
    owed
}

/// Gives each of `rows` a column of its own that `fits` it, by augmenting paths: the row each of
/// `columns` is given to, or `None` if some row has none left.
fn matched(
    rows: usize,
    columns: usize,
    fits: &dyn Fn(usize, usize) -> bool,
) -> Option<Vec<Option<usize>>> {
    fn augment(
        row: usize,
        fits: &dyn Fn(usize, usize) -> bool,
        given: &mut [Option<usize>],
        seen: &mut [bool],
    ) -> bool {
        for column in 0..given.len() {
            if seen[column] || !fits(row, column) {
                continue;
            }
            seen[column] = true;
            if given[column].is_none_or(|other| augment(other, fits, given, seen)) {
                given[column] = Some(row);
                return true;
            }
        }
        false
    }
    let mut given = vec![None; columns];
    (0..rows)
        .all(|row| augment(row, fits, &mut given, &mut vec![false; columns]))
        .then_some(given)
}

/// How many permanents `attackers` owe together.
pub(super) fn count_owed<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    attackers: Bitboard<L::Slot>,
) -> usize {
    owed(s, t, attackers).len()
}

/// Whether different permanents can pay each of `owed` (see [CR 118.3]): "A player can't pay a cost
/// without having the necessary resources to pay it fully." A stack of tokens pays for as many as
/// it has tokens.
///
/// [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183
fn payable<L: Layout>(s: &State<L>, owed: &[Owed<L>]) -> bool {
    let able = (owed.iter()).fold(Bitboard::EMPTY, |able, owed| able | owed.able);
    if s.count_objects(able) < owed.len() as u64 {
        return false;
    }
    let permanents: Vec<L::Slot> = (listed(s, able).into_iter())
        .flat_map(|slot| {
            let tokens = usize::try_from(s.multiplicity(slot)).unwrap_or(usize::MAX);
            std::iter::repeat_n(slot, tokens.min(owed.len()))
        })
        .collect();
    matched(owed.len(), permanents.len(), &|row, column| {
        owed[row].able.contains(permanents[column])
    })
    .is_some()
}

/// The permanents of `slots`, in battlefield order.
fn listed<L: Layout>(s: &State<L>, slots: Bitboard<L::Slot>) -> Vec<L::Slot> {
    (s.battlefield().iter().copied())
        .filter(|&slot| slots.contains(slot))
        .collect()
}

/// Which of `owed` each permanent of `picked` pays, or `None` if they can't each pay a different
/// one. While all of `owed` can be paid, permanents that each pay a different one are always part
/// of a full payment, so nothing more has to be asked of a pick.
fn assigned<L: Layout>(owed: &[Owed<L>], picked: &[L::Slot]) -> Option<Vec<Option<usize>>> {
    matched(picked.len(), owed.len(), &|row, column| {
        owed[column].able.contains(picked[row])
    })
}

/// Goes on once any mana the attackers cost is paid: asks the active player for the permanents
/// that `attackers` owe, or announces the attack when they owe none.
///
/// The attackers were chosen while all of it could be paid. A permanent that would have paid may be
/// gone since, sacrificed for mana or with a player who left the game. Then the last of the
/// attackers whose cost has nothing to pay it doesn't attack: "Partial payments are not allowed"
/// (see CR 508.1j).
pub(super) fn pay_then_announce<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    attackers: Bitboard<L::Slot>,
) -> Result<(), Full> {
    if t.rules_of(RuleKind::AttackCostPart).is_empty() {
        return super::finish::announce_attack(s, t, sink, attackers);
    }
    if ask(s, t, sink)? {
        return Ok(());
    }
    super::finish::announce_attack(s, t, sink, attacking(s))
}

/// Opens the question of what pays for the attackers, if they owe anything, once those that
/// can't be paid for are out of combat. Returns whether it opened one.
#[cold]
#[inline(never)]
fn ask<L: Layout>(s: &mut State<L>, t: &GameTable, sink: &mut Sink<L>) -> Result<bool, Full> {
    loop {
        let owed = owed(s, t, attacking(s));
        let Some(last) = owed.last() else {
            return Ok(false);
        };
        if payable(s, &owed) {
            s.ask(Pending::PayingPartsToAttack {
                picked: Bitboard::EMPTY,
            });
            return Ok(true);
        }
        let Some(permanent) = s.permanent_at(last.attacker) else {
            return Ok(false);
        };
        s.remove_from_combat(permanent);
        layers::refresh(s, t, sink)?;
    }
}

/// The question of [`Pending::PayingPartsToAttack`]: the next permanent that pays, among those
/// that leave the rest payable. Nothing has moved since the first was asked for, so what is owed
/// is what it was then.
#[cold]
#[inline(never)]
pub(crate) fn decision<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    picked: Bitboard<L::Slot>,
) -> Decision<L> {
    let owed = owed(s, t, attacking(s));
    let able = (owed.iter()).fold(Bitboard::EMPTY, |able, owed| able | owed.able);
    let candidates = (able & !picked).filter(|slot| {
        let mut with = picked;
        with.insert(slot);
        assigned(&owed, &listed(s, with)).is_some()
    });
    let left = owed.len().saturating_sub(picked.count() as usize);
    let purpose = (owed.first()).map_or(vellum_card::Purpose::ReturnToHandCost, |owed| {
        parts::purpose(owed.action, owed.chosen)
    });
    let prompt = Prompt::new(purpose).most(u16::try_from(left).unwrap_or(1));
    let about = (owed.iter()).map(|owed| owed.attacker).collect();
    Decision::objects(
        s.turn().active(),
        DecisionKind::ChooseObject,
        collapse(s, candidates),
        prompt,
    )
    .about(about)
}

/// Answers [`Pending::PayingPartsToAttack`] with the permanent in `slot`: asks for the next one,
/// or pays with all of them at once and announces the attack.
#[cold]
#[inline(never)]
pub(crate) fn answer<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    mut picked: Bitboard<L::Slot>,
    slot: L::Slot,
) -> Result<(), Full> {
    picked.insert(crate::zones::tokens::stack::split_one(s, sink, slot)?);
    let owed = owed(s, t, attacking(s));
    if (picked.count() as usize) < owed.len() {
        s.ask(Pending::PayingPartsToAttack { picked });
        return Ok(());
    }
    s.settle_question();
    sink.together();
    let done = pay_all(s, t, sink, &owed, picked);
    sink.apart();
    done
}

/// Pays `owed` with `picked`, each attacker's cost as one action, and announces the attack of the
/// creatures still attacking: an attacker may itself have paid (see [CR 508.1k]): "Each chosen
/// creature still controlled by the active player becomes an attacking creature."
///
/// [CR 508.1k]: https://yawgatog.com/resources/magic-rules/#R5081k
fn pay_all<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    owed: &[Owed<L>],
    picked: Bitboard<L::Slot>,
) -> Result<(), Full> {
    let player = s.turn().active();
    let permanents = listed(s, picked);
    let given = assigned(owed, &permanents).unwrap_or_default();
    let mut paying: Vec<(Owed<L>, Bitboard<L::Slot>)> = Vec::new();
    for (&owed, row) in owed.iter().zip(given) {
        let Some(row) = row else {
            continue;
        };
        let same = |(other, _): &&mut (Owed<L>, _)| {
            other.attacker == owed.attacker && std::ptr::eq(other.chosen, owed.chosen)
        };
        if let Some((_, objects)) = paying.iter_mut().find(same) {
            objects.insert(permanents[row]);
        } else {
            paying.push((owed, Bitboard::single(permanents[row])));
        }
    }
    for (owed, objects) in paying {
        sink.enter_source(|| s.object_ref(owed.attacker));
        let paid = parts::pay_with_all(s, t, sink, owed.action, owed.chosen, player, objects);
        sink.leave();
        paid?;
    }
    layers::refresh(s, t, sink)?;
    super::finish::announce_attack(s, t, sink, attacking(s))
}

/// Goes on with the question once a player has left the game. With no attacker left nothing is
/// owed. The permanents chosen may have left with their owner, so the choice begins again.
pub(super) fn settle<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
) -> Result<(), Full> {
    let attackers = attacking(s);
    s.settle_question();
    if attackers.is_empty() {
        return Ok(());
    }
    pay_then_announce(s, t, sink, attackers)
}
