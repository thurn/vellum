// Generated from the card store by `just card header`: notes go below the end marker.
//! Clockwork Fox {3}
//! Artifact Creature — Fox, 3/2
//!
//! When this creature leaves the battlefield, you draw two cards and each opponent draws a card.
// End of the generated card header.
// Provisional (unread 41b0d118f663, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ClockworkFox
    .abilities(&[Ability::triggered(&Trigger::LEAVES)
        .effect(&sequence(&[draw(you(), 2), draw(each_opponent(), 1)]))])
    .card();
