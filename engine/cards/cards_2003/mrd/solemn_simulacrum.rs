// Generated from the card store by `just card header`: notes go below the end marker.
//! Solemn Simulacrum {4}
//! Artifact Creature — Golem, 2/2
//!
//! When this creature enters, you may search your library for a basic land card, put that card onto
//! the battlefield tapped, then shuffle.
//! When this creature dies, you may draw a card.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SolemnSimulacrum
    .abilities(&[
        when_enters(&may(
            you(),
            &search(
                you(),
                Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Supertypes(Supertypes::BASIC),
                ]),
                Found::OntoBattlefieldTapped,
            ),
        )),
        Ability::triggered(&Trigger::DIES).effect(&may(you(), &draw(you(), 1))),
    ])
    .card();
