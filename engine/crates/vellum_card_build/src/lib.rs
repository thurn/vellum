//! What a card crate's build script runs.
//!
//! A card's file is `engine/cards/<crate>/<set>/<card>.rs`: the crate is its first-printing set's
//! group in `data/set-groups.json`, and the two modules are the set's code and the card's name
//! spelled as [`names::set_module`] and [`names::card_module`] spell them. Nothing lists the
//! files by hand: a set crate's `build.rs` calls [`set_crate`], which writes the crate's module
//! tree, its tables and the name constants of its cards and of those its files use, and
//! `vellum_cards`' calls [`registry`], which writes the tables over every set crate.
//! `vellum_card_names`' calls [`card_names`], which writes a name constant for every card of
//! the card store. A new card is one new file.
//!
//! Names come from the card store, `data/card-store.tsv` ([`store`]): a file is found there by
//! its set and module, so a misspelled file or constant fails the build, and no crate compiles
//! a constant it does not use.
//!
//! So do printed characteristics ([`printed`]): the crate's `printed` module holds a
//! `Face` constant for each face of its cards and each token its files name as
//! `printed::token::<CONSTANT>`, and a card file starts each face from one. A file that types a
//! cost, type, subtype, color, power, toughness, loyalty, defense or face name fails the build.
//! Cards whose shape differs from a single face take it from `PrintedShape`.

pub mod attractions;
pub mod catalogs;
pub mod complete;
pub mod deck_cards;
pub mod families;
pub mod files;
mod first_printed;
mod generate;
pub mod names;
pub mod printed;
mod relocate;
pub mod sheets;
pub mod shortcuts;
pub mod stickers;
pub mod store;
pub mod tokens;

pub use generate::{
    Printed, card_names, names_source, registry, registry_source, set_crate, set_crate_source,
    shared, shared_source, typed_characteristic,
};

#[cfg(test)]
mod tests;
