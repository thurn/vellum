//! What generates, plays and checks the cards' scenarios: the root of the crate
//! `vellum_card_checks`, whose modules `vellum_cards` re-exports. It names no set crate, so an
//! edit to a card file does not compile it again. The cards come from [`pool`].

// Counts say which tokens of a stack they count. The crate's own `clippy.toml` lists only those
// methods; a test build of this file elsewhere reads `engine/clippy.toml`, which refuses more.
#![cfg_attr(not(test), deny(clippy::disallowed_methods))]

pub mod agree;
pub mod card_check;
pub mod crew;
pub mod decks;
pub mod derive;
pub mod generate;
pub use vellum_card_library::library;
pub mod mutation;
pub mod pairs;
pub mod scenario_names;
pub mod timed;
pub mod windows;

// Only the executable calls the command. Integration tests run that executable.
#[cfg(not(test))]
mod command;
#[cfg(not(test))]
pub use command::scenario_command;

pub(crate) use vellum_card_names::names;
pub(crate) use vellum_card_shared::{props, tokens};

// The unit tests (`vellum_cards_tests`) compile these modules again, to reach what is private,
// and read the cards from the optimized `vellum_cards`.
#[cfg(not(test))]
pub mod pool;
#[cfg(test)]
use vellum_cards as pool;

pub(crate) use pool::{CARDS, scenarios, written_scenarios_for};
pub(crate) use vellum_engine::coverage::parts_of;

#[cfg(test)]
mod tests;
