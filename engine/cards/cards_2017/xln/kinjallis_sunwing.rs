// Generated from the card store by `just card header`: notes go below the end marker.
//! Kinjalli's Sunwing {2}{W}
//! Creature — Dinosaur, 2/3
//!
//! Flying
//! Creatures your opponents control enter tapped.
// End of the generated card header.
// Provisional (unread c427bc166717, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KinjallisSunwing
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::replacing(&Replacement::enter_tapped(
        &Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::EachOpponent),
        ]),
    ))])
    .card();
