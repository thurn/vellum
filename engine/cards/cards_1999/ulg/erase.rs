// Generated from the card store by `just card header`: notes go below the end marker.
//! Erase {W}
//! Instant
//!
//! Exile target enchantment.
// End of the generated card header.
// Provisional (unread 131483f7ff1d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Erase
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::ENCHANTMENT),
        ))
        .effect(&exile(target()))])
    .card();
