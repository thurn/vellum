// Generated from the card store by `just card header`: notes go below the end marker.
//! Blood Money {5}{B}{B}
//! Sorcery
//!
//! Destroy all creatures. For each nontoken creature destroyed this way, you create a tapped
//! Treasure token.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::BloodMoney
    .abilities(&[Ability::spell().effect(&sequence(&[
        destroy(permanents(Filter::Types(Types::CREATURE))),
        create_tokens_arriving(
            you(),
            &TREASURE,
            Amount::DestroyedMatching(&Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Token),
            ])),
            Arrival::TAPPED,
        ),
    ]))])
    .card()
    .creating(&[&TREASURE]);
