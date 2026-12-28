//! "Starting with you, each player votes for [one] or [other]"
//! ([`vellum_card::ChoiceEffect::Vote`]).
//!
//! Implements: CR 701.38

use vellum_card::{ChoiceEffect, Effect, Players, Prompt, Purpose};
use vellum_kernel::event::Event;

use crate::card::Stop;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::Layout;

/// Has each player vote for one of `options` and then carries out `then`, which reads the
/// tallies ([CR 701.38a]): "To vote, each player, starting with a specified player and proceeding
/// in turn order, chooses one of those choices." The controller is the player each vote so far
/// starts with. Every player learns a vote before the next is cast, and nobody gets priority
/// until the spell or ability has resolved. The outcome is that of `then`.
///
/// The tallies last as long as `then` does, and a vote inside another puts the outer ones back. A
/// paused resolution runs again from its start with the same answers, so the votes are the same.
/// Only where a player leaves the game while a question is open are the answers forgotten, and the
/// players who are left vote again.
///
/// [CR 701.38a]: https://yawgatog.com/resources/magic-rules/#R70138a
#[cold]
#[inline(never)]
pub(super) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    options: &'static [&'static str],
    then: &'static Effect,
) -> Result<Outcome<L>, Stop> {
    let Some(mut first) = run.one(Players::You) else {
        return Ok(Outcome::NOTHING);
    };
    // A player who has left the game casts no vote.
    if !run.state().players().contains(first) {
        first = run.state().next_player(first);
    }
    let mut tallies = [0; ChoiceEffect::MOST_VOTE_OPTIONS];
    let mut voter = first;
    loop {
        let (game, resolution) = run.resolving();
        let places = (0..).take(options.len());
        let prompt = Prompt::new(Purpose::Vote);
        let place = usize::from(choices::number_among(
            game, resolution, voter, places, prompt,
        )?);
        tallies[place] += 1;
        run.game().sink.note(Event::Voted {
            player: voter,
            option: options[place],
        });
        voter = run.state().next_player(voter);
        if voter == first {
            break;
        }
    }
    let outer = std::mem::replace(&mut run.registers.votes, tallies);
    let done = run.carry_out(then);
    run.registers.votes = outer;
    done?;
    Ok(run.registers.outcome)
}
