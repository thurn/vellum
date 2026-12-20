// Generated from the card store by `just card header`: notes go below the end marker.
//! Attentive Sunscribe {1}{W}
//! Artifact Creature — Gnome, 2/2
//!
//! Whenever this creature becomes tapped, scry 1. (Look at the top card of your library. You may
//! put that card on the bottom.)
// End of the generated card header.
// Phase draft 3876e92613cd: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AttentiveSunscribe
    .abilities(&[Ability::triggered(&Trigger::BECOMES_TAPPED).effect(&scry(you(), 1))])
    .card();
