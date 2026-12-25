// Generated from the card store by `just card header`: notes go below the end marker.
//! Bristlebane Battler {1}{G}
//! Creature — Kithkin Soldier, 6/6
//!
//! Trample, ward {2}
//! This creature enters with five -1/-1 counters on it.
//! Whenever another creature you control enters while this creature has a -1/-1 counter on it,
//! remove a -1/-1 counter from this creature.
// End of the generated card header.
// Provisional (unread 76a38e30a60f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::BristlebaneBattler
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::ward(Cost::mana(mana("{2}"))),
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::MinusOne,
            &Amount::Fixed(5),
        )),
        Ability::triggered(&TRIGGER_0)
            .triggers_while(&Condition::Compare(
                Amount::Counters(Objects::This, CounterKind::MinusOne),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&remove_counters(this(), CounterKind::MinusOne, 1)),
    ])
    .card();
