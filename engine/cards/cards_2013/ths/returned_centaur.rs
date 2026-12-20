// Generated from the card store by `just card header`: notes go below the end marker.
//! Returned Centaur {3}{B}
//! Creature — Zombie Centaur, 2/4
//!
//! When this creature enters, target player mills four cards.
// End of the generated card header.
// Phase draft 8191ced4ae7e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ReturnedCentaur
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::player())
        .effect(&mill(target_player(), 4))])
    .card();
