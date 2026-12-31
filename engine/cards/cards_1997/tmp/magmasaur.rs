// Generated from the card store by `just card header`: notes go below the end marker.
//! Magmasaur {3}{R}{R}
//! Creature — Elemental Dinosaur, 0/0
//!
//! This creature enters with five +1/+1 counters on it.
//! At the beginning of your upkeep, you may remove a +1/+1 counter from this creature. If you
//! don't, sacrifice this creature and it deals damage equal to the number of +1/+1 counters on it
//! to each creature without flying and each player.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static OTHERWISE: Effect = sequence(&[
    sacrifice(this()),
    Effect::DealDamage {
        to: Recipients::Both(
            each_player(),
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Keywords(Keywords::FLYING)),
            ])),
        ),
        amount: Amount::Counters(Objects::Sacrificed, CounterKind::PlusOne),
    },
]);

pub static CARD: CardDef = Printed::Magmasaur
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(5),
        )),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            may(you(), &remove_counters(this(), CounterKind::PlusOne, 1)),
            if_then(Condition::Not(&Condition::Did), &OTHERWISE),
        ])),
    ])
    .card();
