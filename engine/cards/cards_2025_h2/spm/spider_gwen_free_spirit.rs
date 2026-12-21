// Generated from the card store by `just card header`: notes go below the end marker.
//! Spider-Gwen, Free Spirit {2}{R}
//! Legendary Creature — Spider Human Hero, 2/3
//!
//! Reach
//! Whenever Spider-Gwen becomes tapped, you may discard a card. If you do, draw a card.
// End of the generated card header.
// Phase draft 2d9f014e3afd: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpiderGwenFreeSpirit
    .keywords(Keywords::REACH)
    .abilities(&[Ability::triggered(&Trigger::BECOMES_TAPPED).effect(&may(
        you(),
        &sequence(&[discard(you(), 1), if_then(Condition::Did, &draw(you(), 1))]),
    ))])
    .card();
