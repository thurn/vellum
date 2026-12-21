// Generated from the card store by `just card header`: notes go below the end marker.
//! Starfighter Pilot {1}{W}
//! Creature — Human Pilot, 2/2
//!
//! Whenever this creature becomes tapped, surveil 1. (Look at the top card of your library. You may
//! put it into your graveyard.)
// End of the generated card header.
// Phase draft 5c941bba8a8c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StarfighterPilot
    .abilities(&[Ability::triggered(&Trigger::BECOMES_TAPPED).effect(&surveil(you(), 1))])
    .card();
