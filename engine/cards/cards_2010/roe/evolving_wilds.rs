// Generated from the card store by `just card header`: notes go below the end marker.
//! Evolving Wilds
//! Land
//!
//! {T}, Sacrifice this land: Search your library for a basic land card, put it onto the battlefield
//! tapped, then shuffle.
// End of the generated card header.
// Phase draft f54ffe8944b6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
