//! The numbers that players have secretly chosen so far, in a state dealt for another player
//! ([`vellum_card::ChoiceEffect::asks_secret_numbers`]), and their secret votes.
//!
//! Implements: none. The rules module that asks for the numbers says who chooses when.

use vellum_card::{Behavior, ChoiceEffect, Effect, Filter, Players, Purpose, Types, Words};

use crate::PlayerSet;
use crate::filter::Evaluate as _;
use crate::ids::Seat;
use crate::layout::{Layout, Queue as _};
use crate::profile::Stops;
use crate::rng::SplitMix64;
use crate::state::{Pending, StackItem, State};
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

/// While an opponent is asked to guess the number that the controller of the resolving ability chose
/// ([`ChoiceEffect::GuessUnused`]), or the controller is asked which opponent guesses, replaces the
/// number with one drawn uniformly from `rng` among those the ability's source has not used, in a
/// state dealt for any player but the controller.
///
/// The choice is the first instruction of its ability, so the number is the first answer the
/// resolution recorded. With one number left it was not asked, unless the profile asks lone questions, and
/// there is nothing to hide.
#[cold]
#[inline(never)]
pub(super) fn redraw_guessed<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    viewer: Seat,
    rng: &mut SplitMix64,
) {
    let secret = |e: &Effect| matches!(e, Effect::Choice(ChoiceEffect::GuessUnused { .. }));
    let Some(entry) = s.stack().last() else {
        return;
    };
    let StackItem::Triggered { of, .. } = entry.item else {
        return;
    };
    let Some(Behavior::Data(effect)) = entry.ability_in(t).map(vellum_card::Ability::body) else {
        return;
    };
    let asked = if let Effect::Sequence([first, ..]) = effect {
        first
    } else {
        effect
    };
    let Effect::Choice(ChoiceEffect::GuessUnused { first, last }) = asked else {
        debug_assert!(!effect.any(&secret), "the secret number comes first");
        return;
    };
    let range = u32::from(last - first) + 1;
    let left = u64::from(range - s.modes_chosen_before(&of, false).count_ones());
    if entry.controller() == viewer || left < 2 {
        return;
    }
    let Pending::Resolving(paused) = &mut s.pending else {
        return;
    };
    // The number comes first, then the opponent where there are several, and then the guess. Once
    // that is made the number is revealed.
    let recorded = paused.record.len();
    let guessing = paused.question.prompt.purpose == Purpose::ChooseNumber;
    let choosing_who = paused.question.prompt.purpose == Purpose::Choose && recorded == 1;
    if recorded == 0 || recorded > 2 || !(guessing || choosing_who) {
        return;
    }
    if let Ok(drawn) = usize::try_from(rng.below(left))
        && let Ok(drawn) = L::Index::try_from(drawn)
    {
        paused.record.as_mut_slice()[0] = drawn;
    }
}

/// While a resolution waits for one player's secret vote or choice
/// ([`vellum_card::ChoiceEffect::asks_in_secret`]), replaces each recorded answer of a player
/// other than `viewer` with one drawn uniformly from `rng` among those that answer had (abstention
/// or any candidate creature, any other player, any of the words, any of a few numbers, or any of the
/// permanents offered), so
/// the dealt state reveals nothing of earlier answers.
///
/// The question is the first instruction of its ability. Every player votes in turn order, all the
/// votes of one before the next player's, and answers one question for each vote they may cast
/// whether or not they decline it ([`State::extra_votes`]). So each recorded answer's place tells
/// whose it is. Where one player chooses how everyone votes ([`State::chooser_of_votes`]), the
/// players first say whether they take each additional vote, which is no secret, and every answer
/// after those is that player's.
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
    } else if matches!(
        choice,
        ChoiceEffect::SecretPlayerVote { .. } | ChoiceEffect::SecretVoteForPlayers { .. }
    ) {
        purpose == Purpose::ChoosePlayer
    } else if matches!(choice, ChoiceEffect::SecretVoteForCreatures { .. }) {
        purpose == Purpose::Choose
    } else if matches!(
        choice,
        ChoiceEffect::SecretSelections { .. } | ChoiceEffect::SecretCreaturePair
    ) {
        purpose == Purpose::Choose && question.kind == crate::decision::DecisionKind::ChooseObject
    } else {
        purpose == Purpose::Choose && question.kind == crate::decision::DecisionKind::ChooseUpTo
    };
    if !asks_it {
        return;
    }
    let mut offered = question.len() as u64;
    if matches!(choice, ChoiceEffect::SecretVoteForCreatures { .. })
        && question.kind == crate::decision::DecisionKind::ChooseUpTo
    {
        // An additional vote may be declined too, which is no creature.
        offered -= 1;
    }
    // How many answers before the first vote are public.
    let (public, answers) = if votes_in_secret(choice)
        && let Some(chooser) = s.chooser_of_votes(t)
    {
        chosen_votes(s, t, paused.record.as_slice(), chooser, offered)
    } else {
        (0, secret_answers(s, t, choice, controller, offered))
    };
    // Once everyone has answered the answers are public, and a later question is about something
    // else.
    let Some(recorded) = paused.record.len().checked_sub(public) else {
        return;
    };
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
    let votes = &mut paused.record.as_mut_slice()[public..];
    for (place, (player, offered)) in votes.iter_mut().zip(answers) {
        if player != viewer
            && let Ok(drawn) = usize::try_from(rng.below(offered))
            && let Ok(drawn) = L::Index::try_from(drawn)
        {
            *place = drawn;
        }
    }
}

