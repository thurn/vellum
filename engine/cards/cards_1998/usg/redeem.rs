// Generated from the card store by `just card header`: notes go below the end marker.
//! Redeem {1}{W}
//! Instant
//!
//! Prevent all damage that would be dealt this turn to up to two target creatures.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Redeem
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(
            2,
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&prevent_all_damage(target()))])
    .card();
