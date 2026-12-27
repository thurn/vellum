// Generated from the card store by `just card header`: notes go below the end marker.
//! Thalia, Heretic Cathar {2}{W}
//! Legendary Creature — Human Soldier, 3/2
//!
//! First strike
//! Creatures and nonbasic lands your opponents control enter tapped.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThaliaHereticCathar
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[Ability::replacing(&Replacement::enter_tapped(
        &Filter::AnyOf(&[
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]),
            Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::EachOpponent),
                Filter::Not(&Filter::Supertypes(Supertypes::BASIC)),
            ]),
        ]),
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
