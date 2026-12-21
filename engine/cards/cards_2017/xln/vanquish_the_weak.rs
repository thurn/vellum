// Generated from the card store by `just card header`: notes go below the end marker.
//! Vanquish the Weak {2}{B}
//! Instant
//!
//! Destroy target creature with power 3 or less.
// End of the generated card header.
// Phase draft 97eeae8ef81f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VanquishTheWeak
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), power_at_most(3)]),
        ))
        .effect(&destroy(target()))])
    .card();
