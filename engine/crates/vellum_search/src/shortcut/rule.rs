//! The rollout policy's shortcut rule ([`rule`]): it runs a shortcut that wins, answers an opponent's
//! spell that would hand them one, picks the choice that completes one of its own, and keeps
//! the pieces when cards go to its hand or back to its library.

use std::cell::Cell;

use vellum_engine::card::{Place, ShortcutDef};
use vellum_engine::chance::Chance;
use vellum_engine::{
    Choice, Counts, Decision, DecisionKind, GameTable, Layout, Observation, Opt, Replay, Scratch,
    State, Step, StepPosition, apply, next_in_step,
};

use super::{
    at_decision, at_hand, choices, find, finishes, lift_limits, ran_out, ready, winning_counted,
};
use crate::RolloutPolicy;

/// The most candidates a choice that is not a priority may have for [`rule`] to try each of
/// them: each try plays the rest of the step on a copy of the game.
const MOST_TRIED: usize = 16;

/// The most candidates a priority may have for [`rule`] to look for one that stops an
/// opponent's shortcut.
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
    /// [`run`] and found no shortcut that wins: [`rule`] then skips the same trial ([`after_run`]).
    static AFTER_RUN: Cell<bool> = const { Cell::new(false) };
}

/// `choose`'s answer, given where the rollout loop has just tried [`run`] at the same decision
/// and no shortcut won, so [`rule`] does not play the same trials again.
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

/// The rollout policy's shortcut rule, for `d`, a decision of its own player's in `s`, with the
/// shortcuts of `policy`, which also blocks for the opponents in the attack after a loop that
/// wins by attacking ([`Finish::AttackWithAll`]). In order:
///
/// 1. The first answer of a shortcut whose trial run wins from here ([`winning`]),
///    except at a priority where the rollout loop has just found none does ([`after_run`]),
///    or a pass where the player's own item is on top of the stack ([`continuing`]).
/// 2. At a priority with something on the stack, where passing lets an opponent reach a
///    priority in this step from which their shortcut wins, the first other candidate after which
///    none does ([`defuse`]): the opponent's pieces valued as a threat.
/// 3. At a choice that is not a priority, of at most [`MOST_TRIED`] candidates, the first
///    after which the player reaches a priority in this step from which a shortcut wins
///    ([`winning_after`]). Only for a shortcut the player holds the cards of ([`at_hand`]) and
///    has not yet placed: one already placed wins at the next priority whatever this choice
///    is, and looking ahead for it would cost a trial for each candidate. At the `root`, an
///    agent's real decision, it looks ahead at a priority too, such as one where a spell that
///    puts a piece onto the battlefield sets up the shortcut. A rollout asks this rule at each of
///    its priorities, where that look ahead would cost more than the rollout itself.
/// 4. At a choice of objects bound for the hand, the first that is a piece; at one bound for
///    an end of the library, the first that is not, where some candidate is ([`keep_pieces`]).
///
/// None where no step answers. The trials' engine work waits for [`charge`].
///
/// [`Finish::AttackWithAll`]: vellum_engine::card::Finish::AttackWithAll
#[cold]
#[inline(never)]
pub(crate) fn rule<L: Layout>(
    t: &GameTable,
    s: &State<L>,
    d: &Decision<L>,
    policy: &RolloutPolicy,
    root: bool,
) -> Option<Choice> {
    let mut counts = Counts::default();
    let answer = rule_with(t, s, d, policy, root, &mut counts);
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
    policy: &RolloutPolicy,
    root: bool,
    counts: &mut Counts,
) -> Option<Choice> {
    let shortcuts = policy.shortcuts();
    let tried = d.kind == DecisionKind::Priority && AFTER_RUN.get();
    if !tried && let Some(c) = winning_counted(t, s, d, shortcuts, Some(policy), counts) {
        return Some(continuing(s, d).unwrap_or(c));
    }
    if d.kind == DecisionKind::Priority
        && let Some(c) = defuse(t, s, d, policy, counts)
    {
        return Some(c);
    }
    if (root || d.kind != DecisionKind::Priority)
        && d.len() <= MOST_TRIED
        && (shortcuts.iter())
            .any(|shortcut| at_hand(t, s, d.player, shortcut) && !ready(t, s, d.player, shortcut))
        && let Some(c) = choices(d).find(|&c| winning_after(t, s, d, c, policy, counts))
    {
        return Some(c);
    }
    if d.kind == DecisionKind::Priority {
        return None;
    }
    keep_pieces(t, s, d, shortcuts)
}

