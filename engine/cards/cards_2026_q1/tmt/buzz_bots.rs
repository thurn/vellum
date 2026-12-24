// Generated from the card store by `just card header`: notes go below the end marker.
//! Buzz Bots {1}{U}
//! Artifact Creature — Robot Insect, 1/1
//!
//! Flying, vigilance
//! When this creature dies, draw a card.
// End of the generated card header.
// Provisional (unread d593755deadf, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BuzzBots
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&draw(you(), 1))])
    .card();