/// Whether the players vote in the secret `choice`, rather than choose a word, a number or a
/// permanent. Only votes follow the player who chooses how everyone votes.
fn votes_in_secret(choice: &ChoiceEffect) -> bool {
    !matches!(
        choice,
        ChoiceEffect::SecretBinary { .. }
            | ChoiceEffect::SecretNumbers { .. }
            | ChoiceEffect::SecretSelections { .. }
            | ChoiceEffect::SecretCreaturePair
    )
}

/// How many answers of `record` say whether a player takes an additional vote, and the votes that
/// `chooser` then chooses for everyone, one for each player, for each additional vote they must cast
/// and for each one taken, each
/// among the `offered` answers of the open question. A vote that offers one answer is not asked, and
/// in a ballot for another player each offers as many as the next.
fn chosen_votes<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    record: &[L::Index],
    chooser: Seat,
    offered: u64,
) -> (usize, Vec<(Seat, u64)>) {
    let everyone = s.players();
    let (mut certain, mut additional) = (0_usize, 0_usize);
    for voter in everyone.in_seat_order() {
        let (must, may) = s.extra_votes(t, voter);
        certain += must;
        additional += may;
    }
    // Yes is the first answer.
    let taken = (record.iter().take(additional))
        .filter(|&&answer| answer == L::Index::default())
        .count();
    let votes = everyone.count() as usize + certain + taken;
    (additional, vec![(chooser, offered); votes])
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
    if matches!(choice, ChoiceEffect::SecretCreaturePair) {
        return pair_answers(s, t);
    }
    // Those who choose without voting do so in turn order from the active player, and players vote
    // in turn order from the ability's controller.
    let choosers = if let ChoiceEffect::SecretNumbers { players, .. }
    | ChoiceEffect::SecretSelections {
        choosers: players, ..
    } = *choice
    {
        Some(named_choosers(s, controller, players))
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
    // A vote for a word, a player or one creature offers those, and declining any vote but the first.
    // A vote for up to one creature offers the same answers each time.
    let named = if let ChoiceEffect::SecretVote { options, .. } = choice {
        Some(options.len() as u64)
    } else if matches!(choice, ChoiceEffect::SecretPlayerVote { .. }) {
        Some(voters.len() as u64 - 1)
    } else if matches!(choice, ChoiceEffect::SecretVoteForPlayers { .. }) {
        Some(voters.len() as u64)
    } else if matches!(choice, ChoiceEffect::SecretVoteForCreatures { .. }) {
        Some(offered)
    } else {
        None
    };
    let asks_lone = s.profile().stops == Stops::Forced;
    let mut answers = Vec::new();
    for voter in voters {
        let (must, may) = s.extra_votes(t, voter);
        for vote in 0..=must + may {
            let among = named.map_or(offered, |named| named + u64::from(vote > must));
            if among > 1 || asks_lone {
                answers.push((voter, among));
            }
        }
    }
    answers
}

/// [`secret_answers`] of [`ChoiceEffect::SecretCreaturePair`]: each player in turn order from the
/// active player answers once among the creatures they control and once among the others. The
/// battlefield is the one they chose from, since nothing on it changes before all have chosen.
///
/// A stack of identical tokens is offered as one token for each player and the rest of the stack.
/// A paused state holds the stack as it was before that, so it counts here for as many as were
/// offered.
fn pair_answers<L: Layout>(s: &State<L>, t: &GameTable) -> Vec<(Seat, u64)> {
    let creatures = Filter::Types(Types::CREATURE);
    let players: Vec<Seat> = s.players_in_turn_order(s.players()).collect();
    let offered: Vec<(Seat, u64)> = (s.battlefield().iter())
        .map(|&slot| (slot, s.controller(slot)))
        .filter(|&(slot, controller)| creatures.matches(s, t, slot, controller, &Words::NONE))
        .map(|(slot, controller)| (controller, s.multiplicity(slot).min(players.len() as u64)))
        .collect();
    let least = if s.profile().stops == Stops::Forced {
        1
    } else {
        2
    };
    let mut answers = Vec::new();
    for player in players {
        for own in [true, false] {
            let among = (offered.iter())
                .filter(|&&(controller, _)| (controller == player) == own)
                .map(|&(_, count)| count)
                .sum();
            if among >= least {
                answers.push((player, among));
            }
        }
    }
    answers
}

/// The `players` that a [`ChoiceEffect::SecretNumbers`] or a [`ChoiceEffect::SecretSelections`] of
/// the resolving ability of `controller` asks. The definition check allows it only these.
fn named_choosers<L: Layout>(s: &State<L>, controller: Seat, players: Players) -> PlayerSet {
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
