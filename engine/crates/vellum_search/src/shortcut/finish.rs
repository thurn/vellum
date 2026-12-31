//! The finish of a [`ShortcutOutcome::Times`] loop's trial run ([`Finish::AttackWithAll`]): a
//! loop that makes hasty creatures, such as Kiki-Jiki, Mirror Breaker copying Pestermite, wins
//! only by the attack that follows it. Its trial plays the loop's iterations, then plays on to
//! the next combat of the turn, declares every creature that can attack, has the opponents
//! block as the rollout policy would, and says whether the loop's player wins this turn.
//!
//! A proposed loop repeats a specified number of times ([CR 733.2a]): "This sequence may be a
//! non-repetitive series of choices, a loop that repeats a specified number of times, multiple
//! loops, or nested loops". The count is the smallest of 1, 2, 4, 8 and so on, up to the loop's `max`
//! capped at [`MOST_FINISHED`], after which the finish wins. One run of the iterations serves
//! every count: at each count of the series, a copy of the run's game plays the finish.
//!
//! [CR 733.2a]: https://yawgatog.com/resources/magic-rules/#R7332a

use crate::bounded::Quantity as _;
use vellum_engine::card::{Finish, ShortcutDef, ShortcutOutcome};
use vellum_engine::chance::Chance;
use vellum_engine::{
    Choice, Counts, Decision, DecisionKind, GameTable, Layout, Observation, Opt, Outcome, Replay,
    Scratch, Seat, State, Step, TurnStep, apply, next, next_in_step,
};

use super::{Plan, Progress, Stop, answer, at_decision, find, lift_limits, ran_out, ready};
use crate::RolloutPolicy;

/// The most iterations a finish trial plays before its attack: the series of counts it tries
/// ends here, whatever the loop's own `max`.
pub const MOST_FINISHED: u32 = 256;

/// Whether `shortcut` is a loop whose agents' trial ends with an attack ([`Finish::AttackWithAll`]).
pub(crate) fn finishes(shortcut: &ShortcutDef) -> bool {
    matches!(
        shortcut.outcome,
        ShortcutOutcome::Times {
            finish: Finish::AttackWithAll,
            ..
        }
    )
}

/// Whether `d`, a decision in `s`, is a place to start a loop that wins by the attack after it:
/// a priority of the active player's own, in their precombat main phase, with the stack empty,
/// so the turn's combat is still to come.
pub(crate) fn before_combat<L: Layout>(s: &State<L>, d: &Decision<L>) -> bool {
    d.kind == DecisionKind::Priority
        && d.decider == d.player
        && s.turn().active() == d.decider
        && s.turn().step() == TurnStep::PrecombatMain
        && s.stack().is_empty()
}

/// The smallest count of [`finishes`] loop `shortcut`'s iterations, of 1, 2, 4 and so on up to
/// its `max` capped at [`MOST_FINISHED`], after which `d`'s decider, attacking with every
/// creature that can attack, wins this turn, with the opponents passing at each priority and
/// blocking as `policy` would. None where no count does, the loop can't start here
/// ([`before_combat`], [`ready`]), or the copy runs out of the capacity of its layout. The
/// trial plays on a copy with the decision budgets lifted as a player game's are, and its
/// engine work is added to `counts`. With the count comes the copy as the winning attack left
/// it: the game over, with the decision budgets still lifted.
pub(crate) fn winning_count<L: Layout>(
    t: &GameTable,
    s: &State<L>,
    d: &Decision<L>,
    shortcut: &ShortcutDef,
    policy: &RolloutPolicy,
    counts: &mut Counts,
) -> Option<(u32, State<L>)> {
    let ShortcutOutcome::Times {
        max,
        finish: Finish::AttackWithAll,
        ..
    } = shortcut.outcome
    else {
        return None;
    };
    let me = d.decider;
    if !before_combat(s, d) || !ready(t, s, me, shortcut) {
        return None;
    }
    let mut copy = s.clone();
    counts.copied();
    lift_limits(&mut copy);
    let mut own = Scratch::for_trial();
    // The trial's own chance, so the game's record of what chance produced is left alone.
    own.events.set_chance(Some(Chance::default()));
    let found = counted(
        t,
        &mut copy,
        d,
        me,
        shortcut,
        max.min(MOST_FINISHED),
        policy,
        &mut own,
    );
    counts.add(&own.counts);
    found
}

