// Generated from the card store by `just card header`: notes go below the end marker.
//! Brutal Nightstalker {3}{B}{B}
//! Creature — Nightstalker, 3/2
//!
//! When this creature enters, you may have target opponent discard a card.
// End of the generated card header.
// Phase draft 322ff37714e5: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BrutalNightstalker
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::opponent())
        .effect(&may(you(), &discard(target_player(), 1)))])
    .card();
