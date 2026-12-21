// Generated from the card store by `just card header`: notes go below the end marker.
//! Impale {2}{B}{B}
//! Sorcery
//!
//! Destroy target creature.
// End of the generated card header.
// Phase draft 228839f0836e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Impale
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&destroy(target()))])
    .card();
