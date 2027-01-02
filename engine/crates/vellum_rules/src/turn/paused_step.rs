//! A step's turn-based actions that may pause at a replacement effect's choice (see [CR 616.1]),
//! as the draw step's draw may for a dredge.
//!
//! Implements: none. Replays turn-based actions when a replacement effect asks for a choice.
//!
//! The turn-based actions of a step are carried out as it begins, where no resolution is open
//! to pause. While such a choice can come up in the step
//! ([`crate::replacement::step_may_ask`]), the step begins on the state itself, so players see
//! it begin, and its turn-based actions run as a paused resolution's body does (architecture
//! §7.3): with the answers recorded so far, and with a scratch copy of the state as it began
//! kept to go back to. A question the record cannot answer undoes the run from the copy, and
//! waits in [`Pending::StepActions`] over the step as it began; its answer is recorded and the
//! actions run again from there. An inline source answers each question as the run stops at
//! it, and the actions run again with the answer recorded. With no such choice live, the step
//! ends and the next begins on the state itself, as before.
//!
//! The cards exiled until a permanent left the battlefield return the same way
//! ([`return_exiled`], [`Pending::Returning`]) when it left where nothing could pause and one of
//! them chooses something as it enters.
//!
//! [CR 616.1]: https://yawgatog.com/resources/magic-rules/#R6161

use crate::bitboard::Bitboard;
use crate::continuous::layers;
use crate::decision::{Answers, Decision};
use crate::fixed::Full;
use crate::game::Game;
use crate::layout::{Layout, Queue};
use crate::replacement::event::{self, Sink, Tagged};
use crate::scratch::Scratch;
use crate::state::{PausedRun, Pending, State, TurnStep};
use crate::table::{Capability, GameTable};
use crate::{casting, chance, stack::resolve, turn};
use vellum_card::FaceIx;

/// Ends the current step and begins the next ([`turn::end_step`]): the caller's way while a
/// replacement effect's choice can come up in the game ([`crate::replacement::may_ask`]). The
/// next step's turn-based actions run so that they can pause when that step may meet such a
/// choice ([`crate::replacement::step_may_ask`]), and on the state itself otherwise, so that
/// a step that cannot ask does not copy the state twice.
#[cold]
#[inline(never)]
pub(crate) fn end_step<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    x: &mut Scratch<L>,
    a: &mut dyn Answers<L>,
) -> Result<(), Full> {
    // The next step may be skipped as it would begin (see CR 614.10), which is asked before it does.
    if crate::replacement::steps::may_ask(s, t) {
        return run_pausing(s, t, x, a, PausedRun::TurnStart).map(|_| ());
    }
    if turn::end_step_before_actions(s, t, &mut x.events)? {
        if causes_events(s.turn().step(), t) && crate::replacement::step_may_ask(s, t, &x.events) {
            step_actions(s, t, x, a)?;
        } else {
            turn::step_actions(s, t, &mut x.events)?;
        }
        Ok(())
    } else {
        begin_turn(s, t, x, a)
    }
}

/// Whether the turn-based actions of `step` ([`turn::step_actions`]) may cause an event, such as a
/// draw, which a replacement effect may ask about. The other steps have none, or, as the
/// declare attackers step does, only open their declaration (see CR 703.4, which lists every
/// turn-based action), so they cannot ask in any game, and run on the state itself.
#[inline]
fn causes_events(step: TurnStep, t: &GameTable) -> bool {
    match step {
        TurnStep::Untap
        | TurnStep::Draw
        | TurnStep::DeclareBlockers
        | TurnStep::FirstStrikeDamage
        | TurnStep::CombatDamage
        | TurnStep::Cleanup => true,
        TurnStep::PrecombatMain => t.can(Capability::Saga) || t.has_attractions(),
        TurnStep::Upkeep
        | TurnStep::BeginningOfCombat
        | TurnStep::DeclareAttackers
        | TurnStep::EndOfCombat
        | TurnStep::PostcombatMain
        | TurnStep::End => false,
    }
}

