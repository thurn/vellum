// Generated from the card store by `just card header`: notes go below the end marker.
//! Homarid Explorer {3}{U}
//! Creature — Homarid Scout, 3/3
//!
//! When this creature enters, target player mills four cards.
// End of the generated card header.
// Phase draft 37980175ee3b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HomaridExplorer
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::player())
        .effect(&mill(target_player(), 4))])
    .card();
