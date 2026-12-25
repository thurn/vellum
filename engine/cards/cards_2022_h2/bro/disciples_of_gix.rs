// Generated from the card store by `just card header`: notes go below the end marker.
//! Disciples of Gix {4}{B}{B}
//! Creature — Phyrexian Human, 4/4
//!
//! When this creature enters, search your library for up to three artifact cards, put them into
//! your graveyard, then shuffle.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DisciplesOfGix
    .abilities(&[when_enters(&Effect::Search {
        player: Players::You,
        filter: Filter::Types(Types::ARTIFACT),
        count: Amount::Fixed(3),
        found: Found::IntoGraveyard,
    })])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
