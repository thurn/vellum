//! Shortcut entries for the session and the agents: a loop a player can run, such as Acererak the
//! Archlich cast for free again and again, written as a `vellum_card::ShortcutDef` (one file per
//! shortcut in `vellum_cards`' `src/shortcuts/`), which [`GameTable::shortcuts`] keeps for a game whose
//! cards include its pieces.
//!
//! A win by a loop of 80 casts lies beyond any search's per-decision budget, so a search can't
//! value assembling the pieces or running the loop. Here a shortcut's iterations are played on a
//! copy of the game, the trial run, with the opponents passing at each priority: a decision
//! from which the trial run wins is as good as won for its player ([`winning`], [`run`]). The
//! session offers its shortcuts from the same trial run ([`trial`]) and answers the
//! human's decisions in a run from [`answer`].
//!
//! A trial's engine work is added to the counts of the asking search's `Scratch`, so a
//! decision costs the same engine steps however many trials it runs.
//!
//! A loop that runs some number of times wins, if at all, by what follows it: a loop of hasty
//! tokens by the attack after it. Its trial plays its iterations and then that attack
//! ([`Finish::AttackWithAll`], in `finish`), so the same answers hold for it, and an agent
//! proposes such a loop with the smallest count that wins ([`propose`]).
//!
//! The rollout policy plays the same trials through [`rule`]: it runs a shortcut that wins,
//! answers an opponent's spell that would hand them one, picks the choice that completes one
//! of its own, and keeps the pieces when cards go to its hand or back to its library.

mod finish;
mod rule;

pub use finish::MOST_FINISHED;
pub(crate) use finish::finishes;
pub(crate) use rule::{after_run, charge, forget_work, rule};

use crate::RolloutPolicy;
use crate::bounded::Quantity as _;

use vellum_engine::card::{
    Ability, Finish, Purpose, ShortcutDef, ShortcutOutcome, ShortcutPick, ShortcutStep,
};
use vellum_engine::chance::Chance;
use vellum_engine::profile::Limits;
use vellum_engine::state::{Pending, StackEntry};
use vellum_engine::{
    Choice, Counts, Decision, DecisionKind, GameTable, Large, Layout, Opt, Outcome, Profile,
    Relayout, Replay, Scratch, Seat, StallReason, State, Step, StepPosition, UnsignedNumber, Zone,
    ZoneKey, apply, next_in_step,
};

/// The most iterations a shortcut that runs until the game ends plays, in its trial run and in
/// play: a loop that has not won by then is taken to be one that never does.
pub const MOST_ITERATIONS: u32 = 10_000;

/// How far a run has gone. It holds what it waits for in [`Large`], so a run whose game moves
/// to the larger layout partway through goes on from where it was.
#[derive(Clone, Debug, Default)]
pub struct Progress {
    /// Whole iterations done.
    pub ran: u32,
    /// The step of the iteration under way that comes next.
    step: usize,
    /// For a [`ShortcutStep::Pass`] under way, the stack entry it is waiting to see resolve.
    top: Option<StackEntry<Large>>,
}

/// The choices a proposal makes for its whole run ([CR 733.2a]: "the player with priority may
/// suggest a shortcut by describing a sequence of game choices, for all players"): one alternative index for each of [`ShortcutDef::options`] in
/// order (a missing or unknown index is the option's first alternative, its default), and the
/// player [`ShortcutPick::Opponent`] answers with, if the proposer chose one.
///
/// [CR 733.2a]: https://yawgatog.com/resources/magic-rules/#R7332a
#[derive(Clone, Copy, Debug, Default)]
pub struct Plan<'a> {
    pub picks: &'a [u8],
    pub opponent: Option<Seat>,
}

/// What a trial run found ([`trial`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Trial {
    /// Whether the run reached its outcome.
    pub reached: bool,
    /// For each seat, whether it had a candidate other than passing and mana abilities at one
    /// of its priorities in the run's first iteration.
    could_act: [bool; Seat::MAX],
}