/// Ends a cleanup step that gave no player priority, and begins what comes next.
#[inline]
pub(crate) fn finish_cleanup<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    x: &mut Scratch<L>,
    a: &mut dyn Answers<L>,
) -> Result<(), Full> {
    if crate::replacement::turn_start_may_ask(t) {
        if turn::finish_cleanup_before_turn(s, t, &mut x.events)? {
            begin_turn(s, t, x, a)?;
        }
        Ok(())
    } else if t.can(Capability::TurnStructure) {
        turn::finish_planned_cleanup(s, t, &mut x.events)
    } else {
        turn::finish_unplanned_cleanup(s, t, &mut x.events)
    }
}

/// Begins the next turn ([`turn::begin_turn`]), as a run that can pause where day or night
/// may turn over a permanent that asks what it does as it transforms
/// ([`crate::replacement::turn_start_may_ask`]).
fn begin_turn<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    x: &mut Scratch<L>,
    a: &mut dyn Answers<L>,
) -> Result<(), Full> {
    if crate::replacement::turn_start_may_ask(t) && !turn::at_turn_limit(s) {
        run_pausing(s, t, x, a, PausedRun::TurnStart).map(|_| ())
    } else {
        turn::begin_turn(s, t, &mut x.events)
    }
}

/// Runs the turn-based actions of the step that has just begun on a copy of the state, so
/// that a question can pause them.
pub(crate) fn step_actions<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    x: &mut Scratch<L>,
    a: &mut dyn Answers<L>,
) -> Result<(), Full> {
    run_pausing(s, t, x, a, PausedRun::StepActions).map(|_| ())
}

/// Returns the cards exiled until a permanent left the battlefield that wait for a choice one
/// of them makes as it enters ([`event::return_waiting`]), so that the choice can pause it.
#[cold]
#[inline(never)]
pub(crate) fn return_exiled<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    x: &mut Scratch<L>,
    a: &mut dyn Answers<L>,
) -> Result<(), Full> {
    run_pausing(s, t, x, a, PausedRun::Returning).map(|_| ())
}

/// A state-based loss may require several choices, even after an earlier one
/// has moved a permanent (see CR 616.1), and so may the permanents a check puts into a graveyard
/// ([`crate::sba::moves::may_ask`]), and a permanent that day or night turns over during the check
/// ([`turn::day_night::may_ask`]). Return whether the check took action.
#[cold]
pub(crate) fn replacing_loss<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    x: &mut Scratch<L>,
    a: &mut dyn Answers<L>,
) -> Result<bool, Full> {
    run_pausing(s, t, x, a, PausedRun::ReplacingLoss)
}

/// Applies the legend rule in a run that can stop at a replacement choice for a permanent it puts
/// into a graveyard (see CR 616.1).
#[cold]
#[inline(never)]
pub(crate) fn apply_legend_rule<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    x: &mut Scratch<L>,
    a: &mut dyn Answers<L>,
    kept: Bitboard<L::Slot>,
) -> Result<(), Full> {
    run_pausing(s, t, x, a, PausedRun::LegendRule { kept }).map(|_| ())
}

/// Runs the paused run of the open question again with its record.
pub(crate) fn run_again<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    x: &mut Scratch<L>,
    a: &mut dyn Answers<L>,
) -> Result<(), Full> {
    let which = which_paused(s);
    run_pausing(s, t, x, a, which).map(|_| ())
}

/// Moves the land being played in `slot` onto the battlefield in a run that can stop at each
/// question the move asks, and pauses it at the first ([`Pending::PlayingLand`]). Its
/// controller's answers run it again, as for any paused run.
#[cold]
#[inline(never)]
pub(crate) fn start_land<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    (slot, face, pay_life): (L::Slot, FaceIx, bool),
) -> Result<(), Full> {
    start_pausing(
        s,
        t,
        sink,
        PausedRun::PlayingLand {
            slot,
            face,
            pay_life,
        },
    )
}

