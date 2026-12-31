//! Costs to attack that are not mana (see [CR 508.1h]), as "This creature can't attack unless you
//! return an enchantment you control to its owner's hand." makes one
//! ([`Governed::AttackCostPart`]): "Costs may include paying mana, tapping permanents,
//! sacrificing permanents, discarding cards, and so on."
//!
//! Each attacker that says so owes its own cost, whatever it attacks, and so does each that another
//! permanent says it of, as "Green creatures can't attack unless their controller sacrifices a land
//! of their choice for each green creature they control that's attacking." does
//! ([`attack_tolls`]). One permanent pays for only one of these costs. A creature is offered as an attacker only while its cost can be paid beside
//! those of the attackers already chosen ([`cant_pay`]), so a declaration never has to be undone.
//! "Unless you tap an untapped creature you control not declared as an attacking or blocking creature
//! this combat" ([`Governed::AttackOrBlockCostPart`]) takes a creature that then can't attack, so the
//! last one left for it is not offered as an attacker either. Costs to block are in [`blocks`].
//! Once the attackers have tapped and any mana they cost is paid ([`super::attack_cost`]), the
//! active player chooses the permanents one at a time ([`decision`], [`answer`]), but creatures to tap
//! are chosen and tapped before the mana, so that none of them is used up for it ([`tapped`]). They pay
//! together, and then the attack is announced (see [CR 508.1j]): "Once the player has enough mana
//! in their mana pool, they pay all costs in any order. Partial payments are not allowed."
//!
//! A game with no such cost asks one test of its table.
//!
//! [CR 508.1h]: https://yawgatog.com/resources/magic-rules/#R5081h
//! [CR 508.1j]: https://yawgatog.com/resources/magic-rules/#R5081j
//!
//! Implements: none. The combat module declares the rules of declaring attackers.

pub(crate) mod blocks;
mod tapped;

#[cfg(doc)]
use vellum_card::Governed;
use vellum_card::{Chosen, CostAction, Measure};

use super::defenders::attack_cost_most;
use super::shared_attack::{after, attackers_of, attacking_player, payer_of};
use crate::PlayerSet;
use crate::bitboard::Bitboard;
use crate::card::Prompt;
use crate::casting::parts;
use crate::continuous::combat_rules::attack_tolls;
use crate::continuous::layers;
use crate::decision::{Decision, DecisionKind};
use crate::engine::collapse;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::Sink;
use crate::state::{Pending, RuleKind, State};
use crate::table::GameTable;
use tapped::{any_way, taps};
pub(super) use tapped::{leaves_mana, taps_first};

/// One permanent owed: the attacker whose cost it is part of, the permanent whose ability says so,
/// what is done to the one that pays, and which permanents can pay. A cost of two permanents is owed as two of these.
#[derive(Clone, Copy)]
struct Owed<L: Layout> {
    attacker: L::Slot,
    source: L::Slot,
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
    !t.rules_of(RuleKind::AttackCostPart).is_empty()
        && !attack_tolls::owed_by(s, t, slot, false).is_empty()
}

/// Whether the creature in `slot` can't attack because a cost can't be paid beside those of the
/// attackers already chosen (see [CR 508.1c]): "effects that say a creature can't attack, or that it
/// can't attack unless some condition is met". It may owe the cost itself, or be the last creature that
/// one already chosen could tap for its own.
///
/// [CR 508.1c]: https://yawgatog.com/resources/magic-rules/#R5081c
#[inline]
pub(super) fn cant_pay<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    !t.rules_of(RuleKind::AttackCostPart).is_empty() && !payable_with(s, t, slot)
}

/// Whether every token of the stack in `slot` can attack at once beside the attackers already chosen,
/// which leaves none of them to be tapped for another's cost.
#[inline]
pub(super) fn whole_stack_fits<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    t.rules_of(RuleKind::AttackCostPart).is_empty() || {
        let player = payer_of(s, slot);
        let mut attackers = listed(s, attackers_of(s, player));
        attackers.push(slot);
        let mut owed = owed_by(s, t, player, &attackers, false);
        // Mana is owed for each token too, so where it may be, they are declared one by one.
        if taps(&owed) && tapped::mana_possible(t) {
            return false;
        }
        for one in &mut owed {
            if one.action == CostAction::Tap {
                one.able.remove(slot);
            }
        }
        payable(s, &owed, None)
    }
}

