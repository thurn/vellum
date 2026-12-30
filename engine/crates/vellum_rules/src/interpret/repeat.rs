//! A process carried out again and again ([`Effect::Repeat`]): "You may repeat this process
//! any number of times", or "If [condition], repeat this process".
//!
//! Nothing is kept between passes but what the game keeps. A pass's question pauses the
//! resolution like any other, and the run after replays every pass before it with the
//! answers on the record (see CR 608.2c, in the parent module), so each answer takes one
//! entry of the record and a record that runs out of room stops the game in `Small` for it
//! to go on in `Large`. A seat that answers inline, as a rollout's, is asked as each pass
//! ends and runs each pass once.
//!
//! Implements: none. It repeats instructions that other modules carry out.

use vellum_card::{
    ChoiceEffect, Condition, Effect, Objects, Players, Prompt, Purpose, Stop as Until,
};

use vellum_kernel::reference::Hand;

use crate::bitboard::Bitboard;
use crate::card::Flow;
use crate::interpret::Outcome;
use crate::interpret::choices;
use crate::interpret::run::{Run, exile_times};
use crate::layout::Layout;
use crate::state::State;

/// The question asked before each further pass of a [`Until::PlayerChooses`] repeat.
const REPEAT: Prompt = Prompt::new(Purpose::Repeat);

/// The passes of a repeat that no player can stop before one is asked whether it changed
/// anything. A real process ends long before this unless it takes one thing from the game with
/// each pass, and one that only waits for a random result has had this many tries.
const ENDLESS: u64 = 1 << 10;

/// Notices a repeat that no player can stop and that no longer changes anything, by comparing
/// the game after two passes in a row each time their number doubles past [`ENDLESS`]. Until
/// then a pass costs one count.
#[derive(Default)]
struct Endless {
    passes: u64,
    /// The game after the pass before this one, if that is when it was kept.
    kept: Option<u64>,
}

impl Endless {
    /// Counts a pass and says whether it left the game as the one before did. Such a process has
    /// no end, and the game is a draw (see
    /// [CR 104.4b](https://yawgatog.com/resources/magic-rules/#R1044b)): "If a game that's not
    /// using the limited range of influence option (including a two-player game) somehow enters
    /// a "loop" of mandatory actions, repeating a sequence of events with no way to stop, the
    /// game is a draw."
    fn after_pass<L: Layout>(&mut self, state: &State<L>) -> bool {
        self.passes += 1;
        if let Some(kept) = self.kept.take() {
            return kept == without_chance(state);
        }
        if self.passes >= ENDLESS && self.passes.is_power_of_two() {
            self.kept = Some(without_chance(state));
        }
        false
    }
}

/// A hash of the game but for its random streams, which a random choice moves on even when
/// nothing comes of it.
#[cold]
#[inline(never)]
fn without_chance<L: Layout>(state: &State<L>) -> u64 {
    let mut state = state.clone();
    state.reseed(0);
    state.canonical_hash()
}

/// [`Effect::Repeat`]: `body` once, then again until `stop` ends it. Before each further pass
/// the player is asked, or the condition is read with what the pass before did, or it matters whether
/// that pass's "unless" cost was paid. A repeat
/// with an action carries it out and attempts the next pass. Other repeats stop when the
/// first instruction would do nothing ([`starts_with_nothing`]). A player brought to 0 life
/// by a pass loses as a state-based action after resolution. A repeat nobody can stop, whose
/// passes have come to change nothing, draws the game ([`Endless`]). The outcome is the last pass's.
#[cold]
#[inline(never)]
pub(crate) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Players,
    body: &'static Effect,
    stop: Until,
) -> Flow {
    if let Until::Times(times) = stop {
        return times_over(run, body, *times);
    }
    run.registers.paid_instead = false;
    run.carry_out(body)?;
    let mut endless = Endless::default();
    loop {
        // The mark is cleared for the next pass, whose own cost must be paid again.
        let paid = std::mem::take(&mut run.registers.paid_instead);
        if let Until::UnlessPaid = stop
            && !paid
        {
            return Ok(());
        }
        if let Some(condition) = stop.condition()
            && !run.scene().try_holds(condition)?
        {
            return Ok(());
        }
        if let Some(action) = stop.action() {
            // See CR 609.3: "If an effect attempts to do something impossible, it does only
            // as much as possible." An impossible action does not stop the next pass.
            run.carry_out(action)?;
        } else if starts_with_nothing(run, body) {
            return Ok(());
        }
        if let Until::PlayerChooses = stop {
            let Some(player) = run.one(player) else {
                return Ok(());
            };
            let (game, resolution) = run.resolving();
            if !choices::yes_no(game, resolution, player, REPEAT, Bitboard::EMPTY)? {
                return Ok(());
            }
        } else if endless.after_pass(run.state()) {
            let game = run.game();
            crate::sba::reveal_face_down(game.state, game.sink);
            game.state.end_game(crate::decision::Outcome::Draw);
            return Ok(());
        }
        run.carry_out(body)?;
    }
}

