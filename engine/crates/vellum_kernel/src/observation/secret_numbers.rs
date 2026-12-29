//! The numbers that players have secretly chosen so far, in a state dealt for another player
//! ([`vellum_card::ChoiceEffect::asks_secret_numbers`]), and their secret votes.
//!
//! Implements: none. The rules module that asks for the numbers says who chooses when.

use vellum_card::{Behavior, ChoiceEffect, Effect, Players, Purpose};

use crate::PlayerSet;
use crate::ids::Seat;
use crate::layout::{Layout, Queue as _};
use crate::profile::Stops;
use crate::rng::SplitMix64;
use crate::state::{Pending, State};
use crate::table::GameTable;

/// While a resolution waits for one player's secret number, replaces each number that a player
/// other than `viewer` has already chosen with one drawn from `rng` among those offered, so that
/// the state tells `viewer` nothing of what was chosen. Any may be drawn, and a smaller one is
/// likelier, since the highest number costs its chooser life.
///
/// The choice is the first instruction of its ability, and the players choose in turn order, one
/// answer each. So while it is asked, the resolution has recorded exactly one answer of each player
/// before the one asked now. A number that a later instruction asks for comes after more answers
/// than that, once every number is revealed, and nothing is replaced.
#[cold]
#[inline(never)]
pub(super) fn redraw<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    viewer: Seat,
    rng: &mut SplitMix64,
) {
    let secret = |e: &Effect| matches!(e, Effect::Choice(choice) if choice.asks_secret_numbers());
    let Some(entry) = s.stack().last() else {
        return;
    };
    let mut opponents_only = false;
    let asks = entry.ability_in(t).is_some_and(|ability| {
        let Behavior::Data(effect) = ability.body() else {
            return false;
        };
        let found = if let Effect::Sequence([first, ..]) = effect
            && secret(first)
        {
            Some(first)
        } else if let Effect::Sequence([Effect::Exile { .. }, second, ..]) = effect
            && secret(second)
        {
            Some(second)
        } else if secret(effect) {
            Some(effect)
        } else {
            None
        };
        debug_assert!(
            found.is_some() || !effect.any(&secret),
            "the choice comes first"
        );
        if let Some(Effect::Choice(ChoiceEffect::OpponentsBidForExiled { .. })) = found {
            opponents_only = true;
        }
        found.is_some()
    });
    let controller = entry.controller();
    let Pending::Resolving(paused) = s.pending() else {
        return;
    };
    let question = &paused.question;
    if !asks || question.prompt.purpose != Purpose::ChooseNumber {
        return;
    }
    let (asked, offered) = (question.player, question.len() as u64);
    let choosers = if opponents_only {
        s.opponents_of(controller)
    } else {
        s.players()
    };
    let before: Vec<Seat> = (s.players_in_turn_order(choosers))
        .take_while(|&player| player != asked)
        .collect();
    let Pending::Resolving(paused) = &mut s.pending else {
        return;
    };
    let len = paused.record.len();
    if opponents_only {
        if len < before.len() {
            return;
        }
    } else if len != before.len() {
        return;
    }
    let start = len - before.len();
    let numbers = &mut paused.record.as_mut_slice()[start..];
    for (number, chooser) in numbers.iter_mut().zip(before) {
        if chooser != viewer
            && let most = rng.below(offered)
            && let Ok(drawn) = usize::try_from(rng.below(most + 1))
            && let Ok(drawn) = L::Index::try_from(drawn)
        {
            *number = drawn;
        }
    }
}

