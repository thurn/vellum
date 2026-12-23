// Generated from the card store by `just card header`: notes go below the end marker.
//! Spider-Gwen, Free Spirit {2}{R}
//! Legendary Creature — Spider Human Hero, 2/3
//!
//! Reach
//! Whenever Spider-Gwen becomes tapped, you may discard a card. If you do, draw a card.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpiderGwenFreeSpirit
    .keywords(Keywords::REACH)
    .abilities(&[
        Ability::triggered(&Trigger::BECOMES_TAPPED).effect(&sequence(&[
            may(you(), &discard(you(), 1)),
            if_then(Condition::Did, &draw(you(), 1)),
        ])),
    ])
    .card();
