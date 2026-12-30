//! Votes and choices that players make in secret and that are then revealed together
//! ([`vellum_card::ChoiceEffect::asks_in_secret`]).
//!
//! Implements: none. Other modules own voting (see CR 701.38) and turn order (see CR 101.4).

use vellum_card::{ChosenKind, Effect, Filter, Objects, Players, Prompt, Purpose, Types, Zone};
use vellum_kernel::chosen::ChosenValue;
use vellum_kernel::decision::{Candidates, Decision, DecisionKind, OPTIONS, Opt};
use vellum_kernel::event::Event;

use super::vote;
use crate::PlayerSet;
use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::game::Game;
use crate::ids::Seat;
use crate::interpret::catalog::{player_decision_among, player_value};
use crate::interpret::{Outcome, Run, choices};
use crate::layout::{Layout, Queue as _};
use crate::resolution::Resolution;
use crate::zones::tokens;

/// Has each player secretly vote for a player other than themselves, in turn order starting with
/// the ability's controller, and then reveals all votes together (see [CR 701.38a] at
/// [`vote::instruction`]). Then `opponent` is done once for each vote an opponent received, with
/// that opponent as "that player", and `you` once for each vote the controller received.
///
/// No event is noted until every player has voted. A vote with one player to vote for, as in a
/// two-player game, is cast without asking. An additional vote may be declined, so it is always
/// asked about. The outcome is that of the last instruction done.
///
/// [CR 701.38a]: https://yawgatog.com/resources/magic-rules/#R70138a
#[cold]
#[inline(never)]
pub(super) fn player_vote<L: Layout>(
    run: &mut Run<'_, '_, L>,
    opponent: &'static Effect,
    you: &'static Effect,
) -> Result<Outcome<L>, Stop> {
    let ballot = votes_for_players(run, false)?;
    vote::finish_ballot(run, &ballot)?;
    let received = |player: Seat| {
        let voted = vote::VoteChoice::Player(player);
        (ballot.votes.iter())
            .filter(|vote| vote.choice == voted)
            .count()
    };
    let opponents: Vec<(Seat, usize)> = (run.in_turn_order(Players::EachOpponent))
        .map(|player| (player, received(player)))
        .collect();
    let own = received(run.you());
    let outer_ballot = run.registers.ballot.replace(Box::new(ballot));
    run.registers.outcome = Outcome::NOTHING;
    let outer = run.registers.that_player;
    let done: Result<(), Stop> = (|| {
        for (player, votes) in opponents {
            for _ in 0..votes {
                run.registers.that_player = Some(player);
                run.carry_out(opponent)?;
            }
        }
        run.registers.that_player = outer;
        for _ in 0..own {
            run.carry_out(you)?;
        }
        Ok(())
    })();
    run.registers.that_player = outer;
    run.registers.ballot = outer_ballot;
    done?;
    Ok(run.registers.outcome)
}

/// Has each player secretly vote for any player, themselves included, reveals all votes together and
/// carries out `then`, which reads them ([`vellum_card::Amount::VotesReceived`],
/// [`vellum_card::NumberRank::NoVotes`]). They vote as in [`player_vote`]. The outcome is that of
/// `then`.
#[cold]
#[inline(never)]
pub(super) fn vote_for_players<L: Layout>(
    run: &mut Run<'_, '_, L>,
    then: &'static Effect,
) -> Result<Outcome<L>, Stop> {
    let ballot = votes_for_players(run, true)?;
    vote::carry_out_after(run, ballot, then)
}

/// Collects the secret votes of [`player_vote`] and [`vote_for_players`] and then reveals them
/// together. A player may vote for themselves only where `own` says so.
fn votes_for_players<L: Layout>(
    run: &mut Run<'_, '_, L>,
    own: bool,
) -> Result<vote::Ballot<L>, Stop> {
    let everyone = run.state().players();
    let ballots = vote::secret_votes(run)?;
    let mut cast: Vec<(Seat, Seat)> = Vec::with_capacity(ballots.len());
    for one in ballots {
        let voter = one.voter;
        let others = if own {
            everyone
        } else {
            everyone.without(voter)
        };
        let among = (ChosenKind::Player, others);
        let Some((asked, again)) = one.asks(run)? else {
            continue;
        };
        let (game, resolution) = run.resolving();
        let chosen = if again {
            player_or_decline(game, resolution, asked, among)?
        } else if asked != voter {
            player_for(
                game,
                resolution,
                asked,
                among,
                one.prompt(Purpose::ChoosePlayer),
            )?
        } else {
            choices::player(game, resolution, voter, among, Bitboard::EMPTY)?
        };
        if let Some(ChosenValue::Player(voted_for)) = chosen {
            cast.push((voter, voted_for));
        }
    }
    for &(player, voted_for) in &cast {
        let value = ChosenValue::Player(voted_for);
        run.game().sink.note(Event::ValueChosen { player, value });
    }
    Ok(vote::Ballot::from_votes(
        cast.iter()
            .map(|&(voter, voted_for)| vote::VoteRecord {
                voter,
                choice: vote::VoteChoice::Player(voted_for),
            })
            .collect(),
    ))
}

