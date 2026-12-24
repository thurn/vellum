// Generated from the card store by `just card header`: notes go below the end marker.
//! Radiant Purge {1}{W}
//! Instant
//!
//! Exile target multicolored creature or multicolored enchantment.
// End of the generated card header.
// Provisional (unread 67ffe3ea1ced, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RadiantPurge
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Multicolored]),
                Filter::All(&[Filter::Types(Types::ENCHANTMENT), Filter::Multicolored]),
            ]),
        ))
        .effect(&exile(target()))])
    .card();
