// Generated from the card store by `just card header`: notes go below the end marker.
//! Fall of the Gavel {3}{W}{U}
//! Instant
//!
//! Counter target spell. You gain 5 life.
// End of the generated card header.
// Phase draft c8f8f356b383: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FallOfTheGavel
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&sequence(&[counter(target()), gain_life(you(), 5)]))])
    .card();
