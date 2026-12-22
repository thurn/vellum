// Generated from the card store by `just card header`: notes go below the end marker.
//! Runed Servitor {2}
//! Artifact Creature — Construct, 2/2
//!
//! When this creature dies, each player draws a card.
// End of the generated card header.
// Phase draft c99e13729d08: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RunedServitor
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&draw(Players::EachPlayer, 1))])
    .card();
