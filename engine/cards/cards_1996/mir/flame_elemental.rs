// Generated from the card store by `just card header`: notes go below the end marker.
//! Flame Elemental {2}{R}{R}
//! Creature — Elemental, 3/2
//!
//! {R}, {T}, Sacrifice this creature: It deals damage equal to its power to target creature.
// End of the generated card header.
// Phase draft af26ac0adcdf: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
