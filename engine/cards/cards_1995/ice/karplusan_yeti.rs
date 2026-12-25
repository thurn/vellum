// Generated from the card store by `just card header`: notes go below the end marker.
//! Karplusan Yeti {3}{R}{R}
//! Creature — Yeti, 3/3
//!
//! {T}: This creature deals damage equal to its power to target creature. That creature deals
//! damage equal to its power to this creature.
// End of the generated card header.
// Provisional (unread 370ed1427100, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KarplusanYeti
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Power(Objects::This),
            },
            damage_from(
                target(),
                &Recipients::Permanents(this()),
                Amount::Power(target()),
            ),
        ]))])
    .card();
