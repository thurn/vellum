//! Phases an effect adds after the turn's second main phase, whenever in the turn it resolves.
//!
//! Implements: none. The kernel's turn plan holds where such phases go (see CR 500.8).

use vellum_card::{TurnPhase, TurnStep};

use vellum_kernel::TurnChange;

use crate::bitboard::Bitboard;
use crate::fixed::Full;
use crate::game::Game;
use crate::interpret::Outcome as Instructed;
use crate::layout::Layout;
use crate::replacement::event::Event;

/// "After the second main phase this turn, there's [phases]"
/// ([`vellum_card::Effect::PhasesAfterSecondMain`]), whosever turn it is. It adds nothing once that
/// phase has ended ([`vellum_kernel::State::insert_phases_after_second_main`]).
#[cold]
#[inline(never)]
pub(crate) fn phases_after<L: Layout>(
    game: &mut Game<'_, L>,
    phases: &[TurnPhase],
) -> Result<Instructed<L>, Full> {
    if !game.state.has_turn_plan() {
        // A turn with no plan has one main phase after combat, so past that there is nothing to do.
        if game.state.turn().step().index() > TurnStep::PostcombatMain.index() {
            return Ok(Instructed::NOTHING);
        }
        game.state.plan_from_current_step(game.table)?;
    }
    if game
        .state
        .insert_phases_after_second_main(phases)?
        .is_none()
    {
        return Ok(Instructed::NOTHING);
    }
    for &phase in phases {
        game.sink
            .note(Event::TurnPlanChanged(TurnChange::InsertPhase(phase)));
    }
    Instructed::of(
        Bitboard::EMPTY,
        u32::try_from(phases.len()).expect("the turn plan fits in a u32"),
    )
}
