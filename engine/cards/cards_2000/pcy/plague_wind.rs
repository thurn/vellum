// Generated from the card store by `just card header`: notes go below the end marker.
//! Plague Wind {7}{B}{B}
//! Sorcery
//!
//! Destroy all creatures you don't control. They can't be regenerated.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PlagueWind
    .abilities(&[
        Ability::spell().effect(&destroy_without_regeneration(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Not(&Filter::Whose(&Players::You)),
        ])))),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
