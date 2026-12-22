// Generated from the card store by `just card header`: notes go below the end marker.
//! Lambholt Raconteur {3}{R}
//! Creature — Human Werewolf, 2/4
//!
//! Whenever you cast a noncreature spell, this creature deals 1 damage to each opponent.
//! Daybound (If a player casts no spells during their own turn, it becomes night next turn.)
//!
//! Lambholt Ravager
//! Creature — Werewolf, 4/4
//!
//! Whenever you cast a noncreature spell, this creature deals 2 damage to each opponent.
//! Nightbound (If a player casts at least two spells during their own turn, it becomes day next
//! turn.)
// End of the generated card header.
// Phase draft aa886822caab: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::LambholtRaconteur,
    PrintedShape::LambholtRaconteur,
    &[
        Printed::LambholtRaconteur.abilities(&[
            Ability::triggered(&Trigger::casts(Players::You, noncreature())).effect(
                &Effect::DealDamage {
                    to: Recipients::Players(each_opponent()),
                    amount: Amount::Fixed(1),
                },
            ),
            Ability::daybound(),
        ]),
        Printed::LambholtRavager.abilities(&[
            Ability::triggered(&Trigger::casts(Players::You, noncreature())).effect(
                &Effect::DealDamage {
                    to: Recipients::Players(each_opponent()),
                    amount: Amount::Fixed(2),
                },
            ),
            Ability::nightbound(),
        ]),
    ],
);
