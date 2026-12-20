// Generated from the card store by `just card header`: notes go below the end marker.
//! Despark {W}{B}
//! Instant
//!
//! Exile target permanent with mana value 4 or greater.
// End of the generated card header.
// Phase draft 4c10c9340e19: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Despark
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            mana_value_at_least(4),
        ))
        .effect(&exile(target()))])
    .card();
