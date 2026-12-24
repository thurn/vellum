// Generated from the card store by `just card header`: notes go below the end marker.
//! Badgey, Malicious Glitch {3}{B}
//! Legendary Artifact Creature — Illusion Horror, 4/3
//!
//! Whenever Badgey becomes tapped, each opponent loses 1 life and you gain 1 life.
// End of the generated card header.
// Phase draft 7d98fd586f40: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BadgeyMaliciousGlitch
    .abilities(&[
        Ability::triggered(&Trigger::BECOMES_TAPPED).effect(&sequence(&[
            lose_life(each_opponent(), 1),
            gain_life(you(), 1),
        ])),
    ])
    .card();
