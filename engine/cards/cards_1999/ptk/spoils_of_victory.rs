// Generated from the card store by `just card header`: notes go below the end marker.
//! Spoils of Victory {2}{G}
//! Sorcery
//!
//! Search your library for a Plains, Island, Swamp, Mountain, or Forest card and put that card onto
//! the battlefield. Then shuffle.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpoilsOfVictory
    .abilities(&[Ability::spell().effect(&search(
        you(),
        Filter::AnyOf(&[
            Filter::Subtype(Subtype::Plains),
            Filter::Subtype(Subtype::Island),
            Filter::Subtype(Subtype::Swamp),
            Filter::Subtype(Subtype::Mountain),
            Filter::Subtype(Subtype::Forest),
        ]),
        Found::ThatCardOntoBattlefield,
    ))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Card))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
