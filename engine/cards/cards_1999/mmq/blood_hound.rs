// Generated from the card store by `just card header`: notes go below the end marker.
//! Blood Hound {2}{R}
//! Creature — Dog, 1/1
//!
//! Whenever you're dealt damage, you may put that many +1/+1 counters on this creature.
//! At the beginning of your end step, remove all +1/+1 counters from this creature.
// End of the generated card header.
// Provisional (unread 941ab7774246, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloodHound
    .abilities(&[
        Ability::triggered(&Trigger::player_dealt_damage(Players::You, false)).effect(&may(
            you(),
            &Effect::AddCounters {
                objects: this(),
                kind: CounterKind::PlusOne,
                count: Amount::Carried,
            },
        )),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&Effect::Counters(
            CounterEffect::RemoveCounters {
                objects: this(),
                kind: Some(CounterKind::PlusOne),
                count: Amount::Counters(this(), CounterKind::PlusOne),
                up_to: false,
            },
        )),
    ])
    .card();
