//! Paying the total cost to attack once the attackers have tapped (see [CR 508.1i], see
//! [CR 508.1j]), one player after another where teams share their turns, and announcing the attack
//! after that.
//!
//! [CR 508.1i]: https://yawgatog.com/resources/magic-rules/#R5081i
//! [CR 508.1j]: https://yawgatog.com/resources/magic-rules/#R5081j
//!
//! Implements: none. Asks for `combat::attack_cost`, its parent module.

use vellum_card::ManaCost;

use super::super::shared_attack::{self, after, attackers_of, attacking_player};
use super::super::{attack_parts, finish};
use super::with_life::pay_outright;
use super::{attacking, shared, total};
use crate::PlayerSet;
use crate::casting::color_for_life::special;
use crate::decision::{Decision, Opt};
use crate::fixed::Full;
use crate::layout::Layout;
use crate::mana;
use crate::objects::face_down;
use crate::profile::Payment;
use crate::replacement::event::Sink;
use crate::state::{ColorForLife, DoneAttacking, Pending, State};
use crate::table::GameTable;

/// Pays the total cost to attack, once the attackers have tapped, then announces the attack;
/// or asks how to pay it, and announces the attack once it is paid ([`pay`]). What the attackers
/// cost besides mana is paid after the mana, but for creatures tapped for it ([`attack_parts`]).
/// Where teams share their turns, each active player pays in turn before it is announced.
#[inline]
pub(in crate::combat) fn pay_then_announce<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
) -> Result<(), Full> {
    pay_after(s, t, sink, PlayerSet::NOBODY)
}

/// [`pay_then_announce`] once the active players of `done` have paid. The next one pays for the
/// attackers they control, and with none left the attack is announced.
#[cold]
#[inline(never)]
pub(in crate::combat) fn pay_after<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    done: PlayerSet,
) -> Result<(), Full> {
    let done = if s.shares_turns() {
        let Some(done) = shared::next_able(s, t, sink, done)? else {
            return finish::announce_attack(s, t, sink, attacking(s));
        };
        done
    } else {
        done
    };
    if attack_parts::taps_first(s, t, sink, done)? {
        return Ok(());
    }
    pay_mana_then_announce(s, t, sink, done)
}

/// Goes on once the player who pays after those of `done` has paid all they owe: `attackers`, their
/// creatures, attack. A teammate pays next, or the attack is announced.
#[inline]
pub(in crate::combat) fn paid<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    mut done: PlayerSet,
) -> Result<(), Full> {
    if s.shares_turns() {
        done.insert(after(s, done));
        return pay_after(s, t, sink, done);
    }
    finish::announce_attack(s, t, sink, attacking(s))
}

/// [`pay_then_announce`] once the creatures that some attackers owe are tapped.
pub(in crate::combat) fn pay_mana_then_announce<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    done: PlayerSet,
) -> Result<(), Full> {
    let player = after(s, done);
    let attackers = attackers_of(s, player);
    let owed = total(s, t, attackers)?;
    pay_outright(s, t, sink, player, attackers)?;
    if owed.is_zero() {
        return attack_parts::pay_then_announce(s, t, sink, done);
    }
    let paying = ColorForLife::Attacking {
        cost: owed,
        done: DoneAttacking(done),
    };
    let Some(paid) = special::before(s, t, paying)? else {
        return Ok(());
    };
    let owed = paid.left_of(owed);
    if !owed.is_zero() && !begin_payment(s, t, sink, owed, done)? {
        return Ok(());
    }
    attack_parts::pay_then_announce(s, t, sink, done)
}

/// Pays `owed`, what is left of the total cost to attack once the player who pays answered how many of
/// its symbols they pay with life, and announces the attack.
pub(crate) fn pay_rest<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    owed: ManaCost<L::Mana>,
    done: PlayerSet,
) -> Result<(), Full> {
    if owed.is_zero() || begin_payment(s, t, sink, owed, done)? {
        announce_paid(s, t, sink, done)
    } else {
        Ok(())
    }
}

/// Finishes the declaration of attackers once an answer has paid the last of its mana.
fn announce_paid<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    done: PlayerSet,
) -> Result<(), Full> {
    s.settle_question();
    sink.together();
    let declared = attack_parts::pay_then_announce(s, t, sink, done);
    sink.apart();
    declared
}

/// Begins paying the total cost to attack, `owed`, after the attackers have tapped
/// (see [CR 508.1i]): "If any of the costs require mana, the active player then has a chance
/// to activate mana abilities", and (see [CR 508.1j]) "Once the player has enough mana in their
/// mana pool, they pay all costs in any order." One plan is paid without asking; several, or
/// paying by hand, are asked one answer at a time. Returns whether all of it is paid.
#[cold]
#[inline(never)]
fn begin_payment<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    owed: ManaCost<L::Mana>,
    done: PlayerSet,
) -> Result<bool, Full> {
    let player = after(s, done);
    if s.profile().payment != Payment::Manual {
        let greedy = s.profile().payment == Payment::Greedy;
        let mut as_paid = owed;
        let plans = face_down::plans(
            s,
            t,
            sink,
            player,
            &mut as_paid,
            greedy,
            mana::Paying::NOTHING,
        )?;
        debug_assert!(!plans.is_empty(), "an attack offered is paid for");
        if let Some(plan) = plans.only()
            && !crate::turn::stops::asks_payment(s, player)
        {
            face_down::pay_plan(s, t, sink, player, as_paid, plan, mana::Paying::NOTHING)?;
            return Ok(true);
        }
    }
    s.ask(Pending::PayingToAttack {
        remaining: owed,
        done,
    });
    Ok(false)
}

/// The question of paying what is left of the cost to attack, `remaining`: a plan, or under
/// manual payment the next source (§10).
#[cold]
#[inline(never)]
pub(crate) fn decision<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    remaining: ManaCost<L::Mana>,
) -> Result<Decision<L>, Full> {
    face_down::special_action_payment(
        s,
        t,
        sink,
        attacking_player(s),
        remaining,
        mana::Paying::NOTHING,
    )
}

/// Applies an answer to the question of paying the cost to attack, then finishes the
/// declaration once all of it is paid.
#[cold]
#[inline(never)]
pub(crate) fn pay<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    remaining: ManaCost<L::Mana>,
    option: Opt<L>,
) -> Result<(), Full> {
    let done = shared_attack::done(s);
    let player = after(s, done);
    let remaining =
        face_down::pay_mana(s, t, sink, player, remaining, option, mana::Paying::NOTHING)?;
    if remaining.is_zero() {
        announce_paid(s, t, sink, done)
    } else {
        s.ask(Pending::PayingToAttack { remaining, done });
        Ok(())
    }
}
