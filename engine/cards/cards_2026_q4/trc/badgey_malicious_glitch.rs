// Generated from the card store by `just card header`: notes go below the end marker.
//! Badgey, Malicious Glitch {3}{B}
//! Legendary Artifact Creature — Illusion Horror, 4/3
//!
//! Whenever Badgey becomes tapped, each opponent loses 1 life and you gain 1 life.
// End of the generated card header.
// Provisional (unread 7d98fd586f40, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BadgeyMaliciousGlitch
    .abilities(&[
        Ability::triggered(&Trigger::BECOMES_TAPPED).effect(&sequence(&[
            lose_life(each_opponent(), 1),
            gain_life(you(), 1),
        ])),
    ])
    .card();
