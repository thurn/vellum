// Generated from the card store by `just card header`: notes go below the end marker.
//! Expose to Daylight {2}{W}
//! Instant
//!
//! Destroy target artifact or enchantment. Scry 1.
// End of the generated card header.
// Provisional (unread 2e029a8d20d4, rulings, ui): `just set debt` says what is left to settle.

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
