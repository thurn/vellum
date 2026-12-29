//! "Starting with you, each player votes for [one] or [other]"
//! ([`vellum_card::ChoiceEffect::Vote`]), or for an object ([`vellum_card::ChoiceEffect::VoteForOne`]).
//!
//! Implements: CR 701.38

use vellum_card::{ChoiceEffect, Effect, Filter, Objects, Players, Prompt, Purpose, Types, Zone};
use vellum_kernel::decision::{Decision, DecisionKind};
use vellum_kernel::event::Event;

use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::ids::Seat;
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
    let Some(first) = first_voter(run) else {
        return Ok(Outcome::NOTHING);
    };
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

/// The player whose vote is the first: the controller, or the next player in turn order where they
/// have left the game, since a player who has left casts no vote.
fn first_voter<L: Layout>(run: &Run<'_, '_, L>) -> Option<Seat> {
    let first = run.one(Players::You)?;
    if run.state().players().contains(first) {
        Some(first)
    } else {
        Some(run.state().next_player(first))
    }
}

/// Has each player vote for one of the objects `among` names, the controller first and then the
/// others in turn order (see [CR 701.38a] at [`instruction`]). The outcome is each object with the
/// most votes or tied for most votes. Where there is no such object nobody votes.
///
/// Tokens that are otherwise alike are told apart by the votes they have, so that a player may add
/// to the votes of one or vote for its twin.
///
/// [CR 701.38a]: https://yawgatog.com/resources/magic-rules/#R70138a
#[cold]
#[inline(never)]
pub(super) fn for_one<L: Layout>(
    run: &mut Run<'_, '_, L>,
    among: Objects,
) -> Result<Outcome<L>, Stop> {
    let Some(first) = first_voter(run) else {
        return Ok(Outcome::NOTHING);
    };
    let described = if let Objects::All { filter, .. } | Objects::InZoneOf { filter, .. } = among {
        filter
    } else {
        Filter::Any
    };
    let candidates = run.scene().objects(among);
    if candidates.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    let mut tallies: Vec<(L::Slot, u8)> = Vec::new();
    let mut voter = first;
    loop {
        let (game, resolution) = run.resolving();
        let mut unvoted = candidates;
        let mut distinct = Bitboard::EMPTY;
        for tally in 1..=tallies.iter().map(|&(_, n)| n).max().unwrap_or(0) {
            let alike: Bitboard<L::Slot> = (tallies.iter())
                .filter(|&&(_, n)| n == tally)
                .map(|&(slot, _)| slot)
                .collect();
            distinct |= crate::engine::collapse(game.state, candidates & alike);
            unvoted &= !alike;
        }
        distinct |= crate::engine::collapse(game.state, unvoted);
        let prompt = Prompt::new(Purpose::Choose).most(1);
        let picked = resolution.described_by(described, |resolution| {
            choices::pick_prepared(game, resolution, voter, distinct, prompt, Bitboard::EMPTY)
        })?;
        if let Some((_, n)) = tallies.iter_mut().find(|&&mut (slot, _)| slot == picked) {
            *n += 1;
        } else {
            tallies.push((picked, 1));
        }
        // Every player learns the vote before the next is cast.
        if game.state.permanents().slots().contains(picked) {
            game.sink.note(Event::PermanentAffected {
                object: game.state.object_ref(picked),
                controller: game.state.controller(picked),
                source_controller: resolution.entry.controller(),
                impact: None,
            });
        }
        voter = run.state().next_player(voter);
        if voter == first {
            break;
        }
    }
    let most = tallies.iter().map(|&(_, n)| n).max().unwrap_or(0);
    let winners = (tallies.iter())
        .filter(|&&(_, n)| n == most)
        .map(|&(slot, _)| slot)
        .collect();
    Ok(Outcome::acted_on(run.state(), winners))
}

/// Has each player secretly vote for up to one creature on the battlefield, in turn order
/// starting with the ability's controller, and then reveals all votes together (see [CR 701.38a]
/// at [`instruction`]). No event is noted and no token stack is split until every player has
/// voted, so no player sees another's selection before reveal; while voting is paused, a state
/// dealt for another player redraws earlier votes ([`vellum_kernel::Capability::SecretVotes`]).
///
/// The outcome is each creature with the most votes or tied for most votes, or [`Outcome::NOTHING`]
/// when there are no creatures on the battlefield or every player abstains.
///
/// [CR 701.38a]: https://yawgatog.com/resources/magic-rules/#R70138a
#[cold]
#[inline(never)]
pub(super) fn secret_creature<L: Layout>(run: &mut Run<'_, '_, L>) -> Result<Outcome<L>, Stop> {
    let Some(first) = first_voter(run) else {
        return Ok(Outcome::NOTHING);
    };
    let creatures = Filter::Types(Types::CREATURE);
    let candidates = run.scene().objects(Objects::All {
        zone: Zone::Battlefield,
        filter: creatures,
    });
    if candidates.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    let mut chosen: Vec<L::Slot> = Vec::new();
    let mut voter = first;
    loop {
        let (game, resolution) = run.resolving();
        let list = choices::pick_or_end_options(game, candidates)?;
        let prompt = Prompt::new(Purpose::Choose).most(1);
        let d = Decision::options(voter, DecisionKind::ChooseUpTo, list, prompt);
        let answer =
            resolution.described_by(creatures, |resolution| resolution.answer(game, &d))?;
        if let Some(vellum_kernel::decision::Opt::Object(slot)) = d.candidates.option(answer) {
            chosen.push(slot);
        }
        voter = run.state().next_player(voter);
        if voter == first {
            break;
        }
    }
    if chosen.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    let mut tallies: Vec<(L::Slot, u8)> = Vec::new();
    for slot in chosen {
        if let Some((_, n)) = tallies.iter_mut().find(|&&mut (s, _)| s == slot) {
            *n += 1;
        } else {
            tallies.push((slot, 1));
        }
    }
    // Split any voted-for token stack and reveal all votes together.
    let source_controller = run.resolution().entry.controller();
    for (slot, count) in &mut tallies {
        let game = run.game();
        let resolved = crate::zones::tokens::stack::split_one(game.state, game.sink, *slot)?;
        *slot = resolved;
        if game.state.permanents().slots().contains(resolved) {
            let object = game.state.object_ref(resolved);
            let controller = game.state.controller(resolved);
            for _ in 0..*count {
                game.sink.note(Event::PermanentAffected {
                    object,
                    controller,
                    source_controller,
                    impact: None,
                });
            }
        }
    }
    let most = tallies.iter().map(|&(_, n)| n).max().unwrap_or(0);
    let winners = (tallies.iter())
        .filter(|&&(_, n)| n == most)
        .map(|&(slot, _)| slot)
        .collect();
    Ok(Outcome::acted_on(run.state(), winners))
}
