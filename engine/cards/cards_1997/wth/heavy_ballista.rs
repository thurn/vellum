// Generated from the card store by `just card header`: notes go below the end marker.
//! Heavy Ballista {3}{W}
//! Creature — Human Soldier, 2/3
//!
//! {T}: This creature deals 2 damage to target attacking or blocking creature.
// End of the generated card header.
// Provisional (unread e793b2c9595b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HeavyBallista
    .abilities(&[Ability::activated(Cost::TAP)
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
