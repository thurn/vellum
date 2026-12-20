// Generated from the card store by `just card header`: notes go below the end marker.
//! Lich's Caress {3}{B}{B}
//! Sorcery
//!
//! Destroy target creature. You gain 3 life.
// End of the generated card header.
// Phase draft 40433f71d83d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LichsCaress
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[destroy(target()), gain_life(you(), 3)]))])
    .card();
