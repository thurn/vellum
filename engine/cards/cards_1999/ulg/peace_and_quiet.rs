// Generated from the card store by `just card header`: notes go below the end marker.
//! Peace and Quiet {1}{W}
//! Instant
//!
//! Destroy two target enchantments.
// End of the generated card header.
// Provisional (unread 3d4b284aca1a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PeaceAndQuiet
    .abilities(&[Ability::spell()
        .target(&TargetSpec::exactly(
            2,
            TargetKind::Permanent,
            Filter::Types(Types::ENCHANTMENT),
        ))
        .effect(&destroy(target()))])
    .card();
