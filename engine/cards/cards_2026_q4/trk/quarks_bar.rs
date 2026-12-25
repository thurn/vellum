// Generated from the card store by `just card header`: notes go below the end marker.
//! Quark's Bar
//! Land
//!
//! This land enters tapped unless you control two or more other lands.
//! When this land enters untapped, choose one —
//! • This land deals 1 damage to each opponent.
//! • Surveil 1.
//! {T}: Add {R}.
// End of the generated card header.
// Provisional (unread 52cbc3334631, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::QuarksBar
    .abilities(&[
        Ability::replacing(&Replacement::enters_tapped_unless_you_control(
            2,
            &Filter::Types(Types::LAND),
        )),
        Ability::triggered(&Trigger::ENTERS_UNTAPPED).choosing(&Modal::choose_one(&[
            Mode::new(
                &Effect::DealDamage {
                    to: Recipients::Players(each_opponent()),
                    amount: Amount::Fixed(1),
                },
                &[],
            ),
            Mode::new(&surveil(you(), 1), &[]),
        ])),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Red)),
    ])
    .card();