/// `body` as many times as `times` says, read once before the first pass, and nothing when it
/// is 0. The outcome is every pass's together, so "each of those creatures" of "manifest dread
/// X times" names all that were manifested. Each pass follows what the one before did, as
/// several cards manifested by one instruction do (see CR 701.40e).
fn times_over<L: Layout>(
    run: &mut Run<'_, '_, L>,
    body: &'static Effect,
    times: vellum_card::Amount,
) -> Flow {
    let times = run.scene().count_amount(times)?;
    // Its passes are carried out by the instruction itself, which knows when all that a player has
    // must go.
    if let Effect::Choice(ChoiceEffect::ExileOneOfOwn { player, zones }) = *body {
        let outcome = exile_times(run, player, zones, times)?;
        run.set_outcome(outcome);
        return Ok(());
    }
    let mut outcome = Outcome::NOTHING;
    for _ in 0..times {
        if chooses_from_nothing(run, body) {
            break;
        }
        run.carry_out(body)?;
        outcome = outcome.with(run.outcome())?;
    }
    run.set_outcome(outcome);
    Ok(())
}

/// Whether `body` begins by choosing among objects of which there are none now, and does nothing
/// but act on what was chosen. Such a pass does nothing and so does every pass after it, so
/// "exile any number of creatures you control, then return them", repeated X times, ends once
/// no creature is left, however large X is.
fn chooses_from_nothing<L: Layout>(run: &Run<'_, '_, L>, body: &'static Effect) -> bool {
    let Effect::Sequence(
        [
            first @ (Effect::Choose { .. } | Effect::ChooseCards { .. }),
            rest @ ..,
        ],
    ) = body
    else {
        return false;
    };
    let on_the_chosen = |effect: &Effect| {
        effect
            .operands()
            .objects
            .is_some_and(|objects| *objects == Objects::Those)
    };
    rest.iter().all(on_the_chosen) && starts_with_nothing(run, first)
}

/// Whether the first instruction of `effect` names objects to act on and none are there now,
/// as a reveal of the top card of an empty library: then a pass can't begin
/// (see [CR 609.3](https://yawgatog.com/resources/magic-rules/#R6093)): "If an effect attempts to
/// do something impossible, it does only as much as possible." An instruction that names no
/// objects, as a draw, is always begun. A discard at random from an empty hand does nothing, and
/// so does the whole pass when everything after it is done only "if you do".
fn starts_with_nothing<L: Layout>(run: &Run<'_, '_, L>, effect: &'static Effect) -> bool {
    if let Effect::Sequence([Effect::DiscardAtRandom { player, .. }, rest @ ..]) = effect {
        let only_if_done = |effect: &Effect| {
            matches!(
                effect,
                Effect::If {
                    condition: Condition::Did,
                    otherwise: None,
                    ..
                }
            )
        };
        return rest.iter().all(only_if_done)
            && run
                .scene()
                .players(*player)
                .in_seat_order()
                .all(|player| run.state().cards_in(player, Hand).slots().count() == 0);
    }
    if let Effect::Sequence([first, ..]) = effect {
        return starts_with_nothing(run, first);
    }
    if let Effect::Mill { player, .. } = *effect {
        return run
            .scene()
            .players(player)
            .in_seat_order()
            .all(|player| run.state().library(player).is_empty());
    }
    effect
        .operands()
        .objects
        .is_some_and(|objects| run.scene().objects(*objects).is_empty())
}