/// A player's answer to a shortcut another proposed ([CR 733.2b]): "Each other player, in turn
/// order starting after the player who suggested the shortcut, may either accept the proposed
/// sequence, or shorten it by naming a place where they will make a game choice that's
/// different than what's been proposed."
///
/// [CR 733.2b]: https://yawgatog.com/resources/magic-rules/#R7332b
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Response {
    Accept,
    /// The player will choose differently in this iteration, counted from 1.
    RespondAt(u32),
}

/// The answer of `seat` to a proposal whose trial run is `trial`: it accepts where it could
/// only pass or activate mana abilities at each of its priorities in the first iteration, and
/// otherwise keeps the first iteration to decide in itself.
#[must_use]
pub fn respond(trial: &Trial, seat: Seat) -> Response {
    if trial.could_act[seat.index()] {
        Response::RespondAt(1)
    } else {
        Response::Accept
    }
}

/// Why a run stopped.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stop {
    /// It ran the iterations it was asked for.
    Done,
    /// Its next step can't be taken here, a decision came that its answers don't cover, or
    /// it ran [`MOST_ITERATIONS`] without the game ending.
    Failed,
}

/// The shortcut player's answer to their decision `d` in `s`, the game of `t`, as `shortcut` gives
/// it, with `progress` the run so far, which this moves on. `count` is how many iterations
/// the run plays, if it does not run until the game ends.
///
/// At a priority, the run takes the next step of its iteration. [`ShortcutStep::Pass`] passes
/// until the entry on top of the stack when it began has left the stack, and with the stack
/// empty there is nothing to wait for. Once the last step is taken, the next priority begins
/// the next iteration, or ends the run with `count` done. Any other decision is answered by
/// the first answer for its purpose that names a candidate: those of the alternatives `plan`
/// chose ([`Plan::picks`]), then [`ShortcutDef::answers`]. [`ShortcutPick::Opponent`] answers
/// with [`Plan::opponent`] where it names one still in the game, and otherwise with the first
/// opponent offered.
///
/// # Errors
///
/// [`Stop::Done`] where the run has played its `count`, and [`Stop::Failed`] where it can't go
/// on.
pub fn answer<L: Layout>(
    t: &GameTable,
    s: &State<L>,
    d: &Decision<L>,
    shortcut: &ShortcutDef,
    plan: Plan<'_>,
    count: Option<u32>,
    progress: &mut Progress,
) -> Result<Choice, Stop> {
    if d.kind != DecisionKind::Priority {
        let chosen = shortcut.options.iter().enumerate().flat_map(|(i, option)| {
            let pick = plan.picks.get(i).map_or(0, |&p| usize::from(p));
            (option
                .alternatives
                .get(pick)
                .or(option.alternatives.first()))
            .map_or(&[][..], |alternative| alternative.answers)
        });
        return (chosen.chain(shortcut.answers))
            .filter(|a| a.purpose == d.prompt.purpose)
            .find_map(|a| pick(t, s, d, a.pick, plan.opponent))
            .ok_or(Stop::Failed);
    }
    let pass = || find(d, |o| o == Opt::Pass).ok_or(Stop::Failed);
    loop {
        let Some(&step) = shortcut.iteration.get(progress.step) else {
            progress.ran += 1;
            progress.step = 0;
            if count.is_some_and(|n| progress.ran >= n) {
                return Err(Stop::Done);
            }
            if progress.ran >= MOST_ITERATIONS {
                return Err(Stop::Failed);
            }
            continue;
        };
        match step {
            ShortcutStep::Pass => {
                let stack = s.stack();
                match &progress.top {
                    Some(top) if stack.iter().any(|e| e.relayout() == *top) => return pass(),
                    Some(_) => {
                        progress.top = None;
                        progress.step += 1;
                    }
                    None => match stack.last() {
                        Some(top) => {
                            progress.top = Some(top.relayout());
                            return pass();
                        }
                        None => progress.step += 1,
                    },
                }
            }
            ShortcutStep::Cast { card, costs } => {
                progress.step += 1;
                return find(d, |o| {
                    matches!(o, Opt::Cast { slot, costs: c, .. } if c == costs && s.name(t, slot) == card)
                })
                .ok_or(Stop::Failed);
            }
            ShortcutStep::TapForMana { card } => {
                progress.step += 1;
                return find(
                    d,
                    |o| matches!(o, Opt::Mana { slot, .. } if s.name(t, slot) == card),
                )
                .ok_or(Stop::Failed);
            }
            ShortcutStep::Activate { card, ability } => {
                progress.step += 1;
                return find(d, |o| {
                    matches!(o, Opt::Activate { slot, ability: a } if a == ability && s.name(t, slot) == card)
                })
                .ok_or(Stop::Failed);
            }
        }
    }
}

