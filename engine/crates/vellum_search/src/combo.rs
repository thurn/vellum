//! Combo entries for the session and the agents: a loop a player can run, such as Acererak the
//! Archlich cast for free again and again, written as a `vellum_card::ComboDef` (one file per
//! combo in `vellum_cards`' `src/combos/`), which [`GameTable::combos`] keeps for a game whose
//! cards include its pieces.
//!
//! A win by a loop of 80 casts lies beyond any search's per-decision budget, so a search can't
//! value assembling the pieces or running the loop. Here a combo's iterations are played on a
//! copy of the game, the trial run, with the opponents passing at each priority: a decision
//! from which the trial run wins is as good as won for its player ([`winning`], [`run`]). The
//! session offers its combo shortcuts from the same trial run ([`trial`]) and answers the
//! human's decisions in a run from [`answer`].
//!
//! A trial's engine work is added to the counts of the asking search's `Scratch`, so a
//! decision costs the same engine steps however many trials it runs.
//!
//! The rollout policy plays the same trials through [`rule`]: it runs a combo that wins,
//! answers an opponent's spell that would hand them one, picks the choice that completes one
//! of its own, and keeps the pieces when cards go to its hand or back to its library.

use std::cell::Cell;

use vellum_engine::card::{Ability, ComboDef, ComboOutcome, ComboPick, ComboStep, Place, Purpose};
use vellum_engine::chance::Chance;
use vellum_engine::profile::Limits;
use vellum_engine::state::{Pending, StackEntry};
use vellum_engine::{
    Choice, Counts, Decision, DecisionKind, GameTable, Large, Layout, Opt, Outcome, Profile,
    Relayout, Replay, Scratch, Seat, StallReason, State, Step, StepPosition, UnsignedNumber, Zone,
    ZoneKey, apply, next_in_step,
};

/// The most iterations a combo that runs until the game ends plays, in its trial run and in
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
    /// For a [`ComboStep::Pass`] under way, the stack entry it is waiting to see resolve.
    top: Option<StackEntry<Large>>,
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

