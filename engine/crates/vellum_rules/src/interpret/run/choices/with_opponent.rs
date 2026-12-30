//! "Choose an opponent. [Instructions about that player]"
//! ([`vellum_card::ChoiceEffect::WithOpponent`]).
//!
//! Implements: none. The parent module declares CR 608.2d.

use vellum_card::{ChosenKind, Effect, Players};
use vellum_kernel::event::Event;

use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::Layout;

/// Has the ability's controller choose one of `eligible` (see CR 608.2d), then carries out
/// `then` with that player as the chosen player. What the resolution had chosen before is put
/// back afterwards, so a later choice is asked afresh. Nothing is done with nobody to choose.
#[cold]
#[inline(never)]
pub(super) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    eligible: Players,
    then: &'static Effect,
) -> Result<Outcome<L>, Stop> {
    let Some(player) = run.chooser(Players::You) else {
        return Ok(Outcome::NOTHING);
    };
    let among = run.scene().players(eligible);
    let (game, resolution) = run.resolving();
    let kind = (ChosenKind::Opponent, among);
    let Some(value) = choices::player(game, resolution, player, kind, Bitboard::EMPTY)? else {
        return Ok(Outcome::NOTHING);
    };
    game.sink.note(Event::ValueChosen { player, value });
    let before = run.registers.chosen;
    run.remember_chosen(value);
    let done = run.carry_out(then);
    run.registers.chosen = before;
    done?;
    Ok(run.registers.outcome)
}
