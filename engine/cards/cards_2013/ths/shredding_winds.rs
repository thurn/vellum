// Generated from the card store by `just card header`: notes go below the end marker.
//! Shredding Winds {2}{G}
//! Instant
//!
//! Shredding Winds deals 7 damage to target creature with flying.
// End of the generated card header.
// Provisional (unread 58617e939575, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShreddingWinds
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Keywords(Keywords::FLYING),
            ]),
        ))
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(7),
        })])
    .card();
