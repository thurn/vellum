// Generated from the card store by `just card header`: notes go below the end marker.
//! Protection Magic {1}{W}
//! Instant
//!
//! Put a shield counter on each of up to three target creatures. (If a creature with a shield
//! counter would be dealt damage or destroyed, remove a shield counter from it instead.)
// End of the generated card header.
// Provisional (unread eda4c75a26f7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ProtectionMagic
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(
            3,
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&add_counters(target(), CounterKind::Shield, 1))])
    .card();
