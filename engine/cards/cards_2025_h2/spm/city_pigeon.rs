// Generated from the card store by `just card header`: notes go below the end marker.
//! City Pigeon {W}
//! Creature — Bird, 1/1
//!
//! Flying
//! When this creature leaves the battlefield, create a Food token. (It's an artifact with "{2},
//! {T}, Sacrifice this token: You gain 3 life.")
// End of the generated card header.
// Provisional (unread 1b63a7360e32, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;

pub static CARD: CardDef = Printed::CityPigeon
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::LEAVES).effect(&create_tokens(you(), &FOOD, 1))])
    .card()
    .creating(&[&FOOD]);
