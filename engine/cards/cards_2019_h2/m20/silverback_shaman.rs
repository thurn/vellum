// Generated from the card store by `just card header`: notes go below the end marker.
//! Silverback Shaman {3}{G}{G}
//! Creature — Ape Shaman, 5/4
//!
//! Trample
//! When this creature dies, draw a card.
// End of the generated card header.
// Provisional (unread 707e95b1baab, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SilverbackShaman
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&draw(you(), 1))])
    .card();
