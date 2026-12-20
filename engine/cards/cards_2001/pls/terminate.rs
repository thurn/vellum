// Generated from the card store by `just card header`: notes go below the end marker.
//! Terminate {B}{R}
//! Instant
//!
//! Destroy target creature. It can't be regenerated.
// End of the generated card header.
// Phase draft 6eacd2977417: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Terminate
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&destroy_without_regeneration(target()))])
    .card();
