// Generated from the card store by `just card header`: notes go below the end marker.
//! Mortify {1}{W}{B}
//! Instant
//!
//! Destroy target creature or enchantment.
// End of the generated card header.
// Provisional (unread e83ea928e999, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Mortify
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::ENCHANTMENT),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
