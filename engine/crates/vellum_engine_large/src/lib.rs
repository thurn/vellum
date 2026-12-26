//! The engine's decision operations for the [`Large`] layout, which `vellum_engine` re-exports as
//! its `large` module.
//!
//! The rules are generic over the layout, so the first crate that calls them for a layout
//! compiles all of them for it, and the crates above link to that copy. `vellum_engine` does this
//! for `Small` and this crate for `Large`. Each is one codegen unit (the root `Cargo.toml`), which
//! keeps one core busy, so two crates let two cores compile the rules.

use vellum_kernel::decision::{Answers, Choice, Step};
use vellum_kernel::layout::Large;
use vellum_kernel::state::State;
use vellum_kernel::table::GameTable;
use vellum_rules::Scratch;

/// Advance the game to the next decision or result, as [`vellum_rules::next`] does.
pub fn next(
    state: &mut State<Large>,
    table: &GameTable,
    scratch: &mut Scratch<Large>,
    answers: &mut dyn Answers<Large>,
) -> Step<Large> {
    vellum_rules::next(state, table, scratch, answers)
}

/// Apply the player's choice, as [`vellum_rules::apply`] does.
pub fn apply(
    state: &mut State<Large>,
    table: &GameTable,
    scratch: &mut Scratch<Large>,
    answers: &mut dyn Answers<Large>,
    choice: Choice,
) {
    vellum_rules::apply(state, table, scratch, answers, choice);
}

/// The key of a position, as [`vellum_rules::position_key`] gives it.
pub fn position_key(state: &State<Large>, table: &GameTable) -> u64 {
    vellum_rules::position_key(state, table)
}
