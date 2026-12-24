// Generated from the card store by `just card header`: notes go below the end marker.
//! Pierce the Sky {1}{G}
//! Instant
//!
//! Pierce the Sky deals 7 damage to target creature with flying.
// End of the generated card header.
// Provisional (unread fc941412fd9c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PierceTheSky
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
