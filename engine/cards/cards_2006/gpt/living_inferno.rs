// Generated from the card store by `just card header`: notes go below the end marker.
//! Living Inferno {6}{R}{R}
//! Creature — Elemental, 8/5
//!
//! {T}: This creature deals damage equal to its power divided as you choose among any number of
//! target creatures. Each of those creatures deals damage equal to its power to this creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{DividedTotal, SpecIx};

pub static CARD: CardDef = Printed::LivingInferno
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::creature().range(0, u8::MAX))
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Divided {
                    spec: SpecIx::new(0),
                    total: DividedTotal::Of(&Amount::Power(this())),
                },
            },
            Effect::Damage(DamageInstruction::DealDamageFrom {
                from: target(),
                to: &Recipients::Permanents(this()),
                amount: Amount::Power(target()),
            }),
        ]))])
    .card();
