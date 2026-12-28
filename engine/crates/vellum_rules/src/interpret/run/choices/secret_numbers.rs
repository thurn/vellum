//! Numbers that each player chooses in secret and that are then revealed
//! ([`vellum_card::ChoiceEffect::EachPlayerSecretlyChoosesNumber`] and
//! [`vellum_card::ChoiceEffect::EachPlayerRevealsSecretNumber`]).
//!
//! Implements: none. The turn module owns the order of simultaneous choices (see CR 101.4).

use vellum_card::{Players, Prompt, Purpose};
use vellum_kernel::chosen::ChosenValue;
use vellum_kernel::event::Event;
use vellum_kernel::{Number as _, UnsignedNumber as _};

use crate::PlayerSet;
use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::fixed::Full;
use crate::game::life;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::Layout;

/// "Each player secretly chooses a number. Then those numbers are revealed. Each player with the
/// highest number loses that much life." Zero through the highest life total of a player are
/// offered. The outcome is one if the ability's controller is among the players with the highest
/// number, and nothing otherwise.
#[cold]
#[inline(never)]
pub(super) fn instruction<L: Layout>(run: &mut Run<'_, '_, L>) -> Result<Outcome<L>, Stop> {
    let you = run.you();
    // At least two numbers, so that everyone is asked.
    let most = highest_life(run).max(1);
    let chosen = choose_and_reveal(run, most)?;
    let highest = chosen.iter().map(|&(_, number)| number).max().unwrap_or(0);
    let lost = L::Life::try_from_i64(highest.into()).ok_or(Full::here())?;
    let mut yours = false;
    for (player, _) in chosen.into_iter().filter(|&(_, number)| number == highest) {
        yours |= player == you;
        life::lose(run.game(), player, lost)?;
    }
    Ok(Outcome::of(Bitboard::EMPTY, u32::from(yours))?)
}

/// "Each player secretly chooses a number 0 or greater, then all players reveal those numbers
/// simultaneously and determine the highest and lowest numbers revealed this way." The players
/// with each are kept for the rest of the effect ([`vellum_card::Players::WithNumber`]), and the
/// outcome counts the highest number.
///
/// Zero through one more than the highest life total of a player are offered, and at least
/// through [`LEAST_BOUND`]: a player may want a number above one that already costs its chooser
/// all of their life.
#[cold]
#[inline(never)]
pub(super) fn reveal<L: Layout>(run: &mut Run<'_, '_, L>) -> Result<Outcome<L>, Stop> {
    let most = highest_life(run).saturating_add(1).max(LEAST_BOUND);
    let chosen = choose_and_reveal(run, most)?;
    let numbers = || chosen.iter().map(|&(_, number)| number);
    let highest = numbers().max().unwrap_or(0);
    let lowest = numbers().min().unwrap_or(0);
    let (mut with_highest, mut not_lowest) = (PlayerSet::NOBODY, PlayerSet::NOBODY);
    for &(player, number) in &chosen {
        if number == highest {
            with_highest.insert(player);
        }
        if number != lowest {
            not_lowest.insert(player);
        }
    }
    run.keep_number_ranks(with_highest, not_lowest);
    Ok(Outcome::of(Bitboard::EMPTY, u32::from(highest))?)
}

/// The least that the highest number offered by [`reveal`] may be, however low the life totals.
const LEAST_BOUND: i64 = 20;

/// The highest life total of a player.
fn highest_life<L: Layout>(run: &Run<'_, '_, L>) -> i64 {
    (run.in_turn_order(Players::EachPlayer))
        .map(|player| run.state().player(player).life().to_i64())
        .fold(0, i64::max)
}

/// Each player chooses a number from zero through `most`, at most [`u8::MAX`], in turn order from
/// the active player. No event says what was chosen until the last of them has, and until then a
/// state dealt for another player has a number drawn at random in its place
/// ([`vellum_kernel::Capability::SecretNumbers`]). More than a `Small` decision can list moves the
/// game to `Large`.
fn choose_and_reveal<L: Layout>(
    run: &mut Run<'_, '_, L>,
    most: i64,
) -> Result<Vec<(Seat, u8)>, Stop> {
    let most = u8::try_from(most).unwrap_or(u8::MAX);
    let mut chosen = Vec::new();
    for player in run.in_turn_order(Players::EachPlayer) {
        let (game, resolution) = run.resolving();
        let numbers = (0..=most).map(L::Count::from);
        let prompt = Prompt::new(Purpose::ChooseNumber);
        let number = choices::number(game, resolution, player, numbers, prompt)?;
        chosen.push((player, number.to_u8_saturating()));
    }
    for &(player, number) in &chosen {
        let value = ChosenValue::Number(number);
        run.game().sink.note(Event::ValueChosen { player, value });
    }
    Ok(chosen)
}