/// The pass at `d`, a priority at which a shortcut wins, where the top of the stack in `s` is the
/// player's own spell or ability; none elsewhere. The rule keeps no record of a run, so at
/// each of the player's priorities it would start the loop again at its first step, such as
/// Acererak the Archlich's free cast. But a shortcut's iteration ends with passes that let its
/// own items resolve, such as the room ability that venturing puts on the stack. Cast again
/// above that room, and the room never resolves: the trial run still wins, since it plays its
/// passes, but the real game piles up rooms until the turn passes its decision budget. A pass
/// lets the item resolve, and the player's next priority starts the next iteration. The
/// rollout policy's own scores are not asked either, as they would cast the free creature.
fn continuing<L: Layout>(s: &State<L>, d: &Decision<L>) -> Option<Choice> {
    let own = d.kind == DecisionKind::Priority
        && (s.stack().last()).is_some_and(|top| top.controller() == d.player);
    own.then(|| find(d, |o| o == Opt::Pass)).flatten()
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
/// from which a shortcut of `policy`'s wins, with every other choice finished with nothing more
/// picked where it can be, else its first candidate ([`finish_toward`]), and every priority
/// before it passed. Where a shortcut wins by attacking ([`finishes`]), the player's priorities
/// with something on the stack are passed too, until one with the stack empty: a spell that
/// places a piece is on the stack at the first priority after it is cast, and such a loop
/// starts only from an empty stack. A table without one looks no further than the first
/// priority, which costs its games no more trials.
fn winning_after<L: Layout>(
    t: &GameTable,
    s: &State<L>,
    d: &Decision<L>,
    c: Choice,
    policy: &RolloutPolicy,
    counts: &mut Counts,
) -> bool {
    let shortcuts = policy.shortcuts();
    let finishing = shortcuts.iter().any(|shortcut| finishes(shortcut));
    let me = d.player;
    let mut copy = ahead(s, counts);
    let seen = s.step_position();
    let mut own = Scratch::for_trial();
    own.events.set_chance(Some(Chance::default()));
    let reached = (|| {
        if !at_decision(t, &mut copy, &mut own, d, seen)? {
            return Some(false);
        }
        let mut c = c;
        for _ in 0..MOST_AHEAD {
            let next = step_ahead(t, &mut copy, &mut own, c, seen)?;
            if next.decider == me && next.kind == DecisionKind::Priority {
                if winning_counted(t, &copy, &next, shortcuts, Some(policy), &mut own.counts)
                    .is_some()
                {
                    return Some(true);
                }
                if !finishing || copy.stack().is_empty() {
                    return Some(false);
                }
            }
            c = finish_toward(t, &copy, &next, policy)?;
        }
        Some(false)
    })();
    counts.add(&own.counts);
    reached == Some(true)
}

/// [`finish`], except that, where a shortcut of `policy`'s wins by attacking ([`finishes`]), a
/// target is chosen as `policy` would choose it, and any other choice
/// of objects that is not a priority takes the first candidate that is a piece of a shortcut of
/// `policy`'s or a card one needs one of, as when a spell puts a permanent onto the battlefield
/// from the hand: the look ahead then follows a cast that places a piece. A target is not
/// picked that way, since an effect aimed at a piece, such as Pestermite's tap, may undo the
/// loop it was meant to start.
fn finish_toward<L: Layout>(
    t: &GameTable,
    s: &State<L>,
    d: &Decision<L>,
    policy: &RolloutPolicy,
) -> Option<Choice> {
    let shortcuts = policy.shortcuts();
    if d.kind == DecisionKind::Target && shortcuts.iter().any(|shortcut| finishes(shortcut)) {
        return Some(policy.decide_plain(t, Observation::new(s, d.decider), d));
    }
    if d.kind != DecisionKind::Priority
        && let Some(c) = choices(d).find(|&c| {
            let slot = match d.candidates.option(c) {
                Some(Opt::Object(slot)) => Some(slot),
                _ => d.candidates.object(c),
            };
            slot.is_some_and(|slot| {
                let name = s.name(t, slot);
                (shortcuts.iter()).any(|shortcut| {
                    (shortcut.pieces.iter().chain(shortcut.needs_one))
                        .any(|&(card, _)| card == name)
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
/// lets an opponent reach a priority in this step from which their shortcut wins, the first
/// other candidate after which none does ([`opponent_wins_after`]). None where passing hands
/// no opponent a win, or `d` has more than [`MOST_DEFUSED`] candidates.
fn defuse<L: Layout>(
    t: &GameTable,
    s: &State<L>,
    d: &Decision<L>,
    policy: &RolloutPolicy,
    counts: &mut Counts,
) -> Option<Choice> {
    let shortcuts = policy.shortcuts();
    if s.stack().is_empty()
        || d.len() > MOST_DEFUSED
        || !(s.opponents_of(d.player))
            .any(|them| (shortcuts.iter()).any(|shortcut| at_hand(t, s, them, shortcut)))
    {
        return None;
    }
    let pass = find(d, |o| o == Opt::Pass)?;
    if !opponent_wins_after(t, s, d, pass, policy, counts) {
        return None;
    }
    choices(d)
        .filter(|&c| c != pass)
        .find(|&c| !opponent_wins_after(t, s, d, c, policy, counts))
}

/// Whether, after `c` answers `d`, an opponent of its player reaches a priority later in this
/// step from which a shortcut of `shortcuts` wins. The player passes and finishes each choice with
/// nothing more picked ([`finish`]); an opponent's choice that is not a priority takes the
/// first candidate of at most [`MOST_TRIED`] after which their shortcut wins
/// ([`winning_after`]), else is finished as the player's are.
fn opponent_wins_after<L: Layout>(
    t: &GameTable,
    s: &State<L>,
    d: &Decision<L>,
    c: Choice,
    policy: &RolloutPolicy,
    counts: &mut Counts,
) -> bool {
    let shortcuts = policy.shortcuts();
    let me = d.player;
    let mut copy = ahead(s, counts);
    let seen = s.step_position();
    let mut own = Scratch::for_trial();
    own.events.set_chance(Some(Chance::default()));
    let reached = (|| {
        if !at_decision(t, &mut copy, &mut own, d, seen)? {
            return Some(false);
        }
        let mut c = c;
        for _ in 0..MOST_AHEAD {
            let next = step_ahead(t, &mut copy, &mut own, c, seen)?;
            let theirs = s.are_opponents(me, next.decider);
            if theirs && next.kind == DecisionKind::Priority {
                if winning_counted(t, &copy, &next, shortcuts, Some(policy), &mut own.counts)
                    .is_some()
                {
                    return Some(true);
                }
            } else if theirs
                && next.len() <= MOST_TRIED
                && let Some(a) = choices(&next)
                    .find(|&a| winning_after(t, &copy, &next, a, policy, &mut own.counts))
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
/// a piece of a shortcut of `shortcuts` or a card one needs one of; at one bound for an end of the
/// library, where some candidate is such a card, the first object candidate that is not.
fn keep_pieces<L: Layout>(
    t: &GameTable,
    s: &State<L>,
    d: &Decision<L>,
    shortcuts: &[&'static ShortcutDef],
) -> Option<Choice> {
    if d.kind != DecisionKind::ChooseObject {
        return None;
    }
    let piece = |c: Choice| {
        d.candidates.object(c).is_some_and(|slot| {
            let name = s.name(t, slot);
            (shortcuts.iter()).any(|shortcut| {
                (shortcut.pieces.iter().chain(shortcut.needs_one)).any(|&(card, _)| card == name)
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
