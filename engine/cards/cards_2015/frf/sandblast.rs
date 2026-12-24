// Generated from the card store by `just card header`: notes go below the end marker.
//! Sandblast {2}{W}
//! Instant
//!
//! Sandblast deals 5 damage to target attacking or blocking creature.
// End of the generated card header.
// Provisional (unread 9fb53c1273cf, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Sandblast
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
            amount: Amount::Fixed(5),
        })])
    .card();
