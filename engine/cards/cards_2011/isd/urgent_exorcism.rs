// Generated from the card store by `just card header`: notes go below the end marker.
//! Urgent Exorcism {1}{W}
//! Instant
//!
//! Destroy target Spirit or enchantment.
// End of the generated card header.
// Phase draft 4f884d8beaba: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UrgentExorcism
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Subtype(Subtype::Spirit),
                Filter::Types(Types::ENCHANTMENT),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
