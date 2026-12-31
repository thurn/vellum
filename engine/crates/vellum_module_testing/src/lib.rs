//! Position fixtures for module tests that use the kernel in memory.

pub mod teams;

pub use vellum_kernel::table::{CardTable, Decklist, TableError};
pub use vellum_kernel::{GameTable, Large, Layout, Misfit, Small, State};

use vellum_kernel::Seat;
use vellum_kernel::profile::Profile;
use vellum_kernel::state::TurnStep;

/// Deal the table with a fixed seed and give the first seat priority in its first
/// main phase. Use [`State::board`] to arrange the rest of the test position.
///
/// # Errors
///
/// Returns the layout error if the table does not fit.
pub fn position<L: Layout>(table: &GameTable) -> Result<State<L>, Misfit> {
    let mut state = State::deal(table, 0, Profile::EXACT)?;
    state.board().begin_at(1, Seat::P0, TurnStep::PrecombatMain);
    Ok(state)
}

/// The embedded printed card records for a module's in-memory validation tests.
pub struct StoredCardFacts;

impl vellum_module::CardFacts for StoredCardFacts {
    fn card(&self, name: &str) -> Option<vellum_module::CardRecord> {
        vellum_card_store::STORE.card(name)
    }
}
