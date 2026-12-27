// Generated from the card store by `just card header`: notes go below the end marker.
//! Meglonoth {3}{R}{G}{W}
//! Creature — Beast, 6/6
//!
//! Vigilance, trample
//! Whenever this creature blocks a creature, this creature deals damage to that creature's
//! controller equal to this creature's power.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Meglonoth
    .keywords(Keywords::TRAMPLE.union(Keywords::VIGILANCE))
    .abilities(&[
        Ability::triggered(&Trigger::blocks_a(&creature())).effect(&Effect::DealDamage {
            to: Recipients::Players(Players::ControllerOf(Objects::TriggeredOn)),
            amount: Amount::Power(this()),
        }),
    ])
    .card();
