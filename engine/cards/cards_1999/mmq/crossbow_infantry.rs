// Generated from the card store by `just card header`: notes go below the end marker.
//! Crossbow Infantry {1}{W}
//! Creature — Human Soldier Archer, 1/1
//!
//! {T}: This creature deals 1 damage to target attacking or blocking creature.
// End of the generated card header.
// Provisional (unread 1d33a75915f6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrossbowInfantry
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
            amount: Amount::Fixed(1),
        })])
    .card();
