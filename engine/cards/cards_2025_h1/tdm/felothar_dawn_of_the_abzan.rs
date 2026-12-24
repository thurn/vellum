// Generated from the card store by `just card header`: notes go below the end marker.
//! Felothar, Dawn of the Abzan {W}{B}{G}
//! Legendary Creature — Human Warrior, 3/3
//!
//! Trample
//! Whenever Felothar enters or attacks, you may sacrifice a nonland permanent. When you do, put a
//! +1/+1 counter on each creature you control.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static PAIRED_EFFECT_0: Effect = may(
    you(),
    &sequence(&[
        sacrifice_chosen(you(), Filter::Not(&Filter::Types(Types::LAND)), 1),
        reflexive(Condition::Did, 2),
    ]),
);

pub static CARD: CardDef = Printed::FelotharDawnOfTheAbzan
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        when_enters(&PAIRED_EFFECT_0),
        whenever_attacks(&PAIRED_EFFECT_0).in_paragraph_before(),
        Ability::triggered(&Trigger::REFLEXIVE).effect(&add_counters(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();
