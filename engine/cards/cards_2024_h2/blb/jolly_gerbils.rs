// Generated from the card store by `just card header`: notes go below the end marker.
//! Jolly Gerbils {1}{W}
//! Creature — Hamster Citizen, 2/3
//!
//! Whenever you give a gift, draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JollyGerbils
    .abilities(&[
        Ability::triggered(&const { Trigger::gives_gift(Players::You) }).effect(&draw(you(), 1)),
    ])
    .card();
