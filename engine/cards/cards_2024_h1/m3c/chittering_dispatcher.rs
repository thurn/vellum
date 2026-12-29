// Generated from the card store by `just card header`: notes go below the end marker.
//! Chittering Dispatcher {2}{G}
//! Creature — Eldrazi Drone, 2/3
//!
//! Devoid (This card has no color.)
//! Myriad
//! When this creature leaves the battlefield, create a 0/1 colorless Eldrazi Spawn creature token
//! with "Sacrifice this token: Add {C}."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::ELDRAZI_SPAWN;

pub static CARD: CardDef = Printed::ChitteringDispatcher
    .keywords(Keywords::DEVOID)
    .abilities(&[
        Ability::myriad(),
        Ability::triggered(&Trigger::LEAVES).effect(&create_tokens(you(), &ELDRAZI_SPAWN, 1)),
    ])
    .card()
    .creating(&[&ELDRAZI_SPAWN]);
