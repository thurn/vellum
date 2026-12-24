// Generated from the card store by `just card header`: notes go below the end marker.
//! Evolving Wilds
//! Land
//!
//! {T}, Sacrifice this land: Search your library for a basic land card, put it onto the battlefield
//! tapped, then shuffle.
// End of the generated card header.
// Provisional (unread f54ffe8944b6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EvolvingWilds
    .abilities(&[Ability::activated(tap_and_sacrifice()).effect(&search(
        you(),
        Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Supertypes(Supertypes::BASIC),
        ]),
        Found::OntoBattlefieldTapped,
    ))])
    .card();
