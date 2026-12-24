// Generated from the card store by `just card header`: notes go below the end marker.
//! Righteous Blow {W}
//! Instant
//!
//! Righteous Blow deals 2 damage to target attacking or blocking creature.
// End of the generated card header.
// Provisional (unread 2ebc93566cea, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RighteousBlow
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
            amount: Amount::Fixed(2),
        })])
    .card();
