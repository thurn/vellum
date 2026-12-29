//! The numbers that players have secretly chosen so far, in a state dealt for another player
//! ([`vellum_card::ChoiceEffect::asks_secret_numbers`]).
//!
//! Implements: none. The rules module that asks for the numbers says who chooses when.

use vellum_card::{Behavior, ChoiceEffect, Effect, Purpose};

use crate::ids::Seat;
use crate::layout::{Layout, Queue as _};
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
        if let Some(Effect::Choice(vellum_card::ChoiceEffect::OpponentsBidForExiled { .. })) = found
        {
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
/// other than `viewer` with one drawn uniformly from `rng` among the offered options (abstention
/// or any candidate creature, any other player, or either word), so the dealt state reveals
/// nothing of earlier answers. Every player is offered as many options as the next, so a place in
/// the list of the player asked now is a place in each earlier list too.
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
    let chooses_word = matches!(choice, ChoiceEffect::SecretBinary { .. });
    let purpose = question.prompt.purpose;
    let asks_it = if chooses_word {
        purpose == Purpose::OneOf
    } else if matches!(choice, ChoiceEffect::SecretPlayerVote { .. }) {
        purpose == Purpose::ChoosePlayer
    } else {
        purpose == Purpose::Choose && question.kind == crate::decision::DecisionKind::ChooseUpTo
    };
    let (asked, offered) = (question.player, question.len() as u64);
    if !asks_it || offered == 0 {
        return;
    }
    // Opponents choose in turn order from the active player, and players vote in turn order from
    // the ability's controller.
    let before: Vec<Seat> = if chooses_word {
        (s.players_in_turn_order(s.opponents_of(controller)))
            .take_while(|&player| player != asked)
            .collect()
    } else {
        (s.players_in_turn_order_from(controller, s.players()))
            .take_while(|&player| player != asked)
            .collect()
    };
    let Pending::Resolving(paused) = &mut s.pending else {
        return;
    };
    if paused.record.len() != before.len() {
        return;
    }
    for (choice, voter) in paused.record.as_mut_slice().iter_mut().zip(before) {
        if voter != viewer
            && let Ok(drawn) = usize::try_from(rng.below(offered))
            && let Ok(drawn) = L::Index::try_from(drawn)
        {
            *choice = drawn;
        }
    }
}
