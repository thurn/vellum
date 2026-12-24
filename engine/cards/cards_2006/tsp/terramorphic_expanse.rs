// Generated from the card store by `just card header`: notes go below the end marker.
//! Terramorphic Expanse
//! Land
//!
//! {T}, Sacrifice this land: Search your library for a basic land card, put it onto the battlefield
//! tapped, then shuffle.
// End of the generated card header.
// Provisional (unread b747903ac578, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TerramorphicExpanse
    .abilities(&[Ability::activated(tap_and_sacrifice()).effect(&search(
        you(),
        Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Supertypes(Supertypes::BASIC),
        ]),
        Found::OntoBattlefieldTapped,
    ))])
    .card();
