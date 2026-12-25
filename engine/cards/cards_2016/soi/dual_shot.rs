// Generated from the card store by `just card header`: notes go below the end marker.
//! Dual Shot {R}
//! Instant
//!
//! Dual Shot deals 1 damage to each of up to two target creatures.
// End of the generated card header.
// Provisional (unread 5d1c64b2d712, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DualShot
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(
            2,
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(1),
        })])
    .card();
