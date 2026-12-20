// Generated from the card store by `just card header`: notes go below the end marker.
//! Eviscerate {3}{B}
//! Sorcery
//!
//! Destroy target creature.
// End of the generated card header.
// Phase draft e1525686e60d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Eviscerate
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&destroy(target()))])
    .card();
