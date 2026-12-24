// Generated from the card store by `just card header`: notes go below the end marker.
//! Gideon's Reproach {1}{W}
//! Instant
//!
//! Gideon's Reproach deals 4 damage to target attacking or blocking creature.
// End of the generated card header.
// Provisional (unread d1e5430f2bd9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GideonsReproach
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