/// Asks `voter` for an additional vote for one of the players `among` names, or to decline it,
/// `None`.
fn player_or_decline<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    voter: Seat,
    (kind, among): (ChosenKind, PlayerSet),
) -> Result<Option<ChosenValue<L>>, Stop> {
    let players = ChosenValue::<L>::players(game.state, voter, kind)
        .filter(|&seat| among.contains(seat))
        .map(Opt::Player);
    let options: Vec<Opt<L>> = std::iter::once(Opt::Done).chain(players).collect();
    let prompt = Prompt::new(Purpose::ChoosePlayer);
    let kind = DecisionKind::ChooseUpTo;
    let answer = choices::option(
        game,
        resolution,
        voter,
        kind,
        options,
        prompt,
        Bitboard::EMPTY,
    )?;
    Ok(if let Opt::Player(seat) = answer {
        Some(ChosenValue::Player(seat))
    } else {
        None
    })
}

/// Asks `chooser` for the vote of another player, for one of the players `among` names.
fn player_for<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    chooser: Seat,
    among: (ChosenKind, PlayerSet),
    prompt: Prompt,
) -> Result<Option<ChosenValue<L>>, Stop> {
    let asked = player_decision_among(game.state, chooser, among, Bitboard::EMPTY)?;
    let Some(mut d) = asked else {
        return Ok(None);
    };
    d.prompt = prompt;
    let answer = resolution.answer(game, &d)?;
    Ok(Some(player_value(d.candidates.option(answer))))
}

