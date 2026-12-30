//! Paying to stop a delayed triggered ability before it triggers, as "unless that player pays {U}
//! before that step" says ([`vellum_card::Trigger::cancelable_by`]).
//!
//! The ability waits in the state's list of delayed abilities ([`State::delayed`]) until its event
//! happens. While it waits, the player it is about may pay its cost whenever they have priority,
//! which removes it from the list. Nothing goes on the stack, and a delayed ability that has
//! triggered is no longer in the list, so it can't be stopped any more.
//!
//! "Until end of turn, you may pay {1} any time you could cast an instant. If you do, ..."
//! ([`vellum_card::Trigger::paid_action`]) waits in the same list, and is offered and paid for in the
//! same way. Paying carries out its effect at once and leaves it in the list, so its controller may
//! pay again until its duration ends.
//!
//! Implements: CR 116.2c

use vellum_card::ManaCost;

use crate::bitboard::Bitboard;
use crate::decision::{Decision, OPTIONS, Opt};
use crate::fixed::Full;
use crate::game::paid_action;
use crate::ids::Seat;
use crate::layout::{Layout, Queue, index};
use crate::mana as payment;
use crate::objects::face_down;
use crate::profile::Payment;
use crate::replacement::event::Sink;
use crate::replacement::turns::next_turn_player;
use crate::stack::trigger;
use crate::state::{DelayedTrigger, Pending, State, TurnStep};
use crate::table::{Capability, GameTable};

/// What paying for `d` costs, if it can be paid for.
fn cost<L: Layout>(t: &GameTable, d: &DelayedTrigger<L>) -> Option<ManaCost> {
    trigger::ability(t, &d.of).trigger()?.cancel_cost
}

/// The player who may pay to stop `d`: "that player or that planeswalker's controller". A
/// permanent that has left the battlefield has no controller to pay for it, and the ability will
/// do nothing to it (see [CR 603.7c]): "if that object is no longer in the zone it's expected to be
/// in at the time the delayed triggered ability resolves, the ability won't affect it."
///
/// [CR 603.7c]: https://yawgatog.com/resources/magic-rules/#R6037c
///
/// A paid action is its controller's, for as long as what it is about is still there.
fn payer<L: Layout>(s: &State<L>, t: &GameTable, d: &DelayedTrigger<L>) -> Option<Seat> {
    if paid_action::is_one(t, d) {
        let there = match d.info.object {
            Some(object) => s.is_current(object),
            None => s.players().contains(d.info.player()),
        };
        return there.then(|| d.of.controller.seat());
    }
    match d.info.object {
        Some(object) => s.is_current(object).then(|| s.controller(object.slot)),
        None => (!d.info.carries_group()).then(|| d.info.player()),
    }
}

/// Whether `player` may pay to stop `d` now: it is theirs to stop, and they can pay for it.
fn may_stop<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    d: &DelayedTrigger<L>,
) -> Result<bool, Full> {
    match cost(t, d) {
        Some(cost) if payer(s, t, d) == Some(player) => payable(s, t, player, cost),
        _ => Ok(false),
    }
}

/// Whether `player` can pay `cost` for a special action that ends or stops something.
pub(super) fn payable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    cost: ManaCost,
) -> Result<bool, Full> {
    payment::payable(
        s,
        t,
        player,
        cost,
        Bitboard::EMPTY,
        payment::Paying::NOTHING,
    )
}

/// Appends to `player`'s priority options each delayed ability that they can pay to stop
/// ([CR 116.2c]): "Some effects allow a player to take an action at a later time, usually to end
/// a continuous effect or to stop a delayed triggered ability from triggering. Doing so is a
/// special action. A player can take such an action any time they have priority, unless that
/// effect specifies another timing restriction, for as long as the effect allows it."
///
/// [CR 116.2c]: https://yawgatog.com/resources/magic-rules/#R1162c
#[inline]
pub(crate) fn options<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    out: &mut L::Queue<Opt<L>, OPTIONS>,
) -> Result<(), Full> {
    if !t.can(Capability::CancelableDelayed) || s.delayed().is_empty() {
        return Ok(());
    }
    offer(s, t, player, out)
}

#[cold]
#[inline(never)]
fn offer<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    out: &mut L::Queue<Opt<L>, OPTIONS>,
) -> Result<(), Full> {
    for (i, d) in s.delayed().iter().enumerate() {
        if may_stop(s, t, player, d)? {
            out.push(Opt::CancelDelayed(index::<L>(i)))?;
        }
    }
    Ok(())
}

/// Whether the end step under way is `player`'s last sensible chance to pay to stop a delayed
/// ability, so that their priority there is asked even where their stop settings pass it: the next
/// turn is that of the ability's controller, and nobody gets priority between here and its upkeep.
#[inline]
pub(crate) fn last_chance<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> bool {
    t.can(Capability::CancelableDelayed)
        && s.turn().step() == TurnStep::End
        && ends_with_a_chance(s, t, player)
}