/// The candidates of `d`, in order.
fn choices<L: Layout>(d: &Decision<L>) -> impl Iterator<Item = Choice> + Clone {
    (0..d.len()).map(Choice::at)
}

/// The first candidate of `d` that is `wanted`. A decision among objects, such as the target
/// of a triggered ability, offers each object as [`Opt::Object`].
fn find<L: Layout>(d: &Decision<L>, wanted: impl Fn(Opt<L>) -> bool) -> Option<Choice> {
    choices(d).find(|&c| {
        (d.candidates
            .option(c)
            .or_else(|| d.candidates.object(c).map(Opt::Object)))
        .is_some_and(&wanted)
    })
}

/// The candidate of `d` that `pick` names, if one is offered, with `opponent` the player
/// [`ShortcutPick::Opponent`] names, if the proposer chose one.
fn pick<L: Layout>(
    t: &GameTable,
    s: &State<L>,
    d: &Decision<L>,
    pick: ShortcutPick,
    opponent: Option<Seat>,
) -> Option<Choice> {
    let player = d.player;
    match pick {
        ShortcutPick::Named(name) => find(d, |o| match o {
            Opt::Number(n) => value_name(t, s, d, n.to_u8_saturating()) == Some(name),
            _ => o
                .object_named(s)
                .is_some_and(|slot| s.name(t, slot) == name),
        })
        // A choice of objects, such as a target, offers them as objects, not options.
        .or_else(|| {
            choices(d).find(|&c| {
                d.candidates
                    .object(c)
                    .is_some_and(|slot| s.name(t, slot) == name)
            })
        }),
        // Once the chosen opponent has left the game, a loop that goes on until it wins
        // turns to the opponents left.
        ShortcutPick::Opponent => match opponent.filter(|&p| s.players().contains(p)) {
            Some(chosen) => find(
                d,
                |o| matches!(o, Opt::Player(p) | Opt::AttackPlayer(p) if p == chosen),
            ),
            None => find(d, |o| {
                matches!(o, Opt::Player(p) | Opt::AttackPlayer(p) if p != player)
                    || (o == Opt::Defender(None))
            }),
        },
        ShortcutPick::You => find(d, |o| matches!(o, Opt::Player(p) if p == player)),
        ShortcutPick::Yes => find(d, |o| o == Opt::Yes),
        ShortcutPick::No => find(d, |o| o == Opt::No),
        // A choice of objects is finished with none picked (a scry keeps its cards on top);
        // anything else takes what the engine offers first, as its proposed payment.
        ShortcutPick::Default => {
            find(d, |o| o == Opt::Done).or((!d.is_empty()).then_some(Choice(0)))
        }
    }
}

/// The name of the dungeon or room that the number `n` stands for in `d`, a choice of either.
fn value_name<L: Layout>(
    t: &GameTable,
    s: &State<L>,
    d: &Decision<L>,
    n: u8,
) -> Option<&'static str> {
    match d.prompt.purpose {
        Purpose::Dungeon => t.dungeon::<L::Card>(n).map(|(_, def)| def.name),
        Purpose::Room => {
            let (_, def) = t.dungeon::<L::Card>(s.dungeon_place(d.player).dungeon())?;
            (def.faces[0].abilities.iter())
                .filter_map(Ability::room_of)
                .nth(usize::from(n))
                .map(|room| room.name)
        }
        _ => None,
    }
}