/// [`winning_count`]'s run on `s`, its iterations stopped at each count of the series up to
/// `most`, with its own scratch `x`: the count that wins and the game its attack left.
#[allow(
    clippy::too_many_arguments,
    reason = "the trial's game, its decision, player, shortcut, last count, blocker and scratch"
)]
fn counted<L: Layout>(
    t: &GameTable,
    s: &mut State<L>,
    d: &Decision<L>,
    me: Seat,
    shortcut: &ShortcutDef,
    most: u32,
    policy: &RolloutPolicy,
    x: &mut Scratch<L>,
) -> Option<(u32, State<L>)> {
    let seen = s.step_position();
    if !at_decision(t, s, x, d, seen)? {
        return None;
    }
    let mut d = d.clone();
    let mut progress = Progress::default();
    let mut count = 1;
    loop {
        let c = if d.len() == 1 {
            Choice(0)
        } else if d.decider == me {
            match answer(
                t,
                s,
                &d,
                shortcut,
                Plan::default(),
                Some(count),
                &mut progress,
            ) {
                Ok(c) => c,
                Err(Stop::Failed) => return None,
                Err(Stop::Done) => {
                    // The iterations of this count are done, and `d` is the player's next
                    // priority: a copy plays the attack, and the run goes on from here.
                    let mut ahead = s.clone();
                    x.counts.copied();
                    if attack_wins(t, &mut ahead, d.clone(), me, policy, x)? {
                        return Some((count, ahead));
                    }
                    count = count.checked_mul(2).filter(|&n| n <= most)?;
                    continue;
                }
            }
        } else if d.kind == DecisionKind::Priority {
            find(&d, |o| o == Opt::Pass)?
        } else {
            Choice(0)
        };
        apply(s, t, x, &mut Replay, c);
        let step = next_in_step(s, t, x, &mut Replay, seen);
        if ran_out(s) {
            return None;
        }
        x.events.drain_tagged().for_each(drop);
        d = match step {
            Some(Step::Decide(next)) => next,
            // The loop ends the game or the step by itself, and no count is tried after it.
            _ => return None,
        };
    }
}

/// Plays `s` on from `d` to the end of the next combat of this turn: `me` passes each priority,
/// declares every creature that can attack, each at the opponent with the least life, and
/// answers the combat's other choices as `policy` would. The opponents pass each priority and
/// answer every other choice, their blocks among them, as `policy` would. Whether `me` wins
/// before the combat ends; none if `s` runs out of the capacity of its layout.
fn attack_wins<L: Layout>(
    t: &GameTable,
    s: &mut State<L>,
    mut d: Decision<L>,
    me: Seat,
    policy: &RolloutPolicy,
    x: &mut Scratch<L>,
) -> Option<bool> {
    let turn = s.turn().number();
    let mut attacked = false;
    loop {
        let c = if d.len() == 1 {
            Choice(0)
        } else if d.kind == DecisionKind::Priority {
            find(&d, |o| o == Opt::Pass)?
        } else if d.decider == me && d.kind == DecisionKind::Attacker {
            attacked = true;
            attack_with_all(&d)
        } else if d.decider == me && d.kind == DecisionKind::AttackTarget {
            weakest_opponent(s, &d, me).unwrap_or(Choice(0))
        } else {
            policy.decide_plain(t, Observation::new(s, d.decider), &d)
        };
        apply(s, t, x, &mut Replay, c);
        let step = next(s, t, x, &mut Replay);
        if ran_out(s) {
            return None;
        }
        x.events.drain_tagged().for_each(drop);
        d = match step {
            Step::Decide(next) => next,
            Step::Over(Outcome::Win(winner)) => return Some(s.team(me).contains(winner)),
            Step::Over(_) => return Some(false),
        };
        // The combat is over, or there was none to attack in.
        let step = s.turn().step();
        if s.turn().number() != turn
            || matches!(
                step,
                TurnStep::PostcombatMain | TurnStep::End | TurnStep::Cleanup
            )
            || (attacked && step == TurnStep::EndOfCombat)
        {
            return Some(false);
        }
    }
}

/// The answer to `d`, a declaration of attackers, that declares one more creature, alone: every
/// creature like it at once where the engine offers that. Done once none is left.
fn attack_with_all<L: Layout>(d: &Decision<L>) -> Choice {
    find(d, |o| matches!(o, Opt::AttackAll(_)))
        .or_else(|| find(d, |o| matches!(o, Opt::Attack { band: None, .. })))
        .or_else(|| find(d, |o| o == Opt::Done))
        .unwrap_or(Choice(0))
}

/// The candidate of `d`, a choice of what an attacker attacks, that is the opponent of `me` with
/// the least life, or the one defending player of a game of two.
fn weakest_opponent<L: Layout>(s: &State<L>, d: &Decision<L>, me: Seat) -> Option<Choice> {
    let weakest =
        (s.opponents_of(me).in_seat_order()).min_by_key(|&p| s.player(p).life().quantity_i64())?;
    find(d, |o| o == Opt::AttackPlayer(weakest)).or_else(|| find(d, |o| o == Opt::Defender(None)))
}
