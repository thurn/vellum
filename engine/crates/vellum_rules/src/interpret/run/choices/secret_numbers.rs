//! "Each player secretly chooses a number. Then those numbers are revealed. Each player with the
//! highest number loses that much life"
//! ([`vellum_card::ChoiceEffect::EachPlayerSecretlyChoosesNumber`]).
//!
//! Implements: none. The turn module owns the order of simultaneous choices (see CR 101.4).

use vellum_card::{Players, Prompt, Purpose};
use vellum_kernel::chosen::ChosenValue;
use vellum_kernel::event::Event;
use vellum_kernel::{Number as _, UnsignedNumber as _};

use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::fixed::Full;
use crate::game::life;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::Layout;

/// Each player chooses in turn order from the active player. No event says what was chosen until
/// the last of them has, and until then a state dealt for another player has a number drawn at
/// random in its place ([`vellum_kernel::Capability::SecretNumbers`]).
///
/// Zero through the highest life total of a player are offered, at most [`u8::MAX`]. More than a
/// `Small` decision can list moves the game to `Large`. The outcome is one if the ability's controller is among the players with the highest
/// number, and nothing otherwise.
#[cold]
#[inline(never)]
pub(super) fn instruction<L: Layout>(run: &mut Run<'_, '_, L>) -> Result<Outcome<L>, Stop> {
    let you = run.you();
    let players = run.in_turn_order(Players::EachPlayer);
    // At least two numbers, so that everyone is asked.
    let most = (players.clone())
        .map(|player| run.state().player(player).life().to_i64())
        .fold(1, i64::max);
    let most = u8::try_from(most).unwrap_or(u8::MAX);
    let mut chosen = Vec::new();
    for player in players {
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
    let highest = chosen.iter().map(|&(_, number)| number).max().unwrap_or(0);
    let lost = L::Life::try_from_i64(highest.into()).ok_or(Full::here())?;
    let mut yours = false;
    for (player, _) in chosen.into_iter().filter(|&(_, number)| number == highest) {
        yours |= player == you;
        life::lose(run.game(), player, lost)?;
    }
    Ok(Outcome::of(Bitboard::EMPTY, u32::from(yours))?)
}
