// Generated from the card store by `just card header`: notes go below the end marker.
//! Way of the Necromancer {1}{B}
//! Legendary Enchantment
//!
//! When Way of the Necromancer enters, empower Jace 2. (Put two loyalty counters on a Jace token
//! you control. If you don't control one, first create a blue Jace planeswalker token with "[−1]:
//! Surveil 1" and "[−3]: Draw a card.")
//! Whenever a creature you control dies, put a loyalty counter on each planeswalker you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CREATURE_OF_YOURS_DIES: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::WayOfTheNecromancer
    .abilities(&[
        when_enters(&empower_jace(Amount::Fixed(2))),
        Ability::triggered(&CREATURE_OF_YOURS_DIES).effect(&add_counters(
            permanents(Filter::All(&[
                Filter::Types(Types::PLANESWALKER),
                Filter::Whose(&Players::You),
            ])),
            CounterKind::Loyalty,
            1,
        )),
    ])
    .card()
    .creating(&[&JACE_TOKEN]);
