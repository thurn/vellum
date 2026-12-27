// Generated from the card store by `just card header`: notes go below the end marker.
//! Toil to Renown {1}{G}
//! Sorcery
//!
//! You gain 1 life for each tapped artifact, creature, and land you control.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ToilToRenown
    .abilities(&[Ability::spell().effect(&Effect::GainLife {
        player: you(),
        amount: Amount::Count(&permanents(Filter::AnyOf(&[
            Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Whose(&Players::You),
                Filter::Tapped,
            ]),
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Tapped,
            ]),
            Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
                Filter::Tapped,
            ]),
        ]))),
    })])
    .card();
