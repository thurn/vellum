//! The numbers that players have secretly chosen so far, in a state dealt for another player
//! ([`vellum_card::ChoiceEffect::asks_secret_numbers`]).
//!
//! Implements: none. The rules module that asks for the numbers says who chooses when.

use vellum_card::{Behavior, Effect, Purpose};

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
    let asks = (s.stack().last())
        .and_then(|entry| entry.ability_in(t))
        .is_some_and(|ability| {
            let Behavior::Data(effect) = ability.body() else {
                return false;
            };
            let leads = if let Effect::Sequence([first, ..]) = effect {
                secret(first)
            } else {
                secret(effect)
            };
            debug_assert!(leads || !effect.any(&secret), "the choice comes first");
            leads
        });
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
    if paused.record.len() != before.len() {
        return;
    }
    let numbers = paused.record.as_mut_slice();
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
