// Generated from the card store by `just card header`: notes go below the end marker.
//! Jagged Lightning {3}{R}{R}
//! Sorcery
//!
//! Jagged Lightning deals 3 damage to each of two target creatures.
// End of the generated card header.
// Provisional (unread abd8a8f80e2d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JaggedLightning
    .abilities(&[Ability::spell()
        .target(&TargetSpec::exactly(
            2,
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(3),
        })])
    .card();
