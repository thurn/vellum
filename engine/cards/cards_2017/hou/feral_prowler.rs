// Generated from the card store by `just card header`: notes go below the end marker.
//! Feral Prowler {1}{G}
//! Creature — Cat, 1/3
//!
//! When this creature dies, draw a card.
// End of the generated card header.
// Provisional (unread 7dc61a457ea5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FeralProwler
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&draw(you(), 1))])
    .card();
