// Generated from the card store by `just card header`: notes go below the end marker.
//! Disembowel {X}{B}
//! Instant
//!
//! Destroy target creature with mana value X.
// End of the generated card header.
// Phase draft 7e767e632428: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Disembowel
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), mana_value_is_x()]),
        ))
        .effect(&destroy(target()))])
    .card();
