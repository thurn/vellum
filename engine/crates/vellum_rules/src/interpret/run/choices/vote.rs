//! "Starting with you, each player votes for [one] or [other]"
//! ([`vellum_card::ChoiceEffect::Vote`]), in secret or not, for an object
//! ([`vellum_card::ChoiceEffect::VoteForOne`]), or for a card in your graveyard
//! ([`vellum_card::ChoiceEffect::VoteForCards`]).
//!
//! Implements: CR 701.38

use vellum_card::{ChoiceEffect, Effect, Filter, Objects, Players, Prompt, Purpose, Zone};
use vellum_kernel::UnsignedNumber as _;
use vellum_kernel::decision::{Candidates, Decision, DecisionKind, OPTIONS, Opt};
use vellum_kernel::event::Event;
use vellum_kernel::state::VotesBeside;

use crate::PlayerSet;
use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::continuous::layers;
use crate::game::Game;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::{Layout, Queue as _};
use crate::resolution::Resolution;
use crate::stack::trigger::voted;
use crate::state::ObjectRef;
use crate::table::Capability;
use crate::zones::tokens::answered;

/// One choice a player voted for in a ballot (CR 701.38a).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum VoteChoice<L: Layout> {
    /// A named option by its index in the vote's option list.
    Option(u8),
    /// A specific object, identified by its stable [`ObjectRef`] (see CR 400.7).
    Object(ObjectRef<L>),
    /// A player seat.
    Player(Seat),
}

/// One vote cast by a player in a ballot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct VoteRecord<L: Layout> {
    pub(crate) voter: Seat,
    pub(crate) choice: VoteChoice<L>,
}

/// The immutable record of a completed ballot (CR 701.38a–d): every vote cast by every voter,
/// and the object options tied for the highest positive total, once each, by stable identity.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Ballot<L: Layout> {
    pub(crate) votes: Vec<VoteRecord<L>>,
    pub(crate) leaders: Vec<ObjectRef<L>>,
}

impl<L: Layout> Ballot<L> {
    /// Builds an immutable ballot from all recorded votes and computes the object leaders:
    /// every [`VoteChoice::Object`] tied for the highest positive total, once each.
    pub(crate) fn from_votes(votes: Vec<VoteRecord<L>>) -> Self {
        let mut tallies: Vec<(ObjectRef<L>, u16)> = Vec::new();
        for record in &votes {
            if let VoteChoice::Object(object) = record.choice {
                if let Some((_, count)) = tallies.iter_mut().find(|&&mut (o, _)| o == object) {
                    *count += 1;
                } else {
                    tallies.push((object, 1));
                }
            }
        }
        let most = tallies.iter().map(|&(_, n)| n).max().unwrap_or(0);
        let leaders = if most > 0 {
            tallies
                .into_iter()
                .filter(|&(_, n)| n == most)
                .map(|(object, _)| object)
                .collect()
        } else {
            Vec::new()
        };
        Self { votes, leaders }
    }

    /// For each of `players`, whose votes agreed with theirs and whose did not. A player with
    /// several votes ([CR 701.38d]) may be in both groups of another.
    ///
    /// [CR 701.38d]: https://yawgatog.com/resources/magic-rules/#R70138d
    fn compared(&self, players: PlayerSet) -> Vec<VotesBeside> {
        (players.in_seat_order())
            .map(|player| {
                let mut beside = VotesBeside {
                    player,
                    alike: PlayerSet::NOBODY,
                    apart: PlayerSet::NOBODY,
                };
                for vote in self.votes.iter().filter(|vote| vote.voter != player) {
                    let shared = (self.votes.iter())
                        .any(|own| own.voter == player && own.choice == vote.choice);
                    if shared {
                        beside.alike.insert(vote.voter);
                    } else {
                        beside.apart.insert(vote.voter);
                    }
                }
                beside
            })
            .collect()
    }
}

