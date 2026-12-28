//! The numbers that players have secretly chosen so far, in a state dealt for another player
//! ([`vellum_card::ChoiceEffect::EachPlayerSecretlyChoosesNumber`]).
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
/// likelier, since the highest number costs its chooser life. The players choose in turn order, one
/// answer each, so the last answers recorded are those of the players before the one asked now.
#[cold]
#[inline(never)]
pub(super) fn redraw<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    viewer: Seat,
    rng: &mut SplitMix64,
) {
    let secret = |e: &Effect| {
        matches!(
            e,
            Effect::Choice(ChoiceEffect::EachPlayerSecretlyChoosesNumber)
        )
    };
    let asks = (s.stack().last())
        .and_then(|entry| entry.ability_in(t))
        .is_some_and(
            |ability| matches!(ability.body(), Behavior::Data(effect) if effect.any(&secret)),
        );
    let Pending::Resolving(paused) = s.pending() else {
        return;
    };
    let question = &paused.question;
    if !asks || question.prompt.purpose != Purpose::ChooseNumber {
        return;
    }
    let (asked, offered) = (question.player, question.len() as u64);
    let before: Vec<Seat> = (s.players_in_turn_order(s.players()))
        .take_while(|&player| player != asked)
        .collect();
    let Pending::Resolving(paused) = &mut s.pending else {
        return;
    };
    let Some(first) = paused.record.len().checked_sub(before.len()) else {
        debug_assert!(false, "an answer of each player before the one asked");
        return;
    };
    let numbers = &mut paused.record.as_mut_slice()[first..];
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
