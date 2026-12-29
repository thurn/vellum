//! "Starting with you, each player votes for [one] or [other]"
//! ([`vellum_card::ChoiceEffect::Vote`]), in secret or not, or for an object ([`vellum_card::ChoiceEffect::VoteForOne`]).
//!
//! Implements: CR 701.38

use vellum_card::{ChoiceEffect, Effect, Filter, Objects, Players, Prompt, Purpose};
use vellum_kernel::UnsignedNumber as _;
use vellum_kernel::decision::{Candidates, Decision, DecisionKind, OPTIONS, Opt};
use vellum_kernel::event::Event;

use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::continuous::layers;
use crate::game::Game;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::{Layout, Queue as _};
use crate::resolution::Resolution;

/// Has each player vote for one of `options` and then carries out `then`, which reads the
/// tallies ([CR 701.38a]): "To vote, each player, starting with a specified player and proceeding
/// in turn order, chooses one of those choices." The controller is the player each vote so far
/// starts with. Every player learns a vote before the next is cast, or all of them together once
/// the last is cast if the players vote `in_secret`, and nobody gets priority until the spell or
/// ability has resolved. The outcome is that of `then`.
///
/// While a secret vote is paused, a state dealt for another player redraws earlier votes
/// ([`vellum_kernel::Capability::SecretVotes`]).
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
    in_secret: bool,
) -> Result<Outcome<L>, Stop> {
    let mut tallies = [0_u8; ChoiceEffect::MOST_VOTE_OPTIONS];
    let mut cast = Vec::new();
    for Vote { voter, again } in votes(run)? {
        let (game, resolution) = run.resolving();
        let words = (0_u8..)
            .take(options.len())
            .map(|place| Opt::Number(L::Count::from(place)));
        let answer = choices::option(
            game,
            resolution,
            voter,
            DecisionKind::Mode,
            words.chain(again.then_some(Opt::Done)),
            Prompt::new(Purpose::Vote),
            Bitboard::EMPTY,
        )?;
        let Opt::Number(place) = answer else {
            continue;
        };
        let place = usize::from(place.to_u8_saturating());
        tallies[place] = tallies[place].saturating_add(1);
        let voted = Event::Voted {
            player: voter,
            option: options[place],
        };
        if in_secret {
            cast.push(voted);
        } else {
            run.game().sink.note(voted);
        }
    }
    for voted in cast {
        run.game().sink.note(voted);
    }
    let outer = std::mem::replace(&mut run.registers.votes, tallies);
    let done = run.carry_out(then);
    run.registers.votes = outer;
    done?;
    Ok(run.registers.outcome)
}

/// One vote that a player casts.
pub(super) struct Vote {
    pub(super) voter: Seat,
    /// Whether it is an additional vote, which the player may decline.
    pub(super) again: bool,
}

/// The votes the players cast, in order: the controller's first, and all of one player's before the
/// next player's ([CR 701.38d]): "If an effect gives a player multiple votes, those votes all
/// happen at the same time the player would otherwise have voted." How many each has is settled
/// before the first. A player who declines one of several additional votes is still asked about the
/// others, so how many answers a paused vote has tells nobody how a secret one went.
///
/// [CR 701.38d]: https://yawgatog.com/resources/magic-rules/#R70138d
pub(super) fn votes<L: Layout>(run: &mut Run<'_, '_, L>) -> Result<Vec<Vote>, Stop> {
    let mut ballots = Vec::new();
    let Some(first) = first_voter(run) else {
        return Ok(ballots);
    };
    let game = run.game();
    layers::refresh(game.state, game.table, game.sink)?;
    let mut voter = first;
    loop {
        let extra = game.state.extra_votes(game.table, voter);
        ballots.extend((0..=extra).map(|n| Vote {
            voter,
            again: n > 0,
        }));
        voter = game.state.next_player(voter);
        if voter == first {
            return Ok(ballots);
        }
    }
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
    for Vote { voter, again } in votes(run)? {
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
            if again {
                vote_or_decline(game, resolution, voter, distinct, prompt)
            } else {
                choices::pick_prepared(game, resolution, voter, distinct, prompt, Bitboard::EMPTY)
                    .map(Some)
            }
        })?;
        let Some(picked) = picked else {
            continue;
        };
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
    }
    let most = tallies.iter().map(|&(_, n)| n).max().unwrap_or(0);
    let winners = (tallies.iter())
        .filter(|&&(_, n)| n == most)
        .map(|&(slot, _)| slot)
        .collect();
    Ok(Outcome::acted_on(run.state(), winners))
}

/// Asks `voter` for an additional vote for one of `candidates`, which are already one of each group
/// of interchangeable ones, or to decline it, `None`.
fn vote_or_decline<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    voter: Seat,
    candidates: Bitboard<L::Slot>,
    prompt: Prompt,
) -> Result<Option<L::Slot>, Stop> {
    let mut options: L::Queue<Opt<L>, OPTIONS> = Default::default();
    options.push(Opt::Done)?;
    Candidates::<L>::extend_options(&mut options, candidates, |out, slot| {
        out.push(Opt::Object(slot))
    })?;
    let d = Decision::options(voter, DecisionKind::ChooseUpTo, options, prompt);
    let answer = resolution.answer(game, &d)?;
    let Some(Opt::Object(slot)) = d.candidates.option(answer) else {
        return Ok(None);
    };
    let split = crate::zones::tokens::stack::split_one(game.state, game.sink, slot)?;
    Ok(Some(split))
}