/// Whether `player` can pay now to stop a delayed ability of the player whose turn is next. A
/// mana search too large for the layout counts as payable, since the question then settles it.
#[cold]
#[inline(never)]
pub(crate) fn ends_with_a_chance<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> bool {
    t.can(Capability::CancelableDelayed) && !s.delayed().is_empty() && {
        let next = next_turn_player(s, t);
        (s.delayed().iter())
            .filter(|d| !paid_action::is_one(t, d))
            .any(|d| d.of.controller.seat() == next && may_stop(s, t, player, d).unwrap_or(true))
    }
}

/// Takes the special action: pays the cost by the one payment plan there is, or asks how, then
/// removes the delayed ability at `at`.
///
/// See [CR 116.3](https://yawgatog.com/resources/magic-rules/#R1163): "If a player takes a special
/// action, that player receives priority afterward."
pub(crate) fn begin<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
    at: L::Index,
) -> Result<(), Full> {
    s.give_priority(player);
    let stopped = s.delayed()[Into::<usize>::into(at)];
    let cost = cost(t, &stopped).expect("the action is offered only for one that has a cost");
    let remaining = pay_at_once(s, t, sink, player, cost)?;
    go_on(s, t, sink, player, &stopped, remaining)
}

/// Pays the `cost` of a special action by the one payment plan there is, and returns what is still
/// to pay: all of it where `player` is to be asked how.
pub(super) fn pay_at_once<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
    cost: ManaCost,
) -> Result<ManaCost, Full> {
    if s.profile().payment != Payment::Manual {
        let greedy = s.profile().payment == Payment::Greedy;
        let paying = payment::Paying::NOTHING;
        let mut as_paid = cost;
        let plans = face_down::plans(s, t, sink, player, &mut as_paid, greedy, paying)?;
        debug_assert!(!plans.is_empty(), "the action is offered only when payable");
        if let Some(plan) = plans.only()
            && !crate::turn::stops::asks_payment(s, player)
        {
            face_down::pay_plan(s, t, sink, player, as_paid, plan, paying)?;
            return Ok(ManaCost::NONE);
        }
    }
    Ok(cost)
}

/// The question of paying for the special action.
#[cold]
#[inline(never)]
pub(crate) fn payment_decision<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
    remaining: ManaCost,
) -> Result<Decision<L>, Full> {
    face_down::special_action_payment(s, t, sink, player, remaining, payment::Paying::NOTHING)
}

/// Applies an answer to the question of paying to stop the delayed ability at `at`, of which
/// `remaining` was still to pay, and removes the ability once the cost is paid.
pub(crate) fn pay<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
    (at, remaining): (L::Index, ManaCost),
    option: Opt<L>,
) -> Result<(), Full> {
    let stopped = s.delayed()[Into::<usize>::into(at)];
    let paying = payment::Paying::NOTHING;
    let remaining = face_down::pay_mana(s, t, sink, player, remaining, option, paying)?;
    go_on(s, t, sink, player, &stopped, remaining)
}

/// Goes on once some mana was paid: asks for the `remaining` cost, or removes the ability
/// `stopped`. A permanent sacrificed for the mana may have made an ability before it in the list
/// trigger, which moves it up, so its place is looked up again. Two abilities that are equal are
/// interchangeable. If it is gone itself there is nothing left to stop.
///
/// A paid action is carried out instead, and stays. What it is about may have been sacrificed for
/// the mana, and its effect then does nothing.
fn go_on<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
    stopped: &DelayedTrigger<L>,
    remaining: ManaCost,
) -> Result<(), Full> {
    let at = place(s, stopped);
    match at {
        Some(at) if !remaining.is_zero() => s.ask(Pending::CancelDelayedPayment {
            player,
            delayed: index::<L>(at),
            remaining,
        }),
        _ => {
            s.settle_question();
            if paid_action::is_one(t, stopped) {
                paid_action::carry_out(s, t, sink, stopped)?;
            } else if let Some(at) = at {
                s.remove_delayed(at);
            }
            s.give_priority(player);
        }
    }
    Ok(())
}

/// Where `d` is in the list of delayed abilities now.
fn place<L: Layout>(s: &State<L>, d: &DelayedTrigger<L>) -> Option<usize> {
    s.delayed().iter().position(|other| other == d)
}

/// The delayed ability that the open question asks a player to pay for, if it asks that.
pub(super) fn being_stopped<L: Layout>(s: &State<L>) -> Option<DelayedTrigger<L>> {
    let &Pending::CancelDelayedPayment { delayed, .. } = s.pending() else {
        return None;
    };
    s.delayed().get(Into::<usize>::into(delayed)).copied()
}

/// Points the open payment at `stopped` again after a player left the game with their own delayed
/// abilities, and returns whether its player can still stop it: it is still waiting, and the
/// permanent it is about, if any, is still theirs.
pub(super) fn follow<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    stopped: &DelayedTrigger<L>,
) -> bool {
    let &Pending::CancelDelayedPayment {
        player, remaining, ..
    } = s.pending()
    else {
        return false;
    };
    let Some(at) = place(s, stopped).filter(|_| payer(s, t, stopped) == Some(player)) else {
        return false;
    };
    s.ask(Pending::CancelDelayedPayment {
        player,
        delayed: index::<L>(at),
        remaining,
    });
    true
}
