//! Vellum's cards: the registry over every set crate under `engine/cards`, the generated
//! [`names`] and the [`decks`].
//!
//! A card's file is `engine/cards/<crate>/<set>/<card>.rs`, by its first printing
//! (`data/set-groups.json`; `just card path <name>` prints it). No list of them is kept by
//! hand: each set crate's build script writes its tables from its directories, and this
//! crate's writes [`CARDS`] and [`scenarios`] over those, crate by crate, then set, then file
//! (`vellum_card_build`). The cards complete from the card store, single-faced
//! creatures with no abilities but keywords the engine has, have no file: each set crate's build
//! writes their definitions from their records. Nothing may depend on that order: a game numbers its cards
//! from its decklists (`GameTable`), and everything else looks a card up by name.

pub mod agree;
#[cfg(feature = "scenarios")]
pub mod card_check;
#[cfg(feature = "scenarios")]
pub mod crew;
pub mod decks;
#[cfg(feature = "scenarios")]
pub mod derive;
#[cfg(feature = "scenarios")]
pub mod generate;
#[cfg(feature = "scenarios")]
pub mod library;
#[cfg(feature = "scenarios")]
pub mod mutation;
#[cfg(feature = "scenarios")]
pub mod scenario_names;

pub use vellum_card_shared::{designations, props, tokens};

/// Every card name as a constant, so a misspelled card is a compile error: one for each card
/// of the card store. They live in `vellum_card_names`, which no card file is an input of.
pub use vellum_card_names::names;

// Cargo builds the library with scenarios as a dev-dependency. Unit tests need
// private access to the modules above, but can use the library's registry
// without compiling all the set tables and shortcuts a second time.
#[cfg(not(test))]
mod registry;
#[cfg(test)]
use vellum_cards as registry;

pub use registry::{CARDS, SHORTCUTS, parts, parts_of, shortcuts};
#[cfg(feature = "scenarios")]
pub use registry::{scenarios, written_scenarios_for};

#[cfg(test)]
mod tests;
