// Generated from the card store by `just card header`: notes go below the end marker.
//! Flame Elemental {2}{R}{R}
//! Creature — Elemental, 3/2
//!
//! {R}, {T}, Sacrifice this creature: It deals damage equal to its power to target creature.
// End of the generated card header.
// Provisional (unread af26ac0adcdf, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlameElemental
    .abilities(&[
        Ability::activated(Cost::of(mana("{R}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .target(&TargetSpec::creature())
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Power(Objects::This),
            }),
    ])
    .card();
