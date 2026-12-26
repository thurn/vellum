// Generated from the card store by `just card header`: notes go below the end marker.
//! Old-Growth Dryads {G}
//! Creature — Dryad, 3/3
//!
//! When this creature enters, each opponent may search their library for a basic land card, put it
//! onto the battlefield tapped, then shuffle.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const BASIC_LAND: Filter = Filter::All(&[Filter::Supertypes(Supertypes::BASIC), land()]);

pub static CARD: CardDef = Printed::OldGrowthDryads
    .abilities(&[when_enters(&for_each_player(
        Players::EachOpponent,
        &may(
            that_player(),
            &search(that_player(), BASIC_LAND, Found::OntoBattlefieldTapped),
        ),
    ))])
    .card();
