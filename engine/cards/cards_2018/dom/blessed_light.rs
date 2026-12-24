// Generated from the card store by `just card header`: notes go below the end marker.
//! Blessed Light {4}{W}
//! Instant
//!
//! Exile target creature or enchantment.
// End of the generated card header.
// Provisional (unread d9c0119ffa85, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlessedLight
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::ENCHANTMENT),
            ]),
        ))
        .effect(&exile(target()))])
    .card();
