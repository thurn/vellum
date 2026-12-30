//! "Choose a player. ... Choose a second player to draw a card. Then choose a third player to create
//! two Treasure tokens." ([`vellum_card::JointChoice::DistinctPlayers`]).
//!
//! Implements: none. The choices module owns the question.

use vellum_card::{ChosenKind, Effect};
use vellum_kernel::event::Event;

use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::Layout;

/// The controller chooses a player for each instruction as it is reached (see CR 608.2d), among
/// those still in the game whom they have not chosen yet, and the instruction is carried out with
/// that player before the next choice. Once nobody is left to choose, the rest are impossible and
/// are passed over (see CR 609.3). The outcome is what all of the instructions did.
///
/// The caller puts back the player that "that player" named before.
#[cold]
#[inline(never)]
pub(super) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    effects: &'static [Effect],
) -> Result<Outcome<L>, Stop> {
    let you = run.you();
    let mut chosen = crate::PlayerSet::NOBODY;
    let mut together = Outcome::NOTHING;
    for effect in effects {
        let open = (run.state().players()).filter(|player| !chosen.contains(player));
        if open.is_empty() {
            break;
        }
        let (game, resolution) = run.resolving();
        let kind = ChosenKind::Player;
        let Some(value) = choices::player(game, resolution, you, (kind, open), Bitboard::EMPTY)?
        else {
            break;
        };
        game.sink.note(Event::ValueChosen { player: you, value });
        let Some(player) = value.player() else {
            unreachable!("an answer among the players offered")
        };
        chosen.insert(player);
        run.registers.that_player = Some(player);
        run.carry_out(effect)?;
        together = together.with(run.registers.outcome)?;
    }
    Ok(together)
}
