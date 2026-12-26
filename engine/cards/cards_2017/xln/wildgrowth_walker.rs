// Generated from the card store by `just card header`: notes go below the end marker.
//! Wildgrowth Walker {1}{G}
//! Creature — Elemental, 1/3
//!
//! Whenever a creature you control explores, put a +1/+1 counter on this creature and you gain 3
//! life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WildgrowthWalker
    .abilities(&[
        Ability::triggered(&Trigger::explores(vellum_card::Subject::A(
            creature_you_control(),
        )))
        .effect(&sequence(&[
            add_counters(this(), CounterKind::PlusOne, 1),
            gain_life(you(), 3),
        ])),
    ])
    .card();
