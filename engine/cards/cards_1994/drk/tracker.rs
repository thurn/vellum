// Generated from the card store by `just card header`: notes go below the end marker.
//! Tracker {2}{G}
//! Creature — Human, 2/2
//!
//! {G}{G}, {T}: This creature deals damage equal to its power to target creature. That creature
//! deals damage equal to its power to this creature.
// End of the generated card header.
// Provisional (unread 7ebe7f291113, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Tracker
    .abilities(&[
        Ability::activated(Cost::of(mana("{G}{G}"), &[CostPart::TAP]))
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
            ])),
    ])
    .card();
