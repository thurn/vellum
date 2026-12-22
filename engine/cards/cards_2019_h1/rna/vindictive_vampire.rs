// Generated from the card store by `just card header`: notes go below the end marker.
//! Vindictive Vampire {3}{B}
//! Creature — Vampire, 2/3
//!
//! Whenever another creature you control dies, this creature deals 1 damage to each opponent and
//! you gain 1 life.
// End of the generated card header.
// Phase draft acd905fe9943: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::VindictiveVampire
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&sequence(&[
        Effect::DealDamage {
            to: Recipients::Players(each_opponent()),
            amount: Amount::Fixed(1),
        },
        gain_life(you(), 1),
    ]))])
    .card();