#[cold]
#[inline(never)]
fn payable_with<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    let player = payer_of(s, slot);
    let mut attackers = listed(s, attackers_of(s, player));
    attackers.push(slot);
    let mut owed = owed_by(s, t, player, &attackers, false);
    if owed.is_empty() {
        return true;
    }
    // Tapping a creature that has to attack would leave a requirement unmet that costs nothing to obey
    // (see CR 508.1d).
    for one in &mut owed {
        if one.action == CostAction::Tap {
            one.able = (one.able)
                .filter(|other| other == slot || !super::requirements::has_to_attack(s, t, other));
        }
    }
    let most = attack_cost_most(s, player);
    // No more than they have not refused to pay for this attack.
    (most == u8::MAX || owed.len() <= usize::from(most))
        && payable(s, &owed, Some(slot))
        && tapped::leaves_mana_for(s, t, &owed, slot)
}

/// The permanents that `player` owes for `attackers`, all theirs, in battlefield order of the attackers.
fn owed<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    attackers: Bitboard<L::Slot>,
) -> Vec<Owed<L>> {
    owed_by(s, t, player, &listed(s, attackers), false)
}

/// The permanents that `player` owes for `creatures`, which attack or, with `blocking`, block: one of
/// a stack of tokens that is not in combat yet. A creature that is tapped for the cost is none of them,
/// nor any other that is attacking or blocking.
fn owed_by<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    creatures: &[L::Slot],
    blocking: bool,
) -> Vec<Owed<L>> {
    let mut owed = Vec::new();
    if t.rules_of(RuleKind::AttackCostPart).is_empty() {
        return owed;
    }
    for &creature in creatures {
        for toll in attack_tolls::owed_by(s, t, creature, blocking) {
            let source = toll.source;
            let Some((action, chosen)) = toll.cost.paid_to_attack() else {
                unreachable!("the card table refuses any other cost to attack");
            };
            let Measure::Count(n) = chosen.measure else {
                unreachable!("a cost to attack pays with a number of permanents");
            };
            let mut able = parts::outside_casting(s, t, player, source, action, chosen);
            if action == CostAction::Tap {
                able = able.filter(|slot| {
                    let declared = creatures.iter().filter(|&&other| other == slot).count() as u64;
                    !super::in_combat_now(s, slot) && declared < s.multiplicity(slot)
                });
            }
            // One more than can be paid is as good as any larger number.
            let most = s.each_token(able).count().saturating_add(1);
            for _ in 0..toll.times.saturating_mul(u64::from(n)).min(most) {
                owed.push(Owed {
                    attacker: creature,
                    source,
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
pub(crate) fn matched(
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

/// Whether `player` can pay what `attackers`, all theirs, owe besides mana, whether or not they have
/// all been declared yet.
#[inline]
pub(super) fn payable_together<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    attackers: Bitboard<L::Slot>,
) -> bool {
    t.rules_of(RuleKind::AttackCostPart).is_empty()
        || payable(s, &owed(s, t, player, attackers), None)
}

/// How many permanents `player` owes for `attackers`, all theirs.
pub(super) fn count_owed<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    attackers: Bitboard<L::Slot>,
) -> usize {
    owed(s, t, player, attackers).len()
}

/// Whether different permanents can pay each of `owed` (see [CR 118.3]): "A player can't pay a cost
/// without having the necessary resources to pay it fully." A stack of tokens pays for as many as
/// it has tokens, but for the one of `declared` that is about to attack and isn't tapped too.
///
/// [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183
fn payable<L: Layout>(s: &State<L>, owed: &[Owed<L>], declared: Option<L::Slot>) -> bool {
    let able = (owed.iter()).fold(Bitboard::EMPTY, |able, owed| able | owed.able);
    if s.each_token(able).count() < owed.len() as u64 {
        return false;
    }
    let taps = owed.iter().any(|owed| owed.action == CostAction::Tap);
    let permanents: Vec<L::Slot> = (listed(s, able).into_iter())
        .flat_map(|slot| {
            let attacks = u64::from(taps && declared == Some(slot));
            let tokens = s.multiplicity(slot) - attacks;
            let tokens = usize::try_from(tokens).unwrap_or(usize::MAX);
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

/// What the attackers owe, when every part of it asks for the same thing, or `None` when they
/// differ and no one instruction names them (see CR 508.1h: "Costs may include paying mana,
/// tapping permanents, sacrificing permanents, discarding cards, and so on.").
pub(crate) fn asked<L: Layout>(
    s: &State<L>,
    t: &GameTable,
) -> Option<(CostAction, &'static Chosen)> {
    let player = attacking_player(s);
    let owed = owed(s, t, player, attackers_of(s, player));
    let first = owed.first()?;
    let same = |other: &Owed<L>| {
        other.action == first.action && other.chosen.filter == first.chosen.filter
    };
    owed.iter()
        .all(same)
        .then_some((first.action, first.chosen))
}

/// Goes on once any mana the attackers cost is paid: asks the player who pays after those of `done`
/// for the permanents that their attackers owe, or announces the attack when they owe none.
///
/// The attackers were chosen while all of it could be paid. A permanent that would have paid may be
/// gone since, sacrificed for mana or with a player who left the game. Then the last of the
/// attackers whose cost has nothing to pay it doesn't attack: "Partial payments are not allowed"
/// (see CR 508.1j).
pub(super) fn pay_then_announce<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    done: PlayerSet,
) -> Result<(), Full> {
    if !t.rules_of(RuleKind::AttackCostPart).is_empty() {
        let player = after(s, done);
        if !taps(&owed(s, t, player, attackers_of(s, player))) && ask(s, t, sink, done)? {
            return Ok(());
        }
    }
    super::attack_cost::paid(s, t, sink, done)
}

/// Whether what `player` owes for `attackers` can be paid, and their mana too with `mana_unpaid`,
/// as where creatures are tapped before it. Once the mana is paid it isn't asked for again.
fn payable_now<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    attackers: Bitboard<L::Slot>,
    mana_unpaid: bool,
) -> Result<bool, Full> {
    Ok(payable(s, &owed(s, t, player, attackers), None)
        && (!mana_unpaid
            || leaves_mana(s, t, player, attackers, &|tapped| {
                super::attack_cost::pays_without(s, t, player, attackers, tapped)
            })?))
}

/// Opens the question of what pays for the attackers of the player who pays after those of `done`, if
/// they owe anything, once those that can't be paid for are out of combat. Returns whether it opened
/// one.
#[cold]
#[inline(never)]
fn ask<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    done: PlayerSet,
) -> Result<bool, Full> {
    let player = after(s, done);
    // Creatures to tap are asked for before any mana is paid, and everything else after all of it.
    let mana_unpaid = taps(&owed(s, t, player, attackers_of(s, player)));
    loop {
        let attackers = attackers_of(s, player);
        let owed = owed(s, t, player, attackers);
        let Some(last) = owed.last() else {
            return Ok(false);
        };
        if payable_now(s, t, player, attackers, mana_unpaid)? {
            s.ask(Pending::PayingPartsToAttack {
                picked: Bitboard::EMPTY,
                done,
            });
            return Ok(true);
        }
        let mut out = last.attacker;
        for one in owed.iter().rev() {
            let rest = attackers.filter(|slot| slot != one.attacker);
            if payable_now(s, t, player, rest, mana_unpaid)? {
                out = one.attacker;
                break;
            }
        }
        let Some(permanent) = s.permanent_at(out) else {
            return Ok(false);
        };
        s.remove_from_combat(permanent);
        layers::refresh(s, t, sink)?;
    }
}

/// The question of [`Pending::PayingPartsToAttack`], or of [`Pending::PayingPartsToBlock`]: the next permanent that pays, among those
/// that leave the rest payable. Nothing has moved since the first was asked for, so what is owed
/// is what it was then.
#[cold]
#[inline(never)]
pub(crate) fn decision<L: Layout>(s: &State<L>, t: &GameTable) -> Decision<L> {
    if let Pending::PayingPartsToBlock { picked, done } = *s.pending() {
        return blocks::decision(s, t, picked, done);
    }
    let Pending::PayingPartsToAttack { picked, done } = *s.pending() else {
        unreachable!("a question about what pays for attackers or blockers");
    };
    let player = after(s, done);
    let attackers = attackers_of(s, player);
    let pays = |tapped| super::attack_cost::pays_without(s, t, player, attackers, tapped);
    let pays: Option<tapped::Pays<'_, L>> = tapped::mana_possible(t).then_some(&pays);
    question(s, player, &owed(s, t, player, attackers), picked, pays)
}

/// The question of which permanent of `player` pays next for `owed`, with those of `picked` chosen.
/// Where creatures are tapped before mana is paid, only those that leave it payable (`pays`) are
/// offered.
fn question<L: Layout>(
    s: &State<L>,
    player: Seat,
    owed: &[Owed<L>],
    picked: Bitboard<L::Slot>,
    pays: Option<tapped::Pays<'_, L>>,
) -> Decision<L> {
    let able = (owed.iter()).fold(Bitboard::EMPTY, |able, owed| able | owed.able);
    let candidates = (able & !picked).filter(|slot| {
        let mut with = picked;
        with.insert(slot);
        assigned(owed, &listed(s, with)).is_some()
            && match pays {
                Some(pays) if taps(owed) => any_way(s, owed, &[], &listed(s, with), &mut |way| {
                    pays(way.iter().copied().collect()).unwrap_or(true)
                }),
                _ => true,
            }
    });
    let left = (owed.len() as u64).saturating_sub(s.each_token(picked).count());
    let purpose = (owed.first()).map_or(vellum_card::Purpose::ReturnToHandCost, |owed| {
        parts::purpose(owed.action, owed.chosen)
    });
    let prompt = Prompt::new(purpose).most(u16::try_from(left).unwrap_or(1));
    let about = (owed.iter()).map(|owed| owed.attacker).collect();
    Decision::objects(
        player,
        DecisionKind::ChooseObject,
        collapse(s, candidates),
        prompt,
    )
    .about(about)
}

/// Answers [`Pending::PayingPartsToAttack`], or [`Pending::PayingPartsToBlock`], with the permanent in `slot`: asks for the next one,
/// or pays with all of them at once and announces the attack.
#[cold]
#[inline(never)]
pub(crate) fn answer<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    slot: L::Slot,
) -> Result<(), Full> {
    if let Pending::PayingPartsToBlock { picked, done } = *s.pending() {
        return blocks::answer(s, t, sink, (picked, done), slot);
    }
    let Pending::PayingPartsToAttack { mut picked, done } = *s.pending() else {
        unreachable!("a question about what pays for attackers or blockers");
    };
    picked.insert(crate::zones::tokens::stack::split_one(s, sink, slot)?);
    let player = after(s, done);
    let owed = owed(s, t, player, attackers_of(s, player));
    if s.each_token(picked).count() < owed.len() as u64 {
        s.ask(Pending::PayingPartsToAttack { picked, done });
        return Ok(());
    }
    s.settle_question();
    sink.together();
    let paid = pay_all(s, t, sink, done, &owed, picked);
    sink.apart();
    paid
}

/// Pays `owed` with `picked` ([`pay_with`]), then any mana where creatures were tapped before it, and
/// announces the attack of the creatures still attacking: an attacker may itself have paid (see [CR 508.1k]): "Each chosen
/// creature still controlled by the active player becomes an attacking creature."
///
/// [CR 508.1k]: https://yawgatog.com/resources/magic-rules/#R5081k
fn pay_all<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    done: PlayerSet,
    owed: &[Owed<L>],
    picked: Bitboard<L::Slot>,
) -> Result<(), Full> {
    pay_with(s, t, sink, after(s, done), owed, picked)?;
    layers::refresh(s, t, sink)?;
    if taps(owed) {
        return super::attack_cost::pay_mana_then_announce(s, t, sink, done);
    }
    super::attack_cost::paid(s, t, sink, done)
}

/// Pays `owed` with the permanents of `picked`, which are `player`'s, each creature's cost as one
/// action.
fn pay_with<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
    owed: &[Owed<L>],
    picked: Bitboard<L::Slot>,
) -> Result<(), Full> {
    let permanents = listed(s, picked);
    let given = assigned(owed, &permanents).unwrap_or_default();
    let mut paying: Vec<(Owed<L>, Bitboard<L::Slot>)> = Vec::new();
    for (&owed, row) in owed.iter().zip(given) {
        let Some(row) = row else {
            continue;
        };
        let same = |(other, _): &&mut (Owed<L>, _)| {
            other.attacker == owed.attacker
                && other.source == owed.source
                && std::ptr::eq(other.chosen, owed.chosen)
        };
        if let Some((_, objects)) = paying.iter_mut().find(same) {
            objects.insert(permanents[row]);
        } else {
            paying.push((owed, Bitboard::single(permanents[row])));
        }
    }
    for (owed, objects) in paying {
        sink.enter_source(|| s.object_ref(owed.source));
        let paid = parts::pay_with_all(s, t, sink, owed.action, owed.chosen, player, objects);
        sink.leave();
        paid?;
    }
    Ok(())
}

/// Goes on with the question once a player has left the game. With no attacker left nothing is
/// owed. The permanents chosen may have left with their owner, so the choice begins again.
pub(super) fn settle<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
) -> Result<(), Full> {
    let done = super::shared_attack::done(s);
    let player = after(s, done);
    let attackers = attackers_of(s, player);
    s.settle_question();
    if attackers.is_empty() {
        return Ok(());
    }
    if taps(&owed(s, t, player, attackers)) {
        return super::attack_cost::pay_after(s, t, sink, done);
    }
    pay_then_announce(s, t, sink, done)
}
