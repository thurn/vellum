// Generated from the card store by `just card header`: notes go below the end marker.
//! Expose to Daylight {2}{W}
//! Instant
//!
//! Destroy target artifact or enchantment. Scry 1.
// End of the generated card header.
// Phase draft 2e029a8d20d4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ExposeToDaylight
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::ENCHANTMENT),
            ]),
        ))
        .effect(&sequence(&[destroy(target()), scry(you(), 1)]))])
    .card();