/// Whether `shortcut`'s pieces are where it says, for `player`: in their zone, and on the
/// battlefield under their control.
pub fn placed<L: Layout>(
    t: &GameTable,
    s: &State<L>,
    player: Seat,
    shortcut: &ShortcutDef,
) -> bool {
    (shortcut.pieces.iter()).all(|&piece| has(t, s, player, piece))
}

/// Whether `shortcut`'s pieces are placed for `player` and, where it lists cards it needs one of,
/// one of them is where it says: a loop missing all of them can't run, so no trial is played.
fn ready<L: Layout>(t: &GameTable, s: &State<L>, player: Seat, shortcut: &ShortcutDef) -> bool {
    placed(t, s, player, shortcut)
        && (shortcut.needs_one.is_empty()
            || (shortcut.needs_one.iter()).any(|&card| has(t, s, player, card)))
}

/// Whether `player` holds every card `shortcut` needs, each where it says, in their hand or on
/// the battlefield under their control, and, where it lists cards it needs one of, one of
/// those the same way. A look ahead within the step finds a winning shortcut only where this
/// holds as it starts, unless a card comes from elsewhere on the way, such as a tutor's, so
/// [`rule`] looks ahead only where it holds: each look ahead plays the rest of the step.
fn at_hand<L: Layout>(t: &GameTable, s: &State<L>, player: Seat, shortcut: &ShortcutDef) -> bool {
    let held = |&(card, zone): &(&str, Zone)| {
        // Each zone is looked in once, though the piece's own may be one of the other two.
        has(t, s, player, (card, zone))
            || (zone != Zone::Hand && has(t, s, player, (card, Zone::Hand)))
            || (zone != Zone::Battlefield && has(t, s, player, (card, Zone::Battlefield)))
    };
    shortcut.pieces.iter().all(held)
        && (shortcut.needs_one.is_empty() || shortcut.needs_one.iter().any(held))
}

/// Whether `player` has `card` in `zone`, controlling it on the battlefield.
fn has<L: Layout>(t: &GameTable, s: &State<L>, player: Seat, (card, zone): (&str, Zone)) -> bool {
    s.zone(ZoneKey::Of(player, zone)).any(|slot| {
        // The controller first: reading it is cheaper than reading the name.
        (zone != Zone::Battlefield || s.controller(slot) == player) && s.name(t, slot) == card
    })
}

