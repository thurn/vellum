// Generated from the card store by `just card header`: notes go below the end marker.
//! High-Society Hunter {3}{B}{B}
//! Creature — Vampire Noble, 5/3
//!
//! Flying
//! Whenever this creature attacks, you may sacrifice another creature. If you do, put a +1/+1
//! counter on this creature.
//! Whenever another nontoken creature dies, draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Token),
    ])),
);

pub static CARD: CardDef = Printed::HighSocietyHunter
    .keywords(Keywords::FLYING)
    .abilities(&[
        whenever_attacks(&sequence(&[
            may(
                you(),
                &sacrifice_another(you(), Filter::Types(Types::CREATURE)),
            ),
            if_then(
                Condition::Did,
                &add_counters(this(), CounterKind::PlusOne, 1),
            ),
        ])),
        Ability::triggered(&TRIGGER_0).effect(&draw(you(), 1)),
    ])
    .card();