/// Has each opponent secretly choose one of the two words `options`, in turn order from the active
/// player (see CR 101.4), and then reveals all choices together. Where every opponent chose the same
/// word, that word's instruction of `unanimous` is done. Otherwise `mixed_first` is, which reads the
/// opponents who chose the first word as [`vellum_card::NumberRank::ChoseFirst`].
///
/// No event is noted until every opponent has chosen. The outcome is that of the instruction done.
#[cold]
#[inline(never)]
pub(super) fn binary<L: Layout>(
    run: &mut Run<'_, '_, L>,
    options: [&'static str; 2],
    unanimous: [&'static Effect; 2],
    mixed_first: &'static Effect,
) -> Result<Outcome<L>, Stop> {
    let opponents: Vec<Seat> = run.in_turn_order(Players::EachOpponent).collect();
    let mut chosen: Vec<(Seat, usize)> = Vec::with_capacity(opponents.len());
    for player in opponents {
        let (game, resolution) = run.resolving();
        let prompt = Prompt::new(Purpose::OneOf);
        let place = choices::number_among(game, resolution, player, 0..2, prompt)?;
        chosen.push((player, usize::from(place)));
    }
    let Some(&(_, same)) = chosen.first() else {
        return Ok(Outcome::NOTHING);
    };
    let mut chose_first = PlayerSet::NOBODY;
    for &(player, place) in &chosen {
        if place == 0 {
            chose_first.insert(player);
        }
        run.game().sink.note(Event::Voted {
            player,
            option: options[place],
        });
    }
    run.registers.chose_first = chose_first;
    run.carry_out(if chosen.iter().all(|&(_, place)| place == same) {
        unanimous[same]
    } else {
        mixed_first
    })?;
    Ok(run.registers.outcome)
}

/// Has each of `players` secretly choose a number from 1 through `max`, in turn order from the
/// active player (see CR 101.4), and then reveals all numbers together.
///
/// No event is noted until every one of them has chosen. The outcome is one if two or more
/// players chose and their numbers are all the same, and nothing otherwise.
#[cold]
#[inline(never)]
pub(super) fn numbers<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    max: u8,
) -> Result<Outcome<L>, Stop> {
    let choosers: Vec<Seat> = run.in_turn_order(players).collect();
    let mut chosen: Vec<(Seat, u8)> = Vec::with_capacity(choosers.len());
    for player in choosers {
        let (game, resolution) = run.resolving();
        let prompt = Prompt::new(Purpose::OneOf);
        let number = choices::number_among(game, resolution, player, 1..=max, prompt)?;
        chosen.push((player, number));
    }
    for &(player, number) in &chosen {
        let value = ChosenValue::Number(number);
        run.game().sink.note(Event::ValueChosen { player, value });
    }
    let matched = chosen.len() > 1 && chosen.iter().all(|&(_, number)| number == chosen[0].1);
    Ok(Outcome::of(Bitboard::EMPTY, u32::from(matched))?)
}

/// Ends a vote for up to one creature in which every player voted for none. The players have still
/// finished voting, so the abilities that wait for that trigger on a ballot with no votes in it.
fn nobody_named<L: Layout>(run: &mut Run<'_, '_, L>) -> Result<Outcome<L>, Stop> {
    vote::finish_ballot(run, &vote::Ballot::from_votes(Vec::new()))?;
    Ok(Outcome::NOTHING)
}

/// Has each of `choosers` secretly choose one of the permanents `among` names, in turn order from the
/// active player, and then reveals all choices together (see [CR 608.2d]): "the player announces these
/// while applying the effect."
///
/// Every chooser is offered the same permanents and must choose one, so one is not asked where there
/// is only one. A stack of identical tokens is offered as one token for each chooser and the rest of
/// the stack, so that they may choose different tokens of it. It is split before anyone chooses, and
/// no event is noted until all have, so no player learns another's choice before the reveal. While one is asked, a state dealt for another
/// player redraws the choices already made ([`vellum_kernel::Capability::SecretVotes`]).
///
/// The outcome is the permanents chosen, each once however many chose it. With no permanent to choose nobody is asked and
/// nothing is done.
///
/// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
#[cold]
#[inline(never)]
pub(super) fn selections<L: Layout>(
    run: &mut Run<'_, '_, L>,
    choosers: Players,
    among: Objects,
) -> Result<Outcome<L>, Stop> {
    let mut candidates = run.scene().objects(among);
    if candidates.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    let named = if let Objects::All { filter, .. } | Objects::InZoneOf { filter, .. } = among {
        filter
    } else {
        Filter::Any
    };
    let choosers: Vec<Seat> = run.in_turn_order(choosers).collect();
    candidates = told_apart(run, candidates, choosers.len())?;
    let mut chosen: Vec<L::Slot> = Vec::with_capacity(choosers.len());
    for player in choosers {
        let (game, resolution) = run.resolving();
        let prompt = Prompt::new(Purpose::Choose).most(1);
        let d = Decision::objects(player, DecisionKind::ChooseObject, candidates, prompt);
        let answer = resolution.described_by(named, |resolution| resolution.answer(game, &d))?;
        chosen.extend(d.candidates.object(answer));
    }
    let revealed = reveal_permanents(run, chosen)?.into_iter().collect();
    Ok(Outcome::acted_on(run.state(), revealed))
}

/// Has each player secretly choose a creature they control and a creature they don't control, in
/// turn order from the active player (see [CR 101.4]), and then reveals all choices together (see
/// [CR 608.2d]): "the player announces these while applying the effect."
///
/// A player makes both choices before the next player is asked. One with no creature of a kind to
/// choose chooses none of it, and one with a single creature of a kind is not asked. Tokens, the
/// reveal and what a state dealt for another player shows are as [`selections`] says.
///
/// The outcome is the creatures chosen, each once however many players chose it.
///
/// [CR 101.4]: https://yawgatog.com/resources/magic-rules/#R1014
/// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
#[cold]
#[inline(never)]
pub(super) fn creature_pair<L: Layout>(run: &mut Run<'_, '_, L>) -> Result<Outcome<L>, Stop> {
    let creature = Filter::Types(Types::CREATURE);
    let creatures = run.scene().objects(Objects::All {
        zone: Zone::Battlefield,
        filter: creature,
    });
    if creatures.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    let choosers: Vec<Seat> = run.in_turn_order(Players::EachPlayer).collect();
    // A player chooses at most one creature of a stack, which has one controller.
    let creatures = told_apart(run, creatures, choosers.len())?;
    let mut chosen: Vec<L::Slot> = Vec::with_capacity(2 * choosers.len());
    for player in choosers {
        for own in [true, false] {
            let (game, resolution) = run.resolving();
            let among = creatures.filter(|slot| (game.state.controller(slot) == player) == own);
            if among.is_empty() {
                continue;
            }
            let prompt = Prompt::new(Purpose::Choose).most(1);
            let d = Decision::objects(player, DecisionKind::ChooseObject, among, prompt);
            let answer =
                resolution.described_by(creature, |resolution| resolution.answer(game, &d))?;
            chosen.extend(d.candidates.object(answer));
        }
    }
    let revealed = reveal_permanents(run, chosen)?.into_iter().collect();
    Ok(Outcome::acted_on(run.state(), revealed))
}

/// `candidates`, with a stack of identical tokens among them split into one token for each of
/// `choices` and the rest of the stack, so that secret choices may be for different tokens of it. It
/// is split before anyone chooses, so it tells nothing of a choice.
fn told_apart<L: Layout>(
    run: &mut Run<'_, '_, L>,
    mut candidates: Bitboard<L::Slot>,
    choices: usize,
) -> Result<Bitboard<L::Slot>, Stop> {
    let game = run.game();
    let stacks = candidates.filter(|slot| game.state.multiplicity(slot) > 1);
    for &slot in game.state.in_game_order(game.table, stacks)?.iter() {
        for _ in 1..choices {
            candidates.insert(tokens::stack::split_one(game.state, game.sink, slot)?);
        }
    }
    Ok(candidates)
}

/// Reveals the permanents `chosen` in secret, in that order, and gives the one that each choice was
/// for. One token of a stack is split from it, the same one for every choice of that stack.
fn reveal_permanents<L: Layout>(
    run: &mut Run<'_, '_, L>,
    chosen: Vec<L::Slot>,
) -> Result<Vec<L::Slot>, Stop> {
    let source_controller = run.resolution().entry.controller();
    let mut revealed = Vec::with_capacity(chosen.len());
    let mut taken: Vec<(L::Slot, L::Slot)> = Vec::with_capacity(chosen.len());
    for slot in chosen {
        let game = run.game();
        let one = if let Some(&(_, one)) = taken.iter().find(|&&(of, _)| of == slot) {
            one
        } else {
            let one = tokens::stack::split_one(game.state, game.sink, slot)?;
            taken.push((slot, one));
            one
        };
        revealed.push(one);
        let object = game.state.object_ref(one);
        let controller = game.state.controller(one);
        game.sink.note(Event::PermanentAffected {
            object,
            controller,
            source_controller,
            impact: None,
        });
    }
    Ok(revealed)
}

/// Has each player secretly vote for one of the creatures `among` describes, in turn order starting
/// with the ability's controller, reveals all votes together (see [CR 701.38a] at
/// [`super::vote::instruction`]) and carries out `then`, which reads them
/// ([`vellum_card::Amount::VotesReceived`]). `among` is read for the controller, whoever votes. Only
/// an additional vote may be declined. Identical tokens are told apart as in [`selections`].
///
/// `then` starts from an outcome of every creature with a vote, each once. With no such creature
/// nobody votes and no vote is finished, and `then` is carried out with none. The outcome is that
/// of `then`.
///
/// [CR 701.38a]: https://yawgatog.com/resources/magic-rules/#R70138a
#[cold]
#[inline(never)]
pub(super) fn vote_for_creatures<L: Layout>(
    run: &mut Run<'_, '_, L>,
    among: Filter,
    then: &'static Effect,
) -> Result<Outcome<L>, Stop> {
    let candidates = run.scene().objects(Objects::All {
        zone: Zone::Battlefield,
        filter: among,
    });
    if candidates.is_empty() {
        run.registers.outcome = Outcome::NOTHING;
        return vote::carry_out_with(run, None, then);
    }
    let ballots = vote::secret_votes(run)?;
    let candidates = told_apart(run, candidates, ballots.len())?;
    let mut voters: Vec<Seat> = Vec::with_capacity(ballots.len());
    let mut chosen: Vec<L::Slot> = Vec::with_capacity(ballots.len());
    for one in ballots {
        let Some((asked, again)) = one.asks(run)? else {
            continue;
        };
        let (game, resolution) = run.resolving();
        let prompt = one.prompt(Purpose::Choose);
        let d = if again {
            let mut list: L::Queue<Opt<L>, OPTIONS> = Default::default();
            list.push(Opt::Done)?;
            Candidates::<L>::extend_options(&mut list, candidates, |out, slot| {
                out.push(Opt::Object(slot))
            })?;
            Decision::options(asked, DecisionKind::ChooseUpTo, list, prompt)
        } else {
            Decision::objects(asked, DecisionKind::ChooseObject, candidates, prompt)
        };
        let answer = resolution.described_by(among, |resolution| resolution.answer(game, &d))?;
        let voted = if let Some(Opt::Object(slot)) = d.candidates.option(answer) {
            Some(slot)
        } else {
            d.candidates.object(answer)
        };
        if let Some(slot) = voted {
            voters.push(one.voter);
            chosen.push(slot);
        }
    }
    let revealed = reveal_permanents(run, chosen)?;
    let recorded = voters
        .into_iter()
        .zip(&revealed)
        .map(|(voter, &slot)| vote::VoteRecord {
            voter,
            choice: vote::VoteChoice::Object(run.state().object_ref(slot)),
        })
        .collect();
    let voted = revealed.into_iter().collect();
    run.registers.outcome = Outcome::acted_on(run.state(), voted);
    vote::carry_out_after(run, vote::Ballot::from_votes(recorded), then)
}

/// Has each player secretly vote for up to one creature on the battlefield, in turn order
/// starting with the ability's controller, and then reveals all votes together (see [CR 701.38a]
/// at [`super::vote::instruction`]). No event is noted and no token stack is split until every player has
/// voted, so no player sees another's selection before reveal; while voting is paused, a state
/// dealt for another player redraws earlier votes ([`vellum_kernel::Capability::SecretVotes`]).
///
/// The outcome is each creature with the most votes or tied for most votes, or [`Outcome::NOTHING`]
/// when there are no creatures on the battlefield or every player abstains.
///
/// [CR 701.38a]: https://yawgatog.com/resources/magic-rules/#R70138a
#[cold]
#[inline(never)]
pub(super) fn creature_vote<L: Layout>(run: &mut Run<'_, '_, L>) -> Result<Outcome<L>, Stop> {
    let creatures = Filter::Types(Types::CREATURE);
    let candidates = run.scene().objects(Objects::All {
        zone: Zone::Battlefield,
        filter: creatures,
    });
    if candidates.is_empty() {
        return nobody_named(run);
    }
    let mut chosen: Vec<(Seat, L::Slot)> = Vec::new();
    for one in vote::secret_votes(run)? {
        let voter = one.voter;
        let asked = one.chooser.unwrap_or(voter);
        let (game, resolution) = run.resolving();
        let list = choices::pick_or_end_options(game, candidates)?;
        let prompt = one.prompt(Purpose::Choose);
        let d = Decision::options(asked, DecisionKind::ChooseUpTo, list, prompt);
        let answer =
            resolution.described_by(creatures, |resolution| resolution.answer(game, &d))?;
        if let Some(Opt::Object(slot)) = d.candidates.option(answer) {
            chosen.push((voter, slot));
        }
    }
    if chosen.is_empty() {
        return nobody_named(run);
    }
    let mut tallies: Vec<(L::Slot, u8)> = Vec::new();
    for &(_, slot) in &chosen {
        if let Some((_, n)) = tallies.iter_mut().find(|&&mut (s, _)| s == slot) {
            *n += 1;
        } else {
            tallies.push((slot, 1));
        }
    }
    // Split any voted-for token stack and reveal all votes together.
    let source_controller = run.resolution().entry.controller();
    let mut resolved_refs: Vec<(L::Slot, crate::state::ObjectRef<L>)> =
        Vec::with_capacity(tallies.len());
    for (slot, count) in &mut tallies {
        let original = *slot;
        let game = run.game();
        let resolved = crate::zones::tokens::stack::split_one(game.state, game.sink, original)?;
        *slot = resolved;
        let object = game.state.object_ref(resolved);
        resolved_refs.push((original, object));
        if game.state.permanents().slots().contains(resolved) {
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
    let votes = chosen
        .into_iter()
        .filter_map(|(voter, original)| {
            resolved_refs
                .iter()
                .find(|&&(slot, _)| slot == original)
                .map(|&(_, object)| vote::VoteRecord {
                    voter,
                    choice: vote::VoteChoice::Object(object),
                })
        })
        .collect();
    let ballot = vote::Ballot::from_votes(votes);
    vote::finish_ballot(run, &ballot)?;
    let winners = ballot.leaders.iter().map(|object| object.slot).collect();
    Ok(Outcome::acted_on(run.state(), winners))
}