/// Whether `shortcut`, started by `me` at their decision `d` in `s` with the choices of `plan`,
/// reaches its outcome when played on a copy of the game with the opponents passing at every
/// priority: the game ends with `me` winning for a shortcut with no `count`, or `count`
/// iterations complete. The trial also records which other seats could do more than pass in
/// the first iteration, which [`respond`] answers from. `seen` is the step the game is in: a
/// run that goes past it fails. None if the copy runs out of the capacity of its layout, where
/// the caller may try again in [`Large`]. The trial's engine work is added to `x`'s counts.
#[allow(
    clippy::too_many_arguments,
    reason = "the trial's game, its decision, player, step, shortcut, plan and count, and the asker's counts"
)]
pub fn trial<L: Layout>(
    t: &GameTable,
    s: &State<L>,
    d: &Decision<L>,
    me: Seat,
    seen: StepPosition,
    (shortcut, plan): (&ShortcutDef, Plan<'_>),
    count: Option<u32>,
    x: &mut Scratch<L>,
) -> Option<Trial> {
    let mut copy = s.clone();
    x.counts.copied();
    play(
        t,
        &mut copy,
        d,
        me,
        seen,
        (shortcut, plan),
        count,
        &mut x.counts,
    )
}

/// Plays `shortcut`'s iterations on `s` from `d`, the decision of `me`, with the opponents
/// passing, as [`trial`] says, and adds the engine's work to `counts`.
#[allow(
    clippy::too_many_arguments,
    reason = "the trial's game, its decision, player, step, shortcut, plan and count, and the asker's counts"
)]
fn play<L: Layout>(
    t: &GameTable,
    s: &mut State<L>,
    d: &Decision<L>,
    me: Seat,
    seen: StepPosition,
    shortcut: (&ShortcutDef, Plan<'_>),
    count: Option<u32>,
    counts: &mut Counts,
) -> Option<Trial> {
    let mut own = Scratch::new();
    // The trial's own chance, so the game's record of what chance produced is left alone.
    own.events.set_chance(Some(Chance::default()));
    let reached = play_on(t, s, d, me, seen, shortcut, count, &mut own);
    counts.add(&own.counts);
    reached
}

/// [`play`] with the trial's own scratch, `x`.
#[allow(
    clippy::too_many_arguments,
    reason = "the trial's game, its decision, player, step, shortcut, plan and count, and its scratch"
)]
fn play_on<L: Layout>(
    t: &GameTable,
    s: &mut State<L>,
    d: &Decision<L>,
    me: Seat,
    seen: StepPosition,
    (shortcut, plan): (&ShortcutDef, Plan<'_>),
    count: Option<u32>,
    x: &mut Scratch<L>,
) -> Option<Trial> {
    let mut trial = Trial {
        reached: false,
        could_act: [false; Seat::MAX],
    };
    if !at_decision(t, s, x, d, seen)? {
        return Some(trial);
    }
    let mut d = d.clone();
    let mut progress = Progress::default();
    loop {
        if d.decider != me && d.kind == DecisionKind::Priority && progress.ran == 0 {
            let acts = |c| !matches!(d.candidates.option(c), Some(Opt::Pass | Opt::Mana { .. }));
            trial.could_act[d.decider.index()] |= choices(&d).any(acts);
        }
        let c = if d.len() == 1 {
            Choice(0)
        } else if d.decider == me {
            match answer(t, s, &d, shortcut, plan, count, &mut progress) {
                Ok(c) => c,
                Err(stop) => {
                    trial.reached = stop == Stop::Done;
                    return Some(trial);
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
        // Nobody reads the copy's events.
        x.events.drain_tagged().for_each(drop);
        d = match step {
            Some(Step::Decide(next)) => next,
            Some(Step::Over(Outcome::Win(winner))) => {
                trial.reached = winner == me && count.is_none();
                return Some(trial);
            }
            Some(Step::Over(_)) | None => return Some(trial),
        };
    }
}

/// Whether `s` stands at decision `d`, as a decision the engine's `next` returned does. A
/// decision an agent is asked inline, in the middle of a resolution, is not: a trial can't
/// apply an answer to it. None if `s` runs out of its layout's capacity on the way.
fn at_decision<L: Layout>(
    t: &GameTable,
    s: &mut State<L>,
    x: &mut Scratch<L>,
    d: &Decision<L>,
    seen: StepPosition,
) -> Option<bool> {
    // A state with no pending machine only asks priority or trigger order; any other decision
    // was asked inline or on a resolution preview, where a resolving spell has no stack entry.
    if matches!(s.pending(), Pending::None)
        && !matches!(d.kind, DecisionKind::Priority | DecisionKind::TriggerOrder)
    {
        return Some(false);
    }
    let now = next_in_step(s, t, x, &mut Replay, seen);
    if ran_out(s) {
        return None;
    }
    x.events.drain_tagged().for_each(drop);
    Some(matches!(now,
        Some(Step::Decide(now)) if now.kind == d.kind && now.len() == d.len() && now.decider == d.decider))
}

/// Whether the engine stalled the game because a capacity of its layout ran out.
fn ran_out<L: Layout>(s: &State<L>) -> bool {
    s.outcome() == Some(Outcome::Stalled(StallReason::Capacity))
}

/// The first answer, for `d`, a decision of its own decider in `s`, of a shortcut of `shortcuts`
/// whose pieces are placed and whose trial run wins the game for them: a loop that runs until
/// the game ends, within the step the game is in, or, given the rollout policy `finisher`, a
/// loop with [`Finish::AttackWithAll`] started at their precombat main phase priority, followed
/// by the attack, for some count of iterations up to [`MOST_FINISHED`]. None if no shortcut
/// wins. The trial plays on a copy with the decision budgets lifted as a player game's are,
/// since the loop's casts would pass a search's budget of decisions in a turn. A copy that runs
/// out of the capacity of its layout counts as not winning. The trials' engine work is added to
/// `x`'s counts.
#[cold]
#[inline(never)]
pub fn winning<L: Layout>(
    t: &GameTable,
    s: &State<L>,
    d: &Decision<L>,
    shortcuts: &[&'static ShortcutDef],
    finisher: Option<&RolloutPolicy>,
    x: &mut Scratch<L>,
) -> Option<Choice> {
    winning_counted(t, s, d, shortcuts, finisher, &mut x.counts)
}

/// [`winning`], its trials' engine work added to `counts`.
fn winning_counted<L: Layout>(
    t: &GameTable,
    s: &State<L>,
    d: &Decision<L>,
    shortcuts: &[&'static ShortcutDef],
    finisher: Option<&RolloutPolicy>,
    counts: &mut Counts,
) -> Option<Choice> {
    let me = d.decider;
    shortcuts.iter().find_map(|&shortcut| {
        if finish::finishes(shortcut) {
            finish::winning_count(t, s, d, shortcut, finisher?, counts)?;
            return answer(
                t,
                s,
                d,
                shortcut,
                Plan::default(),
                None,
                &mut Progress::default(),
            )
            .ok();
        }
        let first = first_answer(t, s, d, shortcut)?;
        let mut copy = s.clone();
        counts.copied();
        lift_limits(&mut copy);
        let seen = s.step_position();
        let plan = Plan::default();
        let won = play(t, &mut copy, d, me, seen, (shortcut, plan), None, counts)
            .is_some_and(|trial| trial.reached);
        won.then_some(first)
    })
}

/// At `d`, a priority of its own player's in `s`, plays a shortcut of `shortcuts` whose trial run
/// wins ([`winning`], with `finisher` blocking for the opponents after a loop that wins by
/// attacking) on `s` itself, leaving it at the game's end with its own profile: the loop as
/// one move, whose result is the trial's end state. False, with `s` unchanged, where none
/// wins. The engine's work is added to `x`'s counts.
#[cold]
#[inline(never)]
pub fn run<L: Layout>(
    t: &GameTable,
    s: &mut State<L>,
    d: &Decision<L>,
    shortcuts: &[&'static ShortcutDef],
    finisher: Option<&RolloutPolicy>,
    x: &mut Scratch<L>,
) -> bool {
    if d.kind != DecisionKind::Priority || d.decider != d.player {
        return false;
    }
    let me = d.decider;
    shortcuts.iter().any(|&shortcut| {
        if finish::finishes(shortcut) {
            let Some(policy) = finisher else {
                return false;
            };
            let profile = s.profile();
            let Some((_, mut end)) =
                finish::winning_count(t, s, d, shortcut, policy, &mut x.counts)
            else {
                return false;
            };
            end.set_profile(profile);
            *s = end;
            return true;
        }
        if first_answer(t, s, d, shortcut).is_none() {
            return false;
        }
        let mut copy = s.clone();
        x.counts.copied();
        let profile = copy.profile();
        lift_limits(&mut copy);
        let seen = s.step_position();
        let plan = Plan::default();
        let trial = play(
            t,
            &mut copy,
            d,
            me,
            seen,
            (shortcut, plan),
            None,
            &mut x.counts,
        );
        if !trial.is_some_and(|trial| trial.reached) {
            return false;
        }
        copy.set_profile(profile);
        *s = copy;
        true
    })
}

/// The answer `shortcut` gives first at `d`, where it runs until the game ends and its pieces
/// are placed for `d`'s decider.
fn first_answer<L: Layout>(
    t: &GameTable,
    s: &State<L>,
    d: &Decision<L>,
    shortcut: &ShortcutDef,
) -> Option<Choice> {
    if shortcut.outcome != ShortcutOutcome::Win || !ready(t, s, d.decider, shortcut) {
        return None;
    }
    answer(
        t,
        s,
        d,
        shortcut,
        Plan::default(),
        None,
        &mut Progress::default(),
    )
    .ok()
}

/// Lifts the decision budgets of `s` as a player game's are.
fn lift_limits<L: Layout>(s: &mut State<L>) {
    s.set_profile(Profile {
        limits: Limits::PLAYER,
        ..s.profile()
    });
}

/// A shortcut an agent proposes: a loop that repeats a specified number of times, or one that
/// runs until the game ends ([CR 733.2a]): "This sequence may be a non-repetitive series of
/// choices, a loop that repeats a specified number of times, multiple loops, or nested loops".
///
/// [CR 733.2a]: https://yawgatog.com/resources/magic-rules/#R7332a
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Proposal {
    /// Its place in the shortcuts [`propose`] was given.
    pub shortcut: usize,
    /// How many iterations it runs; none for a loop that runs until the game ends.
    pub count: Option<u32>,
    /// For each of the shortcut's options, the alternative chosen: each its first, the default.
    pub picks: Vec<u8>,
    /// The opponent [`ShortcutPick::Opponent`] names, the one with the least life; none in a
    /// game of two, where it is the other player.
    pub opponent: Option<Seat>,
}

/// The shortcut of `kept` that `seat` proposes at their decision `d` in `s`, if one wins for
/// them, with the number of times it repeats ([CR 733.2a]). In order of `kept`, the first that
/// is either
///
/// - a loop that runs until the game ends ([`ShortcutOutcome::Win`]) whose trial run wins, or
/// - a loop with [`Finish::AttackWithAll`], at `seat`'s own precombat main phase priority with
///   the stack empty, whose trial followed by the attack has them win this turn, with the
///   smallest such count of 1, 2, 4 and so on, up to its `max` capped at [`MOST_FINISHED`].
///
/// Options keep their default alternatives. None at a decision that is not `seat`'s
/// priority, or where no shortcut wins. A trial whose copy runs out of the capacity of its
/// layout counts as not winning. The trials' engine work is added to `x`'s counts.
///
/// [CR 733.2a]: https://yawgatog.com/resources/magic-rules/#R7332a
#[cold]
#[inline(never)]
pub fn propose<L: Layout>(
    t: &GameTable,
    s: &State<L>,
    d: &Decision<L>,
    seat: Seat,
    kept: &[&'static ShortcutDef],
    x: &mut Scratch<L>,
) -> Option<Proposal> {
    if d.kind != DecisionKind::Priority || d.decider != seat || d.player != seat {
        return None;
    }
    // The blocks after a loop's attack are the rollout policy's, built only for a game where
    // such a loop is ready to start.
    let mut policy = None;
    kept.iter().enumerate().find_map(|(i, &shortcut)| {
        let count = match shortcut.outcome {
            ShortcutOutcome::Win => {
                first_answer(t, s, d, shortcut)?;
                let mut copy = s.clone();
                x.counts.copied();
                lift_limits(&mut copy);
                let seen = s.step_position();
                let plan = (shortcut, Plan::default());
                let trial = play(t, &mut copy, d, seat, seen, plan, None, &mut x.counts);
                trial.is_some_and(|trial| trial.reached).then_some(None)?
            }
            ShortcutOutcome::Times {
                finish: Finish::AttackWithAll,
                ..
            } => {
                if !finish::before_combat(s, d) || !ready(t, s, seat, shortcut) {
                    return None;
                }
                let policy = policy.get_or_insert_with(|| RolloutPolicy::new(t));
                let (count, _) = finish::winning_count(t, s, d, shortcut, policy, &mut x.counts)?;
                Some(count)
            }
            ShortcutOutcome::Times {
                finish: Finish::None,
                ..
            } => return None,
        };
        let opponents = s.opponents_of(seat);
        let opponent = (opponents.count() > 1)
            .then(|| (opponents.in_seat_order()).min_by_key(|&p| s.player(p).life().quantity_i64()))
            .flatten();
        Some(Proposal {
            shortcut: i,
            count,
            picks: vec![0; shortcut.options.len()],
            opponent,
        })
    })
}
