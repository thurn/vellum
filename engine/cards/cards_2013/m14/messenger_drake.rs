// Generated from the card store by `just card header`: notes go below the end marker.
//! Messenger Drake {3}{U}{U}
//! Creature — Drake, 3/3
//!
//! Flying
//! When this creature dies, draw a card.
// End of the generated card header.
// Provisional (unread 3d4524ba7193, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MessengerDrake
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&draw(you(), 1))])
    .card();
