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
//!
//! This crate compiles again for every card file edited, so it holds only the registry and what
//! is small. The scenario generator, the rules library's scenarios and the checks that play them
//! are in the crate `vellum_card_checks`, whose root is `checks.rs` beside this file.

// Counts say which tokens of a stack they count. The crate's own `clippy.toml` lists only those
// methods; a test build of this file elsewhere reads `engine/clippy.toml`, which refuses more.
#![cfg_attr(not(test), deny(clippy::disallowed_methods))]

// Scenario builds already compile decks.rs in vellum_card_checks. Only builds without
// that dependency need to compile it here on every card edit.
#[cfg(not(feature = "scenarios"))]
pub mod decks;
#[cfg(feature = "scenarios")]
mod supplied;

#[cfg(feature = "scenarios")]
pub use supplied::{
    card_check, decks, derive, generate, mutation, pairs, scenario_command, scenario_names, windows,
};
// These read no card, so they need no registry.
#[cfg(feature = "scenarios")]
pub use vellum_card_checks::{agree, crew, library};

pub use vellum_card_shared::{designations, props, tokens};

/// Every card name as a constant, so a misspelled card is a compile error: one for each card
/// of the card store. They live in `vellum_card_names`, which no card file is an input of.
pub use vellum_card_names::names;

mod registry;

pub use registry::{CARDS, SHEETS, SHORTCUTS, parts, sheet, sheets, shortcuts};
#[cfg(feature = "scenarios")]
pub use registry::{scenarios, written_scenarios_for};
pub use vellum_engine::coverage::parts_of;
