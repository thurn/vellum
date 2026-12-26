// Generated from the card store by `just card header`: notes go below the end marker.
//! Hallar, the Firefletcher {1}{R}{G}
//! Legendary Creature — Elf Archer, 3/3
//!
//! Trample
//! Whenever you cast a spell, if that spell was kicked, put a +1/+1 counter on Hallar, then Hallar
//! deals damage equal to the number of +1/+1 counters on it to each opponent.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HallarTheFirefletcher
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::WasKicked)).effect(&sequence(&[
            add_counters(this(), CounterKind::PlusOne, 1),
            Effect::DealDamage {
                to: Recipients::Players(each_opponent()),
                amount: Amount::Counters(Objects::This, CounterKind::PlusOne),
            },
        ])),
    ])
    .card();
