//! "Choose an opponent with the most life among your opponents"
//! ([`vellum_card::ChoiceEffect::ChooseWithMostLife`]).
//!
//! Implements: none. The choice module asks the question.

use vellum_card::{ChosenKind, Players};
use vellum_kernel::event::Event;

use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::Layout;

/// Has the ability's controller choose one of `among` whose life total is the greatest of theirs
/// (see [CR 608.2d]): "If an effect of a spell or ability offers any choices other than choices
/// already made as part of casting the spell, activating the ability, or otherwise putting the
/// spell or ability on the stack, the player announces these while applying the effect." Only
/// those tied for the most are offered, and one alone is chosen without asking. With nobody to
/// choose, nothing is done and nobody is remembered as chosen. Otherwise the outcome is still that
/// of the instruction before, whose objects a later one names: "You may exile it. If you do, choose
/// an opponent with the most life among your opponents. ... create a token that's a copy of that
/// card."
///
/// Out of line: only a game with a card that says so comes here.
///
/// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
#[cold]
#[inline(never)]
pub(super) fn choose<L: Layout>(
    run: &mut Run<'_, '_, L>,
    among: Players,
) -> Result<Outcome<L>, Stop> {
    let Some(player) = run.chooser(Players::You) else {
        return Ok(Outcome::NOTHING);
    };
    let scene = run.scene();
    let tied = scene.with_life(scene.players(among), i64::max);
    let (game, resolution) = run.resolving();
    let kind = (ChosenKind::Player, tied);
    let Some(value) = choices::player(game, resolution, player, kind, Bitboard::EMPTY)? else {
        run.clear_chosen();
        return Ok(Outcome::NOTHING);
    };
    game.sink.note(Event::ValueChosen { player, value });
    run.remember_chosen(value);
    Ok(run.registers.outcome)
}
