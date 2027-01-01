//! Phases an effect adds after the turn's first combat phase or its second main phase, whenever in
//! the turn it resolves.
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
use crate::state::State;

/// "After the second main phase this turn, there's [phases]"
/// ([`vellum_card::TurnEffect::PhasesAfterSecondMain`]), whosever turn it is. It adds nothing once that
/// phase has ended ([`State::insert_phases_after_second_main`]).
#[cold]
#[inline(never)]
pub(crate) fn phases_after<L: Layout>(
    game: &mut Game<'_, L>,
    phases: &[TurnPhase],
) -> Result<Instructed<L>, Full> {
    let last = TurnStep::PostcombatMain;
    insert(game, phases, last, State::insert_phases_after_second_main)
}

/// "After the first combat phase this turn, there's [phases]"
/// ([`vellum_card::CombatEffect::PhasesAfterFirst`]), whosever turn it is. It adds nothing once that
/// phase has ended ([`State::insert_phases_after_first_combat`]).
#[cold]
#[inline(never)]
pub(crate) fn phases_after_first_combat<L: Layout>(
    game: &mut Game<'_, L>,
    phases: &[TurnPhase],
) -> Result<Instructed<L>, Full> {
    let last = TurnStep::EndOfCombat;
    insert(game, phases, last, State::insert_phases_after_first_combat)
}

/// Puts phases into the turn's plan, and gives the number of the first step added, if any was.
type Place<L> = fn(&mut State<L>, &[TurnPhase]) -> Result<Option<u32>, Full>;

/// Adds `phases` where `place` puts them, after a phase whose last step in a turn with no plan is
/// `last`. The outcome is how many phases were added.
fn insert<L: Layout>(
    game: &mut Game<'_, L>,
    phases: &[TurnPhase],
    last: TurnStep,
    place: Place<L>,
) -> Result<Instructed<L>, Full> {
    if !game.state.has_turn_plan() {
        // A turn with no plan has one phase of each kind there, so past it there is nothing to do.
        if game.state.turn().step().index() > last.index() {
            return Ok(Instructed::NOTHING);
        }
        game.state.plan_from_current_step(game.table)?;
    }
    if place(game.state, phases)?.is_none() {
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
