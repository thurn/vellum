// Generated from the card store by `just card header`: notes go below the end marker.
//! Rise of the Dark Realms {7}{B}{B}
//! Sorcery
//!
//! Put all creature cards from all graveyards onto the battlefield under your control.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RiseOfTheDarkRealms
    .abilities(&[
        Ability::spell().effect(&put_onto_battlefield(&onto_battlefield_under(
            Objects::All {
                zone: Zone::Graveyard,
                filter: Filter::Types(Types::CREATURE),
            },
            you(),
        ))),
    ])
    .card();
