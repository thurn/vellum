// Generated from the card store by `just card header`: notes go below the end marker.
//! Terashi's Verdict {1}{W}
//! Instant — Arcane
//!
//! Destroy target attacking creature with power 3 or less.
// End of the generated card header.
// Phase draft 0bfffc631eaf: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TerashisVerdict
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Attacking,
                power_at_most(3),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