/// The combo player's answer to their decision `d` in `s`, the game of `t`, as `combo` gives
/// it, with `progress` the run so far, which this moves on. `count` is how many iterations
/// the run plays, if it does not run until the game ends.
///
/// At a priority, the run takes the next step of its iteration. [`ComboStep::Pass`] passes
/// until the entry on top of the stack when it began has left the stack, and with the stack
/// empty there is nothing to wait for. Once the last step is taken, the next priority begins
/// the next iteration, or ends the run with `count` done. Any other decision is answered by
/// the first of [`ComboDef::answers`] for its purpose that names a candidate.
///
/// # Errors
///
/// [`Stop::Done`] where the run has played its `count`, and [`Stop::Failed`] where it can't go
/// on.
pub fn answer<L: Layout>(
    t: &GameTable,
    s: &State<L>,
    d: &Decision<L>,
    combo: &ComboDef,
    count: Option<u32>,
    progress: &mut Progress,
) -> Result<Choice, Stop> {
    if d.kind != DecisionKind::Priority {
        return (combo.answers.iter())
            .filter(|a| a.purpose == d.prompt.purpose)
            .find_map(|a| pick(t, s, d, a.pick))
            .ok_or(Stop::Failed);
    }
    let pass = || find(d, |o| o == Opt::Pass).ok_or(Stop::Failed);
    loop {
        let Some(&step) = combo.iteration.get(progress.step) else {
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
            ComboStep::Pass => {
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
            ComboStep::Cast { card, costs } => {
                progress.step += 1;
                return find(d, |o| {
                    matches!(o, Opt::Cast { slot, costs: c, .. } if c == costs && s.name(t, slot) == card)
                })
                .ok_or(Stop::Failed);
            }
            ComboStep::TapForMana { card } => {
                progress.step += 1;
                return find(
                    d,
                    |o| matches!(o, Opt::Mana { slot, .. } if s.name(t, slot) == card),
                )
                .ok_or(Stop::Failed);
            }
            ComboStep::Activate { card, ability } => {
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
    (0..d.len()).map(|i| Choice(u16::try_from(i).unwrap_or(u16::MAX)))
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

/// The candidate of `d` that `pick` names, if one is offered.
fn pick<L: Layout>(
    t: &GameTable,
    s: &State<L>,
    d: &Decision<L>,
    pick: ComboPick,
) -> Option<Choice> {
    let player = d.player;
    match pick {
        ComboPick::Named(name) => find(d, |o| match o {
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
        ComboPick::Opponent => find(d, |o| {
            matches!(o, Opt::Player(p) | Opt::AttackPlayer(p) if p != player)
                || (o == Opt::Defender(None))
        }),
        ComboPick::You => find(d, |o| matches!(o, Opt::Player(p) if p == player)),
        ComboPick::Yes => find(d, |o| o == Opt::Yes),
        ComboPick::No => find(d, |o| o == Opt::No),
        // A choice of objects is finished with none picked (a scry keeps its cards on top);
        // anything else takes what the engine offers first, as its proposed payment.
        ComboPick::Default => find(d, |o| o == Opt::Done).or((!d.is_empty()).then_some(Choice(0))),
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

/// Whether `combo`'s pieces are where it says, for `player`: in their zone, and on the
/// battlefield under their control.
pub fn placed<L: Layout>(t: &GameTable, s: &State<L>, player: Seat, combo: &ComboDef) -> bool {
    (combo.pieces.iter()).all(|&piece| has(t, s, player, piece))
}

/// Whether `combo`'s pieces are placed for `player` and, where it lists cards it needs one of,
/// one of them is where it says: a loop missing all of them can't run, so no trial is played.
fn ready<L: Layout>(t: &GameTable, s: &State<L>, player: Seat, combo: &ComboDef) -> bool {
    placed(t, s, player, combo)
        && (combo.needs_one.is_empty()
            || (combo.needs_one.iter()).any(|&card| has(t, s, player, card)))
}

/// Whether `player` holds every card `combo` needs, each where it says, in their hand or on
/// the battlefield under their control, and, where it lists cards it needs one of, one of
/// those the same way. A look ahead within the step finds a winning combo only where this
/// holds as it starts, unless a card comes from elsewhere on the way, such as a tutor's, so
/// [`rule`] looks ahead only where it holds: each look ahead plays the rest of the step.
fn at_hand<L: Layout>(t: &GameTable, s: &State<L>, player: Seat, combo: &ComboDef) -> bool {
    let held = |&(card, zone): &(&str, Zone)| {
        has(t, s, player, (card, zone))
            || has(t, s, player, (card, Zone::Hand))
            || has(t, s, player, (card, Zone::Battlefield))
    };
    combo.pieces.iter().all(held)
        && (combo.needs_one.is_empty() || combo.needs_one.iter().any(held))
}

/// Whether `player` has `card` in `zone`, controlling it on the battlefield.
fn has<L: Layout>(t: &GameTable, s: &State<L>, player: Seat, (card, zone): (&str, Zone)) -> bool {
    s.zone(ZoneKey::Of(player, zone)).any(|slot| {
        s.name(t, slot) == card && (zone != Zone::Battlefield || s.controller(slot) == player)
    })
}

/// Whether `combo`, started by `me` at their decision `d` in `s`, reaches its outcome when
/// played on a copy of the game with the opponents passing at every priority: the game ends
/// with `me` winning for a combo with no `count`, or `count` iterations complete. `seen` is
/// the step the game is in: a run that goes past it fails. None if the copy runs out of the
/// capacity of its layout, where the caller may try again in [`Large`]. The trial's engine
/// work is added to `x`'s counts.
#[allow(
    clippy::too_many_arguments,
    reason = "the trial's game, its decision, player, step, combo and count, and the asker's counts"
)]
pub fn trial<L: Layout>(
    t: &GameTable,
    s: &State<L>,
    d: &Decision<L>,
    me: Seat,
    seen: StepPosition,
    combo: &ComboDef,
    count: Option<u32>,
    x: &mut Scratch<L>,
) -> Option<bool> {
    let mut copy = s.clone();
    x.counts.copied();
    play(t, &mut copy, d, me, seen, combo, count, &mut x.counts)
}

/// Plays `combo`'s iterations on `s` from `d`, the decision of `me`, with the opponents
/// passing, as [`trial`] says, and adds the engine's work to `counts`.
#[allow(
    clippy::too_many_arguments,
    reason = "the trial's game, its decision, player, step, combo and count, and the asker's counts"
)]
fn play<L: Layout>(
    t: &GameTable,
    s: &mut State<L>,
    d: &Decision<L>,
    me: Seat,
    seen: StepPosition,
    combo: &ComboDef,
    count: Option<u32>,
    counts: &mut Counts,
) -> Option<bool> {
    let mut own = Scratch::new();
    // The trial's own chance, so the game's record of what chance produced is left alone.
    own.events.set_chance(Some(Chance::default()));
    let reached = play_on(t, s, d, me, seen, combo, count, &mut own);
    counts.add(&own.counts);
    reached
}

/// [`play`] with the trial's own scratch, `x`.
#[allow(
    clippy::too_many_arguments,
    reason = "the trial's game, its decision, player, step, combo and count, and its scratch"
)]
fn play_on<L: Layout>(
    t: &GameTable,
    s: &mut State<L>,
    d: &Decision<L>,
    me: Seat,
    seen: StepPosition,
    combo: &ComboDef,
    count: Option<u32>,
    x: &mut Scratch<L>,
) -> Option<bool> {
    if !at_decision(t, s, x, d, seen)? {
        return Some(false);
    }
    let mut d = d.clone();
    let mut progress = Progress::default();
    loop {
        let c = if d.len() == 1 {
            Choice(0)
        } else if d.decider == me {
            match answer(t, s, &d, combo, count, &mut progress) {
                Ok(c) => c,
                Err(stop) => return Some(stop == Stop::Done),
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
                return Some(winner == me && count.is_none());
            }
            Some(Step::Over(_)) | None => return Some(false),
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

/// The first answer, for `d`, a decision of its own decider in `s`, of a combo of `combos`
/// that runs until the game ends and whose pieces are placed and trial run wins the game for
/// them within the step the game is in; none if no combo does. The trial plays on a copy with
/// the decision budgets lifted as a player game's are, since the loop's casts would pass a
/// search's budget of decisions in a turn. A copy that runs out of the capacity of its layout
/// counts as not winning. The trials' engine work is added to `x`'s counts.
#[cold]
#[inline(never)]
pub fn winning<L: Layout>(
    t: &GameTable,
    s: &State<L>,
    d: &Decision<L>,
    combos: &[&'static ComboDef],
    x: &mut Scratch<L>,
) -> Option<Choice> {
    winning_counted(t, s, d, combos, &mut x.counts)
}

/// [`winning`], its trials' engine work added to `counts`.
fn winning_counted<L: Layout>(
    t: &GameTable,
    s: &State<L>,
    d: &Decision<L>,
    combos: &[&'static ComboDef],
    counts: &mut Counts,
) -> Option<Choice> {
    let me = d.decider;
    combos.iter().find_map(|&combo| {
        let first = first_answer(t, s, d, combo)?;
        let mut copy = s.clone();
        counts.copied();
        lift_limits(&mut copy);
        let seen = s.step_position();
        let won = play(t, &mut copy, d, me, seen, combo, None, counts) == Some(true);
        won.then_some(first)
    })
}

/// At `d`, a priority of its own player's in `s`, plays a combo of `combos` whose trial run
/// wins on `s` itself, leaving it at the game's end with its own profile: the loop as one
/// move, whose result is the trial's end state. False, with `s` unchanged, where none wins.
/// The engine's work is added to `x`'s counts.
#[cold]
#[inline(never)]
pub fn run<L: Layout>(
    t: &GameTable,
    s: &mut State<L>,
    d: &Decision<L>,
    combos: &[&'static ComboDef],
    x: &mut Scratch<L>,
) -> bool {
    if d.kind != DecisionKind::Priority || d.decider != d.player {
        return false;
    }
    let me = d.decider;
    combos.iter().any(|&combo| {
        if first_answer(t, s, d, combo).is_none() {
            return false;
        }
        let mut copy = s.clone();
        x.counts.copied();
        let profile = copy.profile();
        lift_limits(&mut copy);
        let seen = s.step_position();
        if play(t, &mut copy, d, me, seen, combo, None, &mut x.counts) != Some(true) {
            return false;
        }
        copy.set_profile(profile);
        *s = copy;
        true
    })
}

/// The answer `combo` gives first at `d`, where it runs until the game ends and its pieces
/// are placed for `d`'s decider.
fn first_answer<L: Layout>(
    t: &GameTable,
    s: &State<L>,
    d: &Decision<L>,
    combo: &ComboDef,
) -> Option<Choice> {
    if combo.outcome != ComboOutcome::Win || !ready(t, s, d.decider, combo) {
        return None;
    }
    answer(t, s, d, combo, None, &mut Progress::default()).ok()
}

/// Lifts the decision budgets of `s` as a player game's are.
fn lift_limits<L: Layout>(s: &mut State<L>) {
    s.set_profile(Profile {
        limits: Limits::PLAYER,
        ..s.profile()
    });
}

/// The most candidates a choice that is not a priority may have for [`rule`] to try each of
/// them: each try plays the rest of the step on a copy of the game.
const MOST_TRIED: usize = 16;

/// The most candidates a priority may have for [`rule`] to look for one that stops an
/// opponent's combo.
const MOST_DEFUSED: usize = 32;

/// The most decisions a look ahead within the step plays before it gives up.
const MOST_AHEAD: u32 = 64;

thread_local! {
    /// The engine work [`rule`]'s trials did on this thread that no search's scratch has been
    /// charged with yet. The rollout policy answers without a scratch, so the rollout loop that
    /// asked it adds this work to its own counts after each decision ([`charge`]).
    static UNCHARGED: Cell<Counts> = Cell::new(Counts::default());
}

thread_local! {
    /// Whether the policy is answering a priority at which the rollout loop has just tried
    /// [`run`] and found no combo that wins: [`rule`] then skips the same trial ([`after_run`]).
    static AFTER_RUN: Cell<bool> = const { Cell::new(false) };
}

/// `choose`'s answer, given where the rollout loop has just tried [`run`] at the same decision
/// and no combo won, so [`rule`] does not play the same trials again.
#[cold]
#[inline(never)]
pub(crate) fn after_run<T>(choose: impl FnOnce() -> T) -> T {
    AFTER_RUN.set(true);
    let answer = choose();
    AFTER_RUN.set(false);
    answer
}

/// Adds the work [`rule`] did on this thread since the last charge to `x`'s counts.
#[cold]
#[inline(never)]
pub(crate) fn charge<L: Layout>(x: &mut Scratch<L>) {
    x.counts.add(&UNCHARGED.take());
}

/// Forgets the work [`rule`] did on this thread that nobody charged, as an answer outside a
/// search leaves: a search starting its rollouts calls this, so its budget never pays for work
/// that came before it.
#[cold]
#[inline(never)]
pub(crate) fn forget_work() {
    UNCHARGED.take();
}

/// The rollout policy's combo rule, for `d`, a decision of its own player's in `s`. In order:
///
/// 1. The first answer of a combo of `combos` whose trial run wins from here ([`winning`]),
///    except at a priority where the rollout loop has just found none does ([`after_run`]).
/// 2. At a priority with something on the stack, where passing lets an opponent reach a
///    priority in this step from which their combo wins, the first other candidate after which
///    none does ([`defuse`]): the opponent's pieces valued as a threat.
/// 3. At a choice that is not a priority, of at most [`MOST_TRIED`] candidates, the first
///    after which the player reaches a priority in this step from which a combo wins
///    ([`winning_after`]). Only for a combo the player holds the cards of ([`at_hand`]) and
///    has not yet placed: one already placed wins at the next priority whatever this choice
///    is, and looking ahead for it would cost a trial for each candidate. At the `root`, an
///    agent's real decision, it looks ahead at a priority too, such as one where a spell that
///    puts a piece onto the battlefield sets up the combo. A rollout asks this rule at each of
///    its priorities, where that look ahead would cost more than the rollout itself.
/// 4. At a choice of objects bound for the hand, the first that is a piece; at one bound for
///    an end of the library, the first that is not, where some candidate is ([`keep_pieces`]).
///
/// None where no step answers. The trials' engine work waits for [`charge`].
#[cold]
#[inline(never)]
pub(crate) fn rule<L: Layout>(
    t: &GameTable,
    s: &State<L>,
    d: &Decision<L>,
    combos: &[&'static ComboDef],
    root: bool,
) -> Option<Choice> {
    let mut counts = Counts::default();
    let answer = rule_with(t, s, d, combos, root, &mut counts);
    let mut uncharged = UNCHARGED.get();
    uncharged.add(&counts);
    UNCHARGED.set(uncharged);
    answer
}

/// [`rule`], its trials' work added to `counts`.
fn rule_with<L: Layout>(
    t: &GameTable,
    s: &State<L>,
    d: &Decision<L>,
    combos: &[&'static ComboDef],
    root: bool,
    counts: &mut Counts,
) -> Option<Choice> {
    let tried = d.kind == DecisionKind::Priority && AFTER_RUN.get();
    if !tried && let Some(c) = winning_counted(t, s, d, combos, counts) {
        return Some(c);
    }
    if d.kind == DecisionKind::Priority
        && let Some(c) = defuse(t, s, d, combos, counts)
    {
        return Some(c);
    }
    if (root || d.kind != DecisionKind::Priority)
        && d.len() <= MOST_TRIED
        && (combos.iter())
            .any(|combo| at_hand(t, s, d.player, combo) && !ready(t, s, d.player, combo))
        && let Some(c) = choices(d).find(|&c| winning_after(t, s, d, c, combos, counts))
    {
        return Some(c);
    }
    if d.kind == DecisionKind::Priority {
        return None;
    }
    keep_pieces(t, s, d, combos)
}

/// A copy of `s` to look ahead on, its decision budgets lifted as [`winning`]'s trials' are,
/// with the copy counted in `counts`.
fn ahead<L: Layout>(s: &State<L>, counts: &mut Counts) -> State<L> {
    let mut copy = s.clone();
    counts.copied();
    lift_limits(&mut copy);
    copy
}

/// Whether, after `c` answers `d`, its player reaches a priority of theirs later in this step
/// from which a combo of `combos` wins, with every other choice finished with nothing more
/// picked where it can be, else its first candidate, and every priority before it passed.
fn winning_after<L: Layout>(
    t: &GameTable,
    s: &State<L>,
    d: &Decision<L>,
    c: Choice,
    combos: &[&'static ComboDef],
    counts: &mut Counts,
) -> bool {
    let me = d.player;
    let mut copy = ahead(s, counts);
    let seen = s.step_position();
    let mut own = Scratch::new();
    own.events.set_chance(Some(Chance::default()));
    let reached = (|| {
        if !at_decision(t, &mut copy, &mut own, d, seen)? {
            return Some(false);
        }
        let mut c = c;
        for _ in 0..MOST_AHEAD {
            let next = step_ahead(t, &mut copy, &mut own, c, seen)?;
            if next.decider == me && next.kind == DecisionKind::Priority {
                return Some(winning_counted(t, &copy, &next, combos, &mut own.counts).is_some());
            }
            c = finish_toward(t, &copy, &next, combos)?;
        }
        Some(false)
    })();
    counts.add(&own.counts);
    reached == Some(true)
}

/// [`finish`], except that a choice of objects that is not a priority takes the first
/// candidate that is a piece of a combo of `combos` or a card one needs one of, as when
/// a spell puts a permanent onto the battlefield from the hand: the look ahead then
/// follows a cast that places a piece.
fn finish_toward<L: Layout>(
    t: &GameTable,
    s: &State<L>,
    d: &Decision<L>,
    combos: &[&'static ComboDef],
) -> Option<Choice> {
    if d.kind != DecisionKind::Priority
        && let Some(c) = choices(d).find(|&c| {
            let slot = match d.candidates.option(c) {
                Some(Opt::Object(slot)) => Some(slot),
                _ => d.candidates.object(c),
            };
            slot.is_some_and(|slot| {
                let name = s.name(t, slot);
                (combos.iter()).any(|combo| {
                    (combo.pieces.iter().chain(combo.needs_one)).any(|&(card, _)| card == name)
                })
            })
        })
    {
        return Some(c);
    }
    finish(d)
}

/// Applies `c` on `s` and goes on to the next decision in the step `seen`: none where the
/// step or the game ends first, or `s` runs out of its layout's capacity.
fn step_ahead<L: Layout>(
    t: &GameTable,
    s: &mut State<L>,
    x: &mut Scratch<L>,
    c: Choice,
    seen: StepPosition,
) -> Option<Decision<L>> {
    apply(s, t, x, &mut Replay, c);
    let step = next_in_step(s, t, x, &mut Replay, seen);
    if ran_out(s) {
        return None;
    }
    x.events.drain_tagged().for_each(drop);
    match step {
        Some(Step::Decide(next)) => Some(next),
        _ => None,
    }
}

/// The answer to `d` that does nothing more: a pass at a priority, the end of a choice of
/// objects, else the first candidate. None at a priority with no pass.
fn finish<L: Layout>(d: &Decision<L>) -> Option<Choice> {
    match find(d, |o| o == Opt::Pass || o == Opt::Done) {
        Some(c) => Some(c),
        None if d.kind == DecisionKind::Priority => None,
        None => Some(Choice(0)),
    }
}

/// At `d`, a priority of its player's with a spell or ability on the stack, where passing
/// lets an opponent reach a priority in this step from which their combo wins, the first
/// other candidate after which none does ([`opponent_wins_after`]). None where passing hands
/// no opponent a win, or `d` has more than [`MOST_DEFUSED`] candidates.
fn defuse<L: Layout>(
    t: &GameTable,
    s: &State<L>,
    d: &Decision<L>,
    combos: &[&'static ComboDef],
    counts: &mut Counts,
) -> Option<Choice> {
    if s.stack().is_empty()
        || d.len() > MOST_DEFUSED
        || !(s.opponents_of(d.player))
            .any(|them| (combos.iter()).any(|combo| at_hand(t, s, them, combo)))
    {
        return None;
    }
    let pass = find(d, |o| o == Opt::Pass)?;
    if !opponent_wins_after(t, s, d, pass, combos, counts) {
        return None;
    }
    choices(d)
        .filter(|&c| c != pass)
        .find(|&c| !opponent_wins_after(t, s, d, c, combos, counts))
}

/// Whether, after `c` answers `d`, an opponent of its player reaches a priority later in this
/// step from which a combo of `combos` wins. The player passes and finishes each choice with
/// nothing more picked ([`finish`]); an opponent's choice that is not a priority takes the
/// first candidate of at most [`MOST_TRIED`] after which their combo wins
/// ([`winning_after`]), else is finished as the player's are.
fn opponent_wins_after<L: Layout>(
    t: &GameTable,
    s: &State<L>,
    d: &Decision<L>,
    c: Choice,
    combos: &[&'static ComboDef],
    counts: &mut Counts,
) -> bool {
    let me = d.player;
    let mut copy = ahead(s, counts);
    let seen = s.step_position();
    let mut own = Scratch::new();
    own.events.set_chance(Some(Chance::default()));
    let reached = (|| {
        if !at_decision(t, &mut copy, &mut own, d, seen)? {
            return Some(false);
        }
        let mut c = c;
        for _ in 0..MOST_AHEAD {
            let next = step_ahead(t, &mut copy, &mut own, c, seen)?;
            let theirs = next.decider != me;
            if theirs && next.kind == DecisionKind::Priority {
                if winning_counted(t, &copy, &next, combos, &mut own.counts).is_some() {
                    return Some(true);
                }
            } else if theirs
                && next.len() <= MOST_TRIED
                && let Some(a) = choices(&next)
                    .find(|&a| winning_after(t, &copy, &next, a, combos, &mut own.counts))
            {
                c = a;
                continue;
            }
            c = finish(&next)?;
        }
        Some(false)
    })();
    counts.add(&own.counts);
    reached == Some(true)
}

/// At `d`, a choice of objects in `s` bound for its player's hand, the first candidate that is
/// a piece of a combo of `combos` or a card one needs one of; at one bound for an end of the
/// library, where some candidate is such a card, the first object candidate that is not.
fn keep_pieces<L: Layout>(
    t: &GameTable,
    s: &State<L>,
    d: &Decision<L>,
    combos: &[&'static ComboDef],
) -> Option<Choice> {
    if d.kind != DecisionKind::ChooseObject {
        return None;
    }
    let piece = |c: Choice| {
        d.candidates.object(c).is_some_and(|slot| {
            let name = s.name(t, slot);
            (combos.iter()).any(|combo| {
                (combo.pieces.iter().chain(combo.needs_one)).any(|&(card, _)| card == name)
            })
        })
    };
    match d.prompt.places[0] {
        Place::Hand => choices(d).find(|&c| piece(c)),
        Place::Top | Place::OnTop | Place::Bottom if choices(d).any(piece) => {
            choices(d).find(|&c| d.candidates.object(c).is_some() && !piece(c))
        }
        _ => None,
    }
}