/// Applies the legend rule from a caller without [`Scratch`] or [`Answers`] (such as when a
/// player leaves the game), pausing at the first replacement choice
/// ([`Pending::ApplyingLegendRule`]).
#[cold]
#[inline(never)]
pub(crate) fn start_legend_rule<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    kept: Bitboard<L::Slot>,
) -> Result<(), Full> {
    start_pausing(s, t, sink, PausedRun::LegendRule { kept })
}

#[cold]
#[inline(never)]
fn start_pausing<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    which: PausedRun<L::Slot>,
) -> Result<(), Full> {
    let mut before = s.clone();
    let mark = sink.len();
    let progress = run(s, t, sink, (&[], &L::EntryMask::default()), which);
    let (record, random) = sink.asking.take_record();
    match progress {
        Ok(Progress { question: None, .. }) => Ok(()),
        Ok(Progress {
            question: Some(question),
            ..
        }) => {
            sink.truncate(mark);
            resolve::keep_what_was_seen(&mut before, s, chance::replaying(sink));
            s.clone_from(&before);
            let randoms = (random, sink.asking.random_slots());
            s.pause_run(record, randoms, question, which);
            s.keep_secret_answers(sink.asking.secret_answers());
            Ok(())
        }
        Err(full) => {
            s.clone_from(&before);
            Err(full)
        }
    }
}

/// Which run outside a resolution the open question paused.
fn which_paused<L: Layout>(s: &State<L>) -> PausedRun<L::Slot> {
    if let Pending::PlayingLand {
        slot,
        face,
        pay_life,
        ..
    } = *s.pending()
    {
        PausedRun::PlayingLand {
            slot,
            face,
            pay_life,
        }
    } else if let Pending::ApplyingLegendRule { kept, .. } = *s.pending() {
        PausedRun::LegendRule { kept }
    } else if matches!(s.pending(), Pending::TurnStart(_)) {
        PausedRun::TurnStart
    } else if matches!(s.pending(), Pending::ReplacingLoss(_)) {
        PausedRun::ReplacingLoss
    } else if matches!(s.pending(), Pending::Returning(_)) {
        PausedRun::Returning
    } else {
        PausedRun::StepActions
    }
}

/// Runs `which` with the record of its pause, if it was paused, until it ends or stops at a
/// question the record can't answer.
#[inline(never)]
fn run_pausing<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    x: &mut Scratch<L>,
    a: &mut dyn Answers<L>,
    which: PausedRun<L::Slot>,
) -> Result<bool, Full> {
    let (mut record, mut random) = (s.pending().paused())
        .map_or_else(Default::default, |r| (r.record.clone(), r.random.clone()));
    let inline = a.inline();
    // It runs on the state itself, with the scratch copy kept to go back to, as a
    // paused resolution's body does ([`resolve`]): a run that finishes stays as it is, and
    // a run that stops at a question or fails is undone from the copy.
    let (mut spare, mut sink) = x.copy_to_spare(s);
    loop {
        // Events of a run that ends paused are discarded with it.
        let mark = sink.len();
        let progress = run(s, t, sink, (record.as_slice(), &random), which);
        // The record goes on with the random outcomes the run met before its question, so that the
        // next run has the same ones: a die rolled is not rolled again once its player answers.
        (record, random) = sink.asking.take_record();
        let question = match progress {
            Ok(Progress {
                acted,
                question: None,
            }) => return Ok(acted),
            Ok(Progress {
                question: Some(question),
                ..
            }) => question,
            Err(full) => {
                s.clone_from(spare);
                return Err(full);
            }
        };
        sink.truncate(mark);
        if inline {
            // Counted on the copy, as a resolution's answer is.
            let answer = resolve::answer_inline(spare, &mut Game::new(s, t, sink), a, &question);
            (spare, sink) = x.copy_back(s);
            match answer? {
                Some(c) => {
                    crate::resolution::record_choice(&question, c, false, |word| {
                        record.push(word)
                    })?;
                }
                None => return Ok(true),
            }
            continue;
        }
        // The state goes back to the copy with what the run showed, as a paused resolution's does.
        resolve::keep_what_was_seen(spare, s, chance::replaying(sink));
        s.clone_from(spare);
        let randoms = (random, sink.asking.random_slots());
        s.pause_run(record, randoms, question, which);
        s.keep_secret_answers(sink.asking.secret_answers());
        return Ok(true);
    }
}

