// Generated from the card store by `just card header`: notes go below the end marker.
//! Killing Glare {X}{B}
//! Instant
//!
//! Destroy target creature with power X or less.
// End of the generated card header.
// Phase draft 800ac61e781b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KillingGlare
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::stat(Stat::Power, Comparison::AtMost, StatValue::X),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
