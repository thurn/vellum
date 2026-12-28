// Generated from the card store by `just card header`: notes go below the end marker.
//! Cerulean Sphinx {4}{U}{U}
//! Creature — Sphinx, 5/5
//!
//! Flying
//! {U}: This creature's owner shuffles it into their library.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CeruleanSphinx
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{U}"))).effect(&shuffle_into(owner_of(this()), this()))
    ])
    .wordings(&[Wording::of(0).says_owner_shuffles()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
