// Generated from the card store by `just card header`: notes go below the end marker.
//! Crime Novelist {2}{R}
//! Creature — Goblin Bard, 1/3
//!
//! Whenever you sacrifice an artifact, put a +1/+1 counter on this creature and add {R}.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

const YOU_SACRIFICE_AN_ARTIFACT: Trigger =
    Trigger::sacrifices(Players::You, Subject::A(Filter::Types(Types::ARTIFACT)));

pub static CARD: CardDef = Printed::CrimeNovelist
    .abilities(&[
        Ability::triggered(&YOU_SACRIFICE_AN_ARTIFACT).effect(&sequence(&[
            add_counters(this(), CounterKind::PlusOne, 1),
            add_mana_of_kind(you(), ManaColor::Red, Amount::Fixed(1)),
        ])),
    ])
    .card();
