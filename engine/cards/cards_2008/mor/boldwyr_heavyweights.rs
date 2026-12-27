// Generated from the card store by `just card header`: notes go below the end marker.
//! Boldwyr Heavyweights {2}{R}{R}
//! Creature — Giant Warrior, 8/8
//!
//! Trample
//! When this creature enters, each opponent may search their library for a creature card and put it
//! onto the battlefield. Then each player who searched their library this way shuffles.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BoldwyrHeavyweights
    .keywords(Keywords::TRAMPLE)
    .abilities(&[when_enters(&for_each_player(
        Players::EachOpponent,
        &may(
            that_player(),
            &search(that_player(), creature(), Found::OntoBattlefield),
        ),
    ))])
    .card();
