// Generated from the card store by `just card header`: notes go below the end marker.
//! Herald of Ilharg {2}{R}{G}
//! Creature — Boar Beast, 3/3
//!
//! Trample
//! Whenever you cast a creature spell, put two +1/+1 counters on this creature. If that spell has
//! mana value 5 or greater, this creature deals damage equal to the number of counters on it to
//! each opponent.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HeraldOfIlharg
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, creature())).effect(&sequence(&[
            add_counters(this(), CounterKind::PlusOne, 2),
            if_then(
                Condition::Compare(
                    Amount::ManaValue(Objects::TriggeredOn),
                    Comparison::AtLeast,
                    Amount::Fixed(5),
                ),
                &Effect::DealDamage {
                    to: Recipients::Players(each_opponent()),
                    amount: Amount::AllCounters(&Objects::This),
                },
            ),
        ])),
    ])
    .card();