/// While a resolution waits for one player's secret vote or choice
/// ([`vellum_card::ChoiceEffect::asks_in_secret`]), replaces each recorded answer of a player
/// other than `viewer` with one drawn uniformly from `rng` among those that answer had (abstention
/// or any candidate creature, any other player, any of the words, or any of a few numbers), so
/// the dealt state reveals nothing of earlier answers.
///
/// The question is the first instruction of its ability. Every player votes in turn order, all the
/// votes of one before the next player's, and answers one question for each vote they may cast
/// whether or not they decline it ([`State::extra_votes`]). So each recorded answer's place tells
/// whose it is.
#[cold]
#[inline(never)]
pub(super) fn redraw_secret_votes<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    viewer: Seat,
    rng: &mut SplitMix64,
) {
    let secret = |e: &Effect| matches!(e, Effect::Choice(choice) if choice.asks_in_secret());
    let Some(entry) = s.stack().last() else {
        return;
    };
    let asked_first = entry.ability_in(t).and_then(|ability| {
        let Behavior::Data(effect) = ability.body() else {
            return None;
        };
        let first = if let Effect::Sequence([first, ..]) = effect {
            first
        } else {
            effect
        };
        let asked = if let Effect::Choice(choice) = first {
            Some(choice).filter(|choice| choice.asks_in_secret())
        } else {
            None
        };
        debug_assert!(
            asked.is_some() || !effect.any(&secret),
            "the secret choice comes first"
        );
        asked
    });
    let controller = entry.controller();
    let (Some(choice), Pending::Resolving(paused)) = (asked_first, s.pending()) else {
        return;
    };
    let question = &paused.question;
    let purpose = question.prompt.purpose;
    let asks_it = if matches!(
        choice,
        ChoiceEffect::SecretBinary { .. } | ChoiceEffect::SecretNumbers { .. }
    ) {
        purpose == Purpose::OneOf
    } else if matches!(choice, ChoiceEffect::SecretVote { .. }) {
        purpose == Purpose::Vote
    } else if matches!(choice, ChoiceEffect::SecretPlayerVote { .. }) {
        purpose == Purpose::ChoosePlayer
    } else {
        purpose == Purpose::Choose && question.kind == crate::decision::DecisionKind::ChooseUpTo
    };
    if !asks_it {
        return;
    }
    let answers = secret_answers(s, t, choice, controller, question.len() as u64);
    // Once everyone has answered the answers are public, and a later question is about something
    // else.
    let recorded = paused.record.len();
    if recorded >= answers.len() {
        return;
    }
    debug_assert_eq!(
        answers[recorded].0, question.player,
        "the answers go in order"
    );
    let Pending::Resolving(paused) = &mut s.pending else {
        return;
    };
    for (place, (player, offered)) in paused.record.as_mut_slice().iter_mut().zip(answers) {
        if player != viewer
            && let Ok(drawn) = usize::try_from(rng.below(offered))
            && let Ok(drawn) = L::Index::try_from(drawn)
        {
            *place = drawn;
        }
    }
}

/// Who gives each answer to the secret `choice` of an ability `controller` has, in the order they
/// are asked, and among how many answers. `offered` is how many the open question has. A question
/// with one answer is not asked, so nothing is recorded of it.
fn secret_answers<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    choice: &ChoiceEffect,
    controller: Seat,
    offered: u64,
) -> Vec<(Seat, u64)> {
    // Those who choose without voting do so in turn order from the active player, and players vote
    // in turn order from the ability's controller.
    let choosers = if let ChoiceEffect::SecretNumbers { players, .. } = *choice {
        Some(number_choosers(s, controller, players))
    } else {
        matches!(choice, ChoiceEffect::SecretBinary { .. }).then(|| s.opponents_of(controller))
    };
    if let Some(choosers) = choosers {
        return (s.players_in_turn_order(choosers))
            .map(|player| (player, offered))
            .collect();
    }
    let voters: Vec<Seat> = s
        .players_in_turn_order_from(controller, s.players())
        .collect();
    // A vote for a word or a player offers those, and declining any vote but the first. A vote for
    // up to one creature offers the same answers each time.
    let named = if let ChoiceEffect::SecretVote { options, .. } = choice {
        Some(options.len() as u64)
    } else if matches!(choice, ChoiceEffect::SecretPlayerVote { .. }) {
        Some(voters.len() as u64 - 1)
    } else {
        None
    };
    let asks_lone = s.profile().stops == Stops::Forced;
    let mut answers = Vec::new();
    for voter in voters {
        for vote in 0..=s.extra_votes(t, voter) {
            let among = named.map_or(offered, |named| named + u64::from(vote > 0));
            if among > 1 || asks_lone {
                answers.push((voter, among));
            }
        }
    }
    answers
}

/// The `players` that a [`ChoiceEffect::SecretNumbers`] of the resolving ability of `controller`
/// asks. The definition check allows it only these.
fn number_choosers<L: Layout>(s: &State<L>, controller: Seat, players: Players) -> PlayerSet {
    if let Players::YouAndTarget(spec) = players {
        let mut both = PlayerSet::only(controller);
        let targets = s.stack().last().into_iter().flat_map(|e| e.targets.iter());
        for target in targets.filter(|target| target.spec() == spec) {
            if let Some(player) = target.as_player() {
                both.insert(player);
            }
        }
        both
    } else if players == Players::EachOpponent {
        s.opponents_of(controller)
    } else {
        s.players()
    }
}