/// Replays a paused run outside a resolution, such as a step's turn-based actions, into the scratch state up to their question, so
/// a viewer sees the position the question is asked in. Their events go to `seen` with their
/// tags if given.
pub fn replay_to_question<'a, L: Layout>(
    s: &State<L>,
    t: &GameTable,
    x: &'a mut Scratch<L>,
    seen: Option<&mut Vec<Tagged<L>>>,
) -> Result<&'a State<L>, Full> {
    let paused = s.pending().paused().expect("a paused run");
    let which = which_paused(s);
    let (spare, sink) = x.copy_to_spare(s);
    let mark = sink.len();
    let ran = run(
        spare,
        t,
        sink,
        (paused.record.as_slice(), &paused.random),
        which,
    );
    let _ = sink.asking.take_hidden();
    let _ = sink.asking.take_enter_as_copy();
    ran?;
    // The question may be asked before the engine's loop refreshes the layers, and a viewer reads
    // characteristics and rules from this position.
    layers::refresh(spare, t, sink)?;
    match seen {
        Some(seen) => seen.extend(sink.take_from(mark)),
        None => sink.truncate(mark),
    }
    Ok(spare)
}

/// A completed state-based check can find nothing to do when a player cannot lose.
/// A paused check always counts as progress so the engine presents its question.
struct Progress<L: Layout> {
    acted: bool,
    question: Option<Decision<L>>,
}

/// Runs `which` on `s`, a copy, answering from `record`, whose entries that `random` marks are random
/// outcomes of earlier runs. Returns the
/// question they stopped at, if they did ([`crate::asking`]).
///
/// They start from what each player knew as they began, as a paused resolution's runs do
/// ([`State::resume_resolution`]), so each run asks its questions with the same candidates.
fn run<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    (record, random): (&[L::Index], &L::EntryMask),
    which: PausedRun<L::Slot>,
) -> Result<Progress<L>, Full> {
    sink.revealed = s.resume_resolution();
    sink.asking.begin_replaying(record, random, true)?;
    let scopes = sink.save_scopes();
    let mut acted = true;
    let done = match which {
        PausedRun::ReplacingLoss => crate::sba::check(s, t, sink).map(|did| acted = did),
        // A turn begins once a cleanup step has ended, or as the game does.
        PausedRun::TurnStart if s.turn().step() != TurnStep::Cleanup && s.turn().number() != 0 => {
            turn::end_step(s, t, sink)
        }
        PausedRun::TurnStart => turn::replay_turn_replacements(s, t, sink),
        PausedRun::Returning => event::return_waiting(s, t, sink),
        PausedRun::StepActions if s.turn().number() == 0 => {
            crate::game::restart::finish_opening(s, t, sink)
        }
        PausedRun::StepActions => turn::step_actions(s, t, sink),
        PausedRun::PlayingLand {
            slot,
            face,
            pay_life,
        } => casting::land::enter_asking(s, t, sink, slot, (face, pay_life)),
        PausedRun::LegendRule { kept } => crate::sba::apply_legend_rule(s, t, sink, kept),
    };
    let stopped = sink.asking.end();
    sink.revealed = Bitboard::EMPTY;
    match done {
        Err(_) if stopped.is_some() => {
            sink.restore_scopes(scopes);
            // Values and copies chosen for permanents of a batch that stopped before they
            // moved.
            sink.chosen.clear();
            sink.looked = None;
            sink.copies.clear();
            sink.copied_counters.clear();
            sink.exiled_by.clear();
            sink.returned_later.clear();
            sink.exiled_instead_by.clear();
            sink.entered_once.clear();
            sink.exiled.clear();
            sink.chosen_secretly.clear();
            sink.chosen_permanents.clear();
            sink.emblems.clear();
            Ok(Progress {
                acted: true,
                question: stopped,
            })
        }
        done => done.map(|()| Progress {
            acted,
            question: None,
        }),
    }
}
