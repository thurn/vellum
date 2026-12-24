// Generated from the card store by `just card header`: notes go below the end marker.
//! Primal Druid {1}{G}
//! Creature — Human Druid, 0/3
//!
//! When this creature dies, you may search your library for a basic land card, put it onto the
//! battlefield tapped, then shuffle.
// End of the generated card header.
// Provisional (unread 1303cf9de191, rulings, ui): `just set debt` says what is left to settle.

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
