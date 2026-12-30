// Generated from the card store by `just card header`: notes go below the end marker.
//! RMS Titanic {3}{R}
//! Legendary Artifact — Vehicle, 7/1
//!
//! Flying, trample
//! When RMS Titanic deals combat damage to a player, sacrifice it and create that many Treasure
//! tokens.
//! Crew 3 (Tap any number of creatures you control with total power 3 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::RmsTitanic
    .keywords(Keywords::FLYING.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            sacrifice(this()),
            create_tokens_arriving(you(), &TREASURE, Amount::Carried, Arrival::NONE),
        ])),
        Ability::crew(3),
    ])
    .card()
    .creating(&[&TREASURE]);
