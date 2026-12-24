// Generated from the card store by `just card header`: notes go below the end marker.
//! Ripjaw Raptor {2}{G}{G}
//! Creature — Dinosaur, 4/5
//!
//! Enrage — Whenever this creature is dealt damage, draw a card.
// End of the generated card header.
// Provisional (unread 09e2079bf8f6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RipjawRaptor
    .abilities(&[Ability::triggered(&Trigger::IS_DEALT_DAMAGE)
        .enrage()
        .effect(&draw(you(), 1))])
    .card();
