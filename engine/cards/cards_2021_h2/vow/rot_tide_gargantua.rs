// Generated from the card store by `just card header`: notes go below the end marker.
//! Rot-Tide Gargantua {3}{B}{B}
//! Creature — Zombie Kraken, 5/4
//!
//! Exploit (When this creature enters, you may sacrifice a creature.)
//! When this creature exploits a creature, each opponent sacrifices a creature of their choice.
// End of the generated card header.
// Provisional (unread ba1fe573176d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RotTideGargantua
    .abilities(&[
        Ability::exploit(),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Exploits,
                    vellum_card::Subject::This,
                )
            },
        )
        .effect(&sacrifice_chosen(
            each_opponent(),
            Filter::Types(Types::CREATURE),
            1,
        )),
    ])
    .card();
