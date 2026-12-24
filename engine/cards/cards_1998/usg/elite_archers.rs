// Generated from the card store by `just card header`: notes go below the end marker.
//! Elite Archers {5}{W}
//! Creature — Human Soldier Archer, 3/3
//!
//! {T}: This creature deals 3 damage to target attacking or blocking creature.
// End of the generated card header.
// Provisional (unread 4a2d4c899ca6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EliteArchers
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
            amount: Amount::Fixed(3),
        })])
    .card();
