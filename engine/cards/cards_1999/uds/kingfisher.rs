// Generated from the card store by `just card header`: notes go below the end marker.
//! Kingfisher {3}{U}
//! Creature — Bird, 2/2
//!
//! Flying
//! When this creature dies, draw a card.
// End of the generated card header.
// Provisional (unread fe049b590aad, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Kingfisher
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&draw(you(), 1))])
    .card();
