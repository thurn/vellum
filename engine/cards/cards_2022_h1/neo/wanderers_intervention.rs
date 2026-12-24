// Generated from the card store by `just card header`: notes go below the end marker.
//! Wanderer's Intervention {1}{W}
//! Instant
//!
//! Wanderer's Intervention deals 4 damage to target attacking or blocking creature.
// End of the generated card header.
// Provisional (unread 25c39ae5161f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WanderersIntervention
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
