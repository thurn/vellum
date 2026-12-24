// Generated from the card store by `just card header`: notes go below the end marker.
//! Arrows of Justice {2}{R/W}
//! Instant
//!
//! Arrows of Justice deals 4 damage to target attacking or blocking creature.
// End of the generated card header.
// Provisional (unread 3201adccc876, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArrowsOfJustice
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::AnyOf(&[Filter::Attacking, Filter::Blocking]),
            ]),
        ))
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(4),
        })])
    .card();
