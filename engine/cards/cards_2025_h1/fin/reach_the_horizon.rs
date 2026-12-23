// Generated from the card store by `just card header`: notes go below the end marker.
//! Reach the Horizon {3}{G}
//! Sorcery
//!
//! Search your library for up to two basic land cards and/or Town cards with different names, put
//! them onto the battlefield tapped, then shuffle.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ReachTheHorizon
    .abilities(&[Ability::spell().effect(&Effect::Search {
        player: you(),
        filter: Filter::AnyOf(&[
            Filter::All(&[Filter::Supertypes(Supertypes::BASIC), land()]),
            Filter::Subtype(Subtype::Town),
        ]),
        count: Amount::Fixed(2),
        found: Found::DifferentNamesOntoBattlefieldTapped,
    })])
    .card();
