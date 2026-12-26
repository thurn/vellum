//! A number that an instruction chooses at random.
//!
//! Implements: none. No rule but the card's words says how the number is chosen.

use crate::bitboard::Bitboard;
use crate::fixed::Full;
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;
use crate::replacement::event::Event;
use vellum_kernel::chosen::ChosenValue;

/// [`KeywordEffect::ChooseRandomNumber`](vellum_card::KeywordEffect::ChooseRandomNumber): "Choose
/// 1, 2, or 3 at random". The number is one draw from the game's randomness, or while a save
/// replays, its record ([`crate::chance`]). Every player sees it, and it is the count of the outcome.
pub(super) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    min: u8,
    max: u8,
) -> Result<Outcome<L>, Full> {
    let player = run.you();
    let game = run.game();
    let number =
        crate::chance::random_number(game.state, game.sink, player, min.into(), max.into())?;
    let shown = ChosenValue::Number(u8::try_from(number).unwrap_or(u8::MAX));
    game.sink.note(Event::ValueChosen {
        player,
        value: shown,
    });
    Outcome::of(Bitboard::EMPTY, number)
}
