// Generated from the card store by `just card header`: notes go below the end marker.
//! Primal Druid {1}{G}
//! Creature — Human Druid, 0/3
//!
//! When this creature dies, you may search your library for a basic land card, put it onto the
//! battlefield tapped, then shuffle.
// End of the generated card header.
// Phase draft 1303cf9de191: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PrimalDruid
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&may(
        you(),
        &search(
            you(),
            Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Supertypes(Supertypes::BASIC),
            ]),
            Found::OntoBattlefieldTapped,
        ),
    ))])
    .card();