/// Common completion hook called once a ballot finishes collecting (and, for secret votes,
/// revealing) all votes ([CR 701.38c]–[CR 701.38d]), before anything reads the result: has the
/// abilities that say "whenever players finish voting" trigger. A ballot
/// in which every player voted for nothing, as "up to one creature" lets them, is finished too. A
/// vote that must name an object is not held where there is no such object.
///
/// [CR 701.38c]: https://yawgatog.com/resources/magic-rules/#R70138c
/// [CR 701.38d]: https://yawgatog.com/resources/magic-rules/#R70138d
pub(crate) fn finish_ballot<L: Layout>(
    run: &mut Run<'_, '_, L>,
    ballot: &Ballot<L>,
) -> Result<(), Stop> {
    let game = run.game();
    if game.table.can(Capability::WatchesVotes) {
        let beside = ballot.compared(game.state.players());
        voted::finished(game.state, game.table, &beside)?;
    }
    Ok(())
}

/// Has each player vote for one of `options` and then carries out `then`, which reads the
/// tallies ([CR 701.38a]): "To vote, each player, starting with a specified player and proceeding
/// in turn order, chooses one of those choices." The controller is the player each vote so far
/// starts with. Another player may choose how each player votes
/// ([`vellum_card::Governed::ChooseVotes`]), and is asked in the voter's place. Every player learns a vote before the next is cast, or all of them together once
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
    let mut recorded = Vec::new();
    let ballots = if in_secret {
        secret_votes(run)?
    } else {
        votes(run)?
    };
    for one in ballots {
        let caster = one.voter;
        let Some((asked, again)) = one.asks(run)? else {
            continue;
        };
        let (game, resolution) = run.resolving();
        let words = (0_u8..)
            .take(options.len())
            .map(|place| Opt::Number(L::Count::from(place)));
        let answer = choices::option(
            game,
            resolution,
            asked,
            DecisionKind::Mode,
            words.chain(again.then_some(Opt::Done)),
            one.prompt(Purpose::Vote),
            Bitboard::EMPTY,
        )?;
        let Opt::Number(place) = answer else {
            continue;
        };
        let choice = place.to_u8_saturating();
        let place = usize::from(choice);
        tallies[place] = tallies[place].saturating_add(1);
        recorded.push(VoteRecord {
            voter: caster,
            choice: VoteChoice::Option(choice),
        });
        let voted = Event::Voted {
            player: caster,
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
    let ballot = Ballot::from_votes(recorded);
    finish_ballot(run, &ballot)?;
    let outer = std::mem::replace(&mut run.registers.votes, tallies);
    let outer_ballot = run.registers.ballot.replace(Box::new(ballot));
    let done = run.carry_out(then);
    run.registers.ballot = outer_ballot;
    run.registers.votes = outer;
    done?;
    Ok(run.registers.outcome)
}

/// "For each [option] vote, [then]" ([`ChoiceEffect::ForEachVote`]), as [`instruction`] carries out
/// what follows its vote: `then` once for each vote for the option at `option`, with its voter as
/// "that player", in turn order of the voters from the active player (see CR 101.4). One player's
/// several votes for the option are each a vote ([CR 701.38d]). The outcome is that of all of them
/// together, so an object that `then` acted on twice is in it once.
///
/// [CR 701.38d]: https://yawgatog.com/resources/magic-rules/#R70138d
#[cold]
#[inline(never)]
pub(super) fn for_each<L: Layout>(
    run: &mut Run<'_, '_, L>,
    option: u8,
    then: &'static Effect,
) -> Result<Outcome<L>, Stop> {
    let ballot = run.registers.ballot.as_deref();
    let mut voters: Vec<Seat> = Vec::new();
    for player in run.in_turn_order(Players::EachPlayer) {
        let cast = (ballot.into_iter().flat_map(|ballot| &ballot.votes))
            .filter(|vote| vote.voter == player && vote.choice == VoteChoice::Option(option));
        voters.extend(cast.map(|vote| vote.voter));
    }
    let mut together = Outcome::NOTHING;
    let outer = run.registers.that_player;
    let done: Result<(), Stop> = voters.into_iter().try_for_each(|voter| {
        run.registers.that_player = Some(voter);
        run.registers.outcome = Outcome::NOTHING;
        run.carry_out(then)?;
        together = together.with(run.registers.outcome)?;
        run.registers.chosen_for_votes = together.objects;
        Ok(())
    });
    run.registers.chosen_for_votes = Bitboard::EMPTY;
    run.registers.that_player = outer;
    done?;
    Ok(together)
}

/// Finishes `ballot` ([`finish_ballot`]) and then carries out `then`, whose instructions and those
/// within them read it. The outcome is that of `then`.
pub(super) fn carry_out_after<L: Layout>(
    run: &mut Run<'_, '_, L>,
    ballot: Ballot<L>,
    then: &'static Effect,
) -> Result<Outcome<L>, Stop> {
    finish_ballot(run, &ballot)?;
    carry_out_with(run, Some(ballot), then)
}

/// Carries out `then` with `ballot`, or with none where nobody could vote. A vote inside another
/// puts the outer ballot back.
pub(super) fn carry_out_with<L: Layout>(
    run: &mut Run<'_, '_, L>,
    ballot: Option<Ballot<L>>,
    then: &'static Effect,
) -> Result<Outcome<L>, Stop> {
    let outer = std::mem::replace(&mut run.registers.ballot, ballot.map(Box::new));
    let done = run.carry_out(then);
    run.registers.ballot = outer;
    done?;
    Ok(run.registers.outcome)
}

/// One vote that a player casts.
pub(super) struct Vote {
    pub(super) voter: Seat,
    /// Whether it is an additional vote that the player may decline.
    again: bool,
    /// The other player who chooses its result, if one does
    /// ([`vellum_card::Governed::ChooseVotes`]).
    pub(super) chooser: Option<Seat>,
}

impl Vote {
    /// Who is asked for its result, and whether they may decline it. Where another player chooses it,
    /// the voter first says whether they take an additional vote, and nobody is asked for one they
    /// don't take: "that player decides whether they are taking the additional vote. If there is an
    /// additional vote, you again choose the result."
    pub(super) fn asks<L: Layout>(
        &self,
        run: &mut Run<'_, '_, L>,
    ) -> Result<Option<(Seat, bool)>, Stop> {
        let Some(chooser) = self.chooser else {
            return Ok(Some((self.voter, self.again)));
        };
        if self.again && !takes_another(run, self.voter)? {
            return Ok(None);
        }
        Ok(Some((chooser, false)))
    }

    /// The prompt that asks for its result, which says whose vote it is where another player chooses
    /// it.
    pub(super) fn prompt(&self, purpose: Purpose) -> Prompt {
        let prompt = Prompt::new(purpose);
        match self.chooser {
            Some(_) => prompt.vote_of(self.voter.get()),
            None if matches!(purpose, Purpose::Choose) => prompt.most(1),
            None => prompt,
        }
    }
}

/// Asks `voter` whether they vote an additional time, for another player to choose the result.
fn takes_another<L: Layout>(run: &mut Run<'_, '_, L>, voter: Seat) -> Result<bool, Stop> {
    let (game, resolution) = run.resolving();
    let prompt = Prompt::new(Purpose::MayVoteAgain);
    choices::yes_no(game, resolution, voter, prompt, Bitboard::EMPTY)
}

/// The [`votes`] of a secret ballot. Where one player chooses every vote, each player first says
/// whether they take their additional votes, in the order they would vote. That is no secret, and no
/// vote is cast before all have said so, so a state dealt for another player finds the votes at the
/// places after those answers ([`vellum_kernel::Capability::SecretVotes`]).
pub(super) fn secret_votes<L: Layout>(run: &mut Run<'_, '_, L>) -> Result<Vec<Vote>, Stop> {
    let all = votes(run)?;
    let game = run.game();
    if game.state.chooser_of_votes(game.table).is_none() {
        return Ok(all);
    }
    let mut cast = Vec::with_capacity(all.len());
    for mut vote in all {
        if !vote.again || takes_another(run, vote.voter)? {
            vote.again = false;
            cast.push(vote);
        }
    }
    Ok(cast)
}

/// The votes the players cast, in order: the controller's first, and all of one player's before the
/// next player's ([CR 701.38d]): "If an effect gives a player multiple votes, those votes all
/// happen at the same time the player would otherwise have voted." How many each has is settled
/// before the first. Those a player must cast come directly after their first, and those they may
/// decline after that. A player who declines one of several additional votes is still asked about the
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
    let chooser = game.state.chooser_of_votes(game.table);
    let mut voter = first;
    loop {
        let (must, may) = game.state.extra_votes(game.table, voter);
        ballots.extend((0..=must + may).map(|n| Vote {
            voter,
            again: n > must,
            chooser: chooser.filter(|&chooser| chooser != voter),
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

/// Collapses indistinguishable candidates within each vote-tally bucket so that identical tokens or
/// copies with different vote counts remain distinct choices.
fn distinct_by_tally<L: Layout>(
    state: &crate::state::State<L>,
    candidates: Bitboard<L::Slot>,
    tallies: &[(L::Slot, u8)],
) -> Bitboard<L::Slot> {
    let mut unvoted = candidates;
    let mut distinct = Bitboard::EMPTY;
    for tally in 1..=tallies.iter().map(|&(_, n)| n).max().unwrap_or(0) {
        let alike: Bitboard<L::Slot> = (tallies.iter())
            .filter(|&&(_, n)| n == tally)
            .map(|&(slot, _)| slot)
            .collect();
        distinct |= crate::engine::collapse(state, candidates & alike);
        unvoted &= !alike;
    }
    distinct | crate::engine::collapse(state, unvoted)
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
    let mut recorded: Vec<VoteRecord<L>> = Vec::new();
    for one in votes(run)? {
        let voter = one.voter;
        let Some((asked, again)) = one.asks(run)? else {
            continue;
        };
        let (game, resolution) = run.resolving();
        let distinct = distinct_by_tally(game.state, candidates, &tallies);
        let prompt = one.prompt(Purpose::Choose);
        let picked = resolution.described_by(described, |resolution| {
            if again {
                vote_or_decline(game, resolution, asked, distinct, prompt)
            } else {
                choices::pick_prepared(game, resolution, asked, distinct, prompt, Bitboard::EMPTY)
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
        recorded.push(VoteRecord {
            voter,
            choice: VoteChoice::Object(game.state.object_ref(picked)),
        });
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
    let ballot = Ballot::from_votes(recorded);
    finish_ballot(run, &ballot)?;
    let winners = ballot.leaders.iter().map(|object| object.slot).collect();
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
    Ok(answered::object(game.state, game.sink, &d, answer)?)
}

/// Has each player vote publicly for a matching card in the ability's controller's graveyard,
/// starting with the controller and proceeding in turn order ([CR 701.38a]), then executes `then`
/// with the immutable ballot stored through nested effects (see CR 608.2c, see CR 400.7).
///
/// Where no matching card is in the controller's graveyard, nobody votes and `then` runs with an
/// empty ballot (`Objects::VoteLeaders` is empty).
///
/// [CR 701.38a]: https://yawgatog.com/resources/magic-rules/#R70138a
#[cold]
#[inline(never)]
pub(super) fn for_cards<L: Layout>(
    run: &mut Run<'_, '_, L>,
    among: Filter,
    then: &'static Effect,
) -> Result<Outcome<L>, Stop> {
    let candidates = run.scene().objects(Objects::InZoneOf {
        players: &Players::You,
        zone: Zone::Graveyard,
        filter: among,
    });
    if candidates.is_empty() {
        run.registers.outcome = Outcome::NOTHING;
        return carry_out_with(run, None, then);
    }
    let mut tallies: Vec<(L::Slot, u8)> = Vec::new();
    let mut recorded: Vec<VoteRecord<L>> = Vec::new();
    for one in votes(run)? {
        let voter = one.voter;
        let Some((asked, again)) = one.asks(run)? else {
            continue;
        };
        let (game, resolution) = run.resolving();
        let distinct = distinct_by_tally(game.state, candidates, &tallies);
        let prompt = one.prompt(Purpose::Choose);
        let picked = resolution.described_by(among, |resolution| {
            if again {
                vote_or_decline(game, resolution, asked, distinct, prompt)
            } else {
                choices::pick_prepared(game, resolution, asked, distinct, prompt, Bitboard::EMPTY)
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
        recorded.push(VoteRecord {
            voter,
            choice: VoteChoice::Object(game.state.object_ref(picked)),
        });
        // The card is public. Each player learns this vote before the next player answers.
        if game.sink.records() {
            game.sink.note(Event::Voted {
                player: voter,
                option: game.state.name(game.table, picked),
            });
        }
    }
    carry_out_after(run, Ballot::from_votes(recorded), then)
}
